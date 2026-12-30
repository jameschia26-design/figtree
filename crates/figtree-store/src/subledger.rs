//! Receivables/payables and inventory persistence.
//!
//! Item rows hold a snapshot of on-hand quantity and value; the authoritative
//! state is the ordered `item_move` history, replayed on load.
use crate::{audit, CompanyDb, StoreError};
use figtree_core::arap::{self, Date, Document, Party, Payment, Terms};
use figtree_core::inventory::{CostingMethod, Inventory, Item, Qty};
use figtree_core::journal::JournalEntry;
use figtree_core::money::Cents;
use rusqlite::{params, Connection, Row};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// One payment or receipt as the reference's Payment List and Check Register
/// print it (capture p-559).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentRecord {
    pub id: Uuid,
    pub kind: String,
    pub party: Uuid,
    pub number: String,
    pub date: String,
    pub period: i64,
    pub amount: Cents,
    pub cash_account: String,
    pub memo: String,
}

/// The Payment List and Check Register columns a settlement writes with its
/// own Payment id: the check or receipt number, the period, the cash account
/// and the memo. The display kind is not among them: the posting function
/// states it, so it cannot disagree with what was posted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentDetails {
    pub number: String,
    pub period: i64,
    pub cash_account: String,
    pub memo: String,
    /// The name typed on the check; blank means the party's own name.
    pub payee: String,
}

/// The window a cash transaction came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CashSource {
    Receipt,
    Payment,
    Check,
    Payroll,
}

impl CashSource {
    /// Payroll is linked through its payslip, so it is never stored here.
    fn parse(s: &str) -> Result<Self, StoreError> {
        match s {
            "receipt" => Ok(Self::Receipt),
            "payment" => Ok(Self::Payment),
            "check" => Ok(Self::Check),
            other => Err(StoreError::BadValue("cash source", other.into())),
        }
    }
}

/// One recorded receipt, payment, written check or payroll check, with the
/// journal it posted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashTransaction {
    pub source: CashSource,
    /// The customer, the vendor or the employee; a check to a typed-in payee
    /// has none.
    pub party: Option<Uuid>,
    pub payee: String,
    pub number: String,
    pub date: Date,
    pub cash_account: String,
    /// What moved through `cash_account`.
    pub amount: Cents,
    pub entry: JournalEntry,
}

/// What `cash_transactions` could and could not stand behind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CashTransactions {
    pub found: Vec<CashTransaction>,
    /// Older payment rows with no journal, or more than one, that fits them.
    pub unmatched: Vec<(CashSource, PaymentRecord)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyKind {
    Customer,
    Vendor,
}

impl PartyKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Vendor => "vendor",
        }
    }

    fn parse(s: &str) -> Result<Self, StoreError> {
        match s {
            "customer" => Ok(Self::Customer),
            "vendor" => Ok(Self::Vendor),
            other => Err(StoreError::BadValue("party.kind", other.into())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyRecord {
    pub party: Party,
    pub kind: PartyKind,
    pub inactive: bool,
    /// False when the record came from a backup that states terms this build
    /// cannot read yet. The stored day counts are then zeroes, not the
    /// company's terms, and a screen must not present them as if they were.
    pub terms_known: bool,
}

/// Which way money moved when a party settled up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settlement {
    /// A customer paid, so an invoice is applied.
    Receipt,
    /// We paid a vendor, so a bill is applied.
    Payment,
}

impl Settlement {
    /// The kind stored on the payment row and on its cash link.
    fn as_str(self) -> &'static str {
        match self {
            Self::Receipt => "receipt",
            Self::Payment => "payment",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    Invoice,
    Bill,
}

impl DocumentKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::Bill => "bill",
        }
    }

    fn parse(s: &str) -> Result<Self, StoreError> {
        match s {
            "invoice" => Ok(Self::Invoice),
            "bill" => Ok(Self::Bill),
            other => Err(StoreError::BadValue("party_document.kind", other.into())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRecord {
    pub document: Document,
    pub kind: DocumentKind,
    pub terms: Terms,
    /// The invoice or bill number the reference prints on its reports.
    pub number: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Receipt,
    Issue,
}

impl MoveKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Receipt => "receipt",
            Self::Issue => "issue",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemMove {
    pub item: String,
    pub date: String,
    pub kind: MoveKind,
    pub qty: Qty,
    pub cost: Cents,
    pub lot: Option<u32>,
}

fn date_string(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

fn parse_date(s: &str) -> Result<Date, StoreError> {
    Date::parse(s).map_err(|_| StoreError::BadValue("date", s.into()))
}

fn method_string(method: CostingMethod) -> &'static str {
    match method {
        CostingMethod::Fifo => "fifo",
        CostingMethod::Lifo => "lifo",
        CostingMethod::Average => "average",
        CostingMethod::Specific => "specific",
    }
}

fn parse_method(s: &str) -> Result<CostingMethod, StoreError> {
    match s {
        "fifo" => Ok(CostingMethod::Fifo),
        "lifo" => Ok(CostingMethod::Lifo),
        "average" => Ok(CostingMethod::Average),
        "specific" => Ok(CostingMethod::Specific),
        other => Err(StoreError::BadValue("item.method", other.into())),
    }
}

fn text(row: &Row<'_>, i: usize) -> rusqlite::Result<String> {
    row.get(i)
}

impl CompanyDb {
    pub fn save_party(&mut self, record: &PartyRecord) -> Result<(), StoreError> {
        self.save_parties(std::slice::from_ref(record))
    }

    /// Writes every party in one transaction, or none of them.
    pub fn save_parties(&mut self, records: &[PartyRecord]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        for record in records {
            save_party_in(&tx, record)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Writes a party and replaces its typed fields in one transaction, so a
    /// maintain window's save is kept whole or not at all.
    pub fn save_party_with_fields(
        &mut self,
        record: &PartyRecord,
        fields: &std::collections::BTreeMap<String, String>,
    ) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        save_party_in(&tx, record)?;
        write_party_fields_in(&tx, record.party.id, fields)?;
        tx.commit()?;
        Ok(())
    }

    pub fn party(&self, id: Uuid) -> Result<PartyRecord, StoreError> {
        let raw = self
            .conn
            .query_row(
                "SELECT id,name,kind,net_days,discount_days,discount_percent,credit_limit,inactive,terms_known
                 FROM party WHERE id=?1",
                params![id.to_string()],
                party_raw,
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => StoreError::NoParty(id),
                e => StoreError::Sql(e),
            })?;
        party_from_raw(raw)
    }

    pub fn parties(&self) -> Result<Vec<PartyRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id,name,kind,net_days,discount_days,discount_percent,credit_limit,inactive,terms_known
             FROM party ORDER BY name, id",
        )?;
        let rows = stmt
            .query_map([], party_raw)?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter().map(party_from_raw).collect()
    }

    pub fn save_document(&mut self, record: &DocumentRecord) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        save_document_in(&tx, record)?;
        tx.commit()?;
        Ok(())
    }

    /// Posts a sales invoice: the journal entry and the subledger document are
    /// written in one transaction, so a failure leaves neither behind.
    pub fn post_sales_invoice(
        &mut self,
        record: &DocumentRecord,
        accounts: &figtree_core::posting::PostingAccounts,
        net: Cents,
        tax: &figtree_core::sales_tax::TaxBreakdown,
        lines: &[DocumentLineRecord],
    ) -> Result<Uuid, StoreError> {
        let period = self.period_for(record.document.date)?;
        let entry = figtree_core::posting::ar_invoice(
            accounts,
            &date_string(record.document.date),
            period,
            &record.document.id.to_string()[..8],
            &record.document.party.to_string()[..8],
            net,
            tax,
        )?;
        self.post_document(record, lines, &entry)
    }

    /// Writes a document, its item lines and its journal in one transaction.
    fn post_document(
        &mut self,
        record: &DocumentRecord,
        lines: &[DocumentLineRecord],
        entry: &figtree_core::journal::JournalEntry,
    ) -> Result<Uuid, StoreError> {
        let tx = self.conn.transaction()?;
        save_document_in(&tx, record)?;
        if !lines.is_empty() {
            write_document_lines_in(&tx, record.document.id, lines)?;
        }
        crate::insert_journal(&tx, entry)?;
        tx.commit()?;
        Ok(entry.id)
    }

    /// Posts a customer credit memo: the journal entry, and a negative invoice
    /// on the customer's account so it nets off the open balance.
    pub fn post_credit_memo(
        &mut self,
        record: &DocumentRecord,
        accounts: &figtree_core::posting::PostingAccounts,
        net: Cents,
        tax: &figtree_core::sales_tax::TaxBreakdown,
        lines: &[DocumentLineRecord],
    ) -> Result<Uuid, StoreError> {
        let period = self.period_for(record.document.date)?;
        let entry = figtree_core::posting::ar_credit_memo(
            accounts,
            &date_string(record.document.date),
            period,
            &record.document.id.to_string()[..8],
            &record.document.party.to_string()[..8],
            net,
            tax,
        )?;
        let mut record = record.clone();
        record.document.amount = Cents::ZERO - (net + tax.total);
        self.post_document(&record, lines, &entry)
    }

    /// Posts a vendor credit memo as a negative bill on the vendor's account.
    pub fn post_vendor_credit_memo(
        &mut self,
        record: &DocumentRecord,
        accounts: &figtree_core::posting::PostingAccounts,
        net: Cents,
        tax: &figtree_core::sales_tax::TaxBreakdown,
        lines: &[DocumentLineRecord],
    ) -> Result<Uuid, StoreError> {
        let period = self.period_for(record.document.date)?;
        let entry = figtree_core::posting::ap_credit_memo(
            accounts,
            &date_string(record.document.date),
            period,
            &record.document.id.to_string()[..8],
            &record.document.party.to_string()[..8],
            net,
            tax,
        )?;
        let mut record = record.clone();
        record.document.amount = Cents::ZERO - (net + tax.total);
        self.post_document(&record, lines, &entry)
    }

    /// Posts a vendor bill the same way.
    pub fn post_vendor_bill(
        &mut self,
        record: &DocumentRecord,
        accounts: &figtree_core::posting::PostingAccounts,
        net: Cents,
        tax: &figtree_core::sales_tax::TaxBreakdown,
        to_inventory: bool,
        lines: &[DocumentLineRecord],
    ) -> Result<Uuid, StoreError> {
        let period = self.period_for(record.document.date)?;
        let entry = figtree_core::posting::ap_bill(
            accounts,
            &date_string(record.document.date),
            period,
            &record.document.id.to_string()[..8],
            &record.document.party.to_string()[..8],
            net,
            tax,
            to_inventory,
        )?;
        self.post_document(record, lines, &entry)
    }

    /// Posts a written check: its journal, the payment row the Write Checks
    /// List shows when the payee is a vendor (capture p-582), and the link that
    /// tells the cash reports what it is, in one transaction. Returns the
    /// payment row's id.
    pub fn post_check(
        &mut self,
        entry: &JournalEntry,
        date: Date,
        payee: &str,
        vendor: Option<Uuid>,
        memo: &str,
    ) -> Result<Option<Uuid>, StoreError> {
        let cash = entry
            .rows
            .iter()
            .find(|row| row.credit > Cents::ZERO)
            .ok_or_else(|| StoreError::BadValue("check cash line", entry.reference.clone()))?;
        let tx = self.conn.transaction()?;
        let payment = vendor.map(|party| Payment::new(party, date, cash.credit));
        if let Some(payment) = &payment {
            insert_payment_in(
                &tx,
                payment,
                "check",
                &PaymentDetails {
                    number: entry.reference.clone(),
                    period: i64::from(entry.period.month),
                    cash_account: cash.account.clone(),
                    memo: memo.into(),
                    payee: payee.into(),
                },
            )?;
            audit(&tx, "save", "payment", &payment.id.to_string())?;
            change(&tx, "payment", &payment.id.to_string())?;
        }
        crate::insert_journal(&tx, entry)?;
        let payment = payment.map(|payment| payment.id);
        link_cash_in(
            &tx,
            "check",
            entry,
            payment,
            &entry.reference,
            date,
            payee,
            &cash.account,
        )?;
        tx.commit()?;
        Ok(payment)
    }

    /// Every receipt, payment, written check and payroll check on file, each
    /// with the journal it posted. An ordinary cash journal is never one of
    /// them.
    ///
    /// New saves are read through their stored link. Payments saved before the
    /// link existed are matched to a journal only when exactly one fits; the
    /// rest come back as `unmatched`. An older check to a payee with no vendor
    /// record left nothing but a plain journal, so it cannot be told apart and
    /// is not listed.
    pub fn cash_transactions(&self) -> Result<CashTransactions, StoreError> {
        let mut journals: HashMap<Uuid, JournalEntry> = self
            .journals()?
            .into_iter()
            .filter(|entry| entry.posted)
            .map(|entry| (entry.id, entry))
            .collect();
        let cash_accounts: HashSet<String> = self
            .chart()?
            .accounts()
            .iter()
            .filter(|account| account.kind == figtree_core::account::AccountType::Cash)
            .map(|account| account.number.clone())
            .collect();
        let mut out = CashTransactions::default();
        let mut linked = HashSet::new();
        // An archive opens read-only and is never migrated, so an older one has
        // no link table.
        let has_links: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master
                           WHERE type='table' AND name='cash_transaction')",
            [],
            |row| row.get(0),
        )?;
        if has_links {
            let id = |value: String| {
                Uuid::parse_str(&value).map_err(|_| StoreError::BadValue("cash link id", value))
            };
            let mut stmt = self.conn.prepare(
                "SELECT c.journal_id,c.payment_id,c.source,c.number,c.date,c.payee,
                        c.cash_account,p.party_id
                 FROM cash_transaction c LEFT JOIN payment p ON p.id=c.payment_id
                 ORDER BY c.id",
            )?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                if let Some(payment) = row.get::<_, Option<String>>(1)? {
                    linked.insert(id(payment)?);
                }
                let Some(entry) = journals.remove(&id(text(row, 0)?)?) else {
                    continue;
                };
                let cash_account = text(row, 6)?;
                out.found.push(CashTransaction {
                    source: CashSource::parse(&text(row, 2)?)?,
                    party: row.get::<_, Option<String>>(7)?.map(id).transpose()?,
                    payee: text(row, 5)?,
                    number: text(row, 3)?,
                    date: parse_date(&text(row, 4)?)?,
                    amount: moved_through(&entry, &cash_account),
                    cash_account,
                    entry,
                });
            }
        }

        // A payslip already names its own journal. One that did not credit a
        // cash account was not a check.
        let names: HashMap<Uuid, String> = self
            .employees()?
            .into_iter()
            .map(|employee| (employee.id, employee.name))
            .collect();
        for slip in self.all_payslips()? {
            let Some(entry) = slip.journal_id.and_then(|id| journals.remove(&id)) else {
                continue;
            };
            let Some(cash) = entry.rows.iter().find(|row| {
                row.credit > Cents::ZERO
                    && row.credit == slip.net_pay
                    && cash_accounts.contains(&row.account)
            }) else {
                continue;
            };
            out.found.push(CashTransaction {
                source: CashSource::Payroll,
                party: Some(slip.employee_id),
                payee: names.get(&slip.employee_id).cloned().unwrap_or_default(),
                number: entry.reference.clone(),
                date: parse_date(&slip.run_date)?,
                cash_account: cash.account.clone(),
                amount: slip.net_pay,
                entry,
            });
        }

        // Payments from before the link existed.
        let parties: HashMap<Uuid, PartyRecord> = self
            .parties()?
            .into_iter()
            .map(|record| (record.party.id, record))
            .collect();
        let mut legacy = Vec::new();
        for payment in self.payments()? {
            if linked.contains(&payment.id) {
                continue;
            }
            // Rows from before the kind column all read "payment", so the party
            // decides whether the money came in or went out.
            let source = match CashSource::parse(&payment.kind)? {
                CashSource::Payment
                    if parties
                        .get(&payment.party)
                        .is_some_and(|record| record.kind == PartyKind::Customer) =>
                {
                    CashSource::Receipt
                }
                source => source,
            };
            let journal = legacy_journal(&payment, source, &journals, &cash_accounts);
            legacy.push((source, payment, journal));
        }
        let mut claims: HashMap<Uuid, usize> = HashMap::new();
        for journal in legacy.iter().filter_map(|(_, _, journal)| *journal) {
            *claims.entry(journal).or_default() += 1;
        }
        for (source, payment, journal) in legacy {
            let matched = journal
                .filter(|id| claims[id] == 1)
                .and_then(|id| journals.remove(&id))
                .and_then(|entry| Some((Date::parse(&entry.date).ok()?, entry)));
            let Some((date, entry)) = matched else {
                out.unmatched.push((source, payment));
                continue;
            };
            let cash = entry
                .rows
                .iter()
                .find(|row| is_cash_side(row, &payment, source, &cash_accounts));
            let (cash_account, written) = cash
                .map(|row| (row.account.clone(), row.description.clone()))
                .unwrap_or_default();
            let name = parties
                .get(&payment.party)
                .map(|record| record.party.name.clone())
                .unwrap_or_default();
            // A check's lines carry the payee as typed, which may be the
            // vendor's ID; a settlement's carry a shortened internal id.
            let payee = if source == CashSource::Check
                && !written.is_empty()
                && self.party_fields(payment.party)?.get("Vendor ID") != Some(&written)
            {
                written
            } else {
                name
            };
            out.found.push(CashTransaction {
                source,
                party: Some(payment.party),
                payee,
                number: match source {
                    CashSource::Receipt => first_filled(&entry.reference, &payment.number),
                    _ => first_filled(&payment.number, &entry.reference),
                },
                date,
                cash_account,
                amount: payment.amount,
                entry,
            });
        }
        Ok(out)
    }

    pub fn payments(&self) -> Result<Vec<PaymentRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id,kind,party_id,number,date,period,amount,cash_account,memo
             FROM payment ORDER BY date, id",
        )?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(PaymentRecord {
                id: Uuid::parse_str(&text(row, 0)?).unwrap_or_else(|_| Uuid::new_v4()),
                kind: text(row, 1)?,
                party: Uuid::parse_str(&text(row, 2)?).unwrap_or_else(|_| Uuid::new_v4()),
                number: text(row, 3)?,
                date: text(row, 4)?,
                period: row.get(5)?,
                amount: Cents::from_cents(row.get(6)?),
                cash_account: text(row, 7)?,
                memo: text(row, 8)?,
            });
        }
        Ok(out)
    }

    pub fn documents(&self) -> Result<Vec<DocumentRecord>, StoreError> {
        documents_in(&self.conn)
    }

    /// Settles a party's oldest open documents. The payment, its applications,
    /// the documents' paid totals, the journal and the audit/change rows are
    /// one transaction, so a failed journal leaves nothing behind.
    #[allow(clippy::too_many_arguments)]
    pub fn post_settlement(
        &mut self,
        kind: Settlement,
        party: Uuid,
        date: Date,
        reference: &str,
        amount: Cents,
        accounts: &figtree_core::posting::PostingAccounts,
        details: &PaymentDetails,
    ) -> Result<Payment, StoreError> {
        let period = self.period_for(date)?;
        let entry = match kind {
            Settlement::Receipt => figtree_core::posting::ar_receipt(
                accounts,
                &crate::subledger::date_string(date),
                period,
                reference,
                &party.to_string()[..8],
                amount,
                Cents::ZERO,
            )?,
            Settlement::Payment => figtree_core::posting::ap_payment(
                accounts,
                &crate::subledger::date_string(date),
                period,
                reference,
                &party.to_string()[..8],
                amount,
                Cents::ZERO,
            )?,
        };
        let wanted = match kind {
            Settlement::Receipt => DocumentKind::Invoice,
            Settlement::Payment => DocumentKind::Bill,
        };
        let tx = self.conn.transaction()?;
        let mut open: Vec<Document> = documents_in(&tx)?
            .into_iter()
            .filter(|record| record.kind == wanted && record.document.party == party)
            .map(|record| record.document)
            .filter(|document| document.outstanding() > Cents::ZERO)
            .collect();
        open.sort_by_key(|document| (document.date, document.id));
        let mut payment = Payment::new(party, date, amount);
        let mut left = amount;
        for document in &open {
            if left <= Cents::ZERO {
                break;
            }
            let take = left.min(document.outstanding());
            payment.apply_to(document.id, take);
            left -= take;
        }
        apply_payment_in(&tx, &payment, Some((kind, details)))?;
        crate::insert_journal(&tx, &entry)?;
        let payee = if details.payee.trim().is_empty() {
            tx.query_row(
                "SELECT name FROM party WHERE id=?1",
                params![party.to_string()],
                |row| row.get(0),
            )?
        } else {
            details.payee.trim().to_string()
        };
        // The receipts journal prints the customer's reference; a payment is
        // known by its check number.
        let number = match kind {
            Settlement::Receipt => first_filled(reference, &details.number),
            Settlement::Payment => first_filled(&details.number, reference),
        };
        link_cash_in(
            &tx,
            kind.as_str(),
            &entry,
            Some(payment.id),
            &number,
            date,
            &payee,
            &accounts.bank,
        )?;
        tx.commit()?;
        Ok(payment)
    }

    /// Validates the whole payment against open documents first, so a rejected
    /// payment writes nothing.
    pub fn apply_payment(&mut self, payment: &Payment) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        apply_payment_in(&tx, payment, None)?;
        tx.commit()?;
        Ok(())
    }

    pub fn save_item(&mut self, item: &Item) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO item(id,description,method,on_hand,value) VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(id) DO UPDATE SET description=excluded.description,
               method=excluded.method, on_hand=excluded.on_hand, value=excluded.value",
            params![
                item.id,
                item.description,
                method_string(item.method),
                item.on_hand.thousandths(),
                item.value.cents()
            ],
        )?;
        audit(&tx, "save", "item", &item.id)?;
        change(&tx, "item", &item.id)?;
        tx.commit()?;
        Ok(())
    }

    /// Appends one move and rebuilds the item snapshot from the full move
    /// history, so the item row can never drift from its moves.
    pub fn save_item_move(&mut self, mv: &ItemMove) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        let (description, method) =
            item_row(&tx, &mv.item)?.ok_or_else(|| StoreError::NoItem(mv.item.clone()))?;
        tx.execute(
            "INSERT INTO item_move(item_id,date,kind,qty,cost,lot) VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                mv.item,
                mv.date,
                mv.kind.as_str(),
                mv.qty.thousandths(),
                mv.cost.cents(),
                mv.lot
            ],
        )?;
        let mut item = Item::new(&mv.item, &description, parse_method(&method)?);
        replay(&tx, &mut item)?;
        tx.execute(
            "UPDATE item SET on_hand=?2,value=?3 WHERE id=?1",
            params![item.id, item.on_hand.thousandths(), item.value.cents()],
        )?;
        audit(&tx, "save", "item_move", &item.id)?;
        change(&tx, "item_move", &item.id)?;
        tx.commit()?;
        Ok(())
    }

    /// Every stocked item, by id.
    pub fn items(&self) -> Result<Vec<Item>, StoreError> {
        let mut stmt = self.conn.prepare("SELECT id FROM item ORDER BY id")?;
        let mut rows = stmt.query([])?;
        let mut ids = Vec::new();
        while let Some(row) = rows.next()? {
            ids.push(text(row, 0)?);
        }
        let mut items = Vec::new();
        for id in ids {
            items.push(self.item(&id)?);
        }
        Ok(items)
    }

    pub fn item(&self, id: &str) -> Result<Item, StoreError> {
        let (description, method) =
            item_row(&self.conn, id)?.ok_or_else(|| StoreError::NoItem(id.into()))?;
        let mut item = Item::new(id, &description, parse_method(&method)?);
        replay(&self.conn, &mut item)?;
        Ok(item)
    }

    pub fn item_moves(&self, item: &str) -> Result<Vec<ItemMove>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT date,kind,qty,cost,lot FROM item_move WHERE item_id=?1 ORDER BY id")?;
        let rows = stmt
            .query_map(params![item], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::new();
        for (date, kind, qty, cost, lot) in rows {
            let kind = match kind.as_str() {
                "receipt" => MoveKind::Receipt,
                "issue" => MoveKind::Issue,
                other => return Err(StoreError::BadValue("item_move.kind", other.into())),
            };
            out.push(ItemMove {
                item: item.into(),
                date,
                kind,
                qty: Qty::from_thousandths(qty),
                cost: Cents::from_cents(cost),
                lot: lot.map(|l| l as u32),
            });
        }
        Ok(out)
    }

    pub fn inventory(&self) -> Result<Inventory, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id,description,method FROM item ORDER BY id")?;
        let rows = stmt
            .query_map([], |r| Ok((text(r, 0)?, text(r, 1)?, text(r, 2)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        let mut inventory = Inventory::new();
        for (id, description, method) in rows {
            let mut item = Item::new(&id, &description, parse_method(&method)?);
            replay(&self.conn, &mut item)?;
            inventory.add(item);
        }
        Ok(inventory)
    }

    /// Period a document dated `date` falls in, given the company's first
    /// fiscal month.
    pub fn period_for(&self, date: Date) -> Result<figtree_core::period::Period, StoreError> {
        let info = self.info()?;
        let start = info.fiscal_start_month as i32;
        let month = date.month as i32;
        let offset = (month - start).rem_euclid(12);
        let year = if month >= start {
            date.year
        } else {
            date.year - 1
        };
        Ok(figtree_core::period::Period::new(year, (offset + 1) as u8))
    }
}

pub(crate) fn change(tx: &Connection, entity: &str, id: &str) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO change_log(entity,entity_id,op) VALUES(?1,?2,'save')",
        params![entity, id],
    )?;
    Ok(())
}

fn item_row(conn: &Connection, id: &str) -> Result<Option<(String, String)>, StoreError> {
    let mut stmt = conn.prepare("SELECT description,method FROM item WHERE id=?1")?;
    let mut rows = stmt.query(params![id])?;
    match rows.next()? {
        Some(row) => Ok(Some((text(row, 0)?, text(row, 1)?))),
        None => Ok(None),
    }
}

fn replay(conn: &Connection, item: &mut Item) -> Result<(), StoreError> {
    let mut stmt =
        conn.prepare("SELECT date,kind,qty,cost,lot FROM item_move WHERE item_id=?1 ORDER BY id")?;
    let moves = stmt
        .query_map(params![item.id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, Option<i64>>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (date, kind, qty, cost, lot) in moves {
        let qty = Qty::from_thousandths(qty);
        match kind.as_str() {
            "receipt" => {
                item.receive(&date, qty, Cents::from_cents(cost))?;
            }
            "issue" => {
                item.issue(&date, qty, lot.map(|l| l as u32))?;
            }
            other => return Err(StoreError::BadValue("item_move.kind", other.into())),
        }
    }
    Ok(())
}

type PartyRaw = (String, String, String, i64, i64, i64, Option<i64>, i64, i64);

fn party_raw(row: &Row<'_>) -> rusqlite::Result<PartyRaw> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
    ))
}

fn party_from_raw(raw: PartyRaw) -> Result<PartyRecord, StoreError> {
    let (
        id,
        name,
        kind,
        net_days,
        discount_days,
        discount_percent,
        credit_limit,
        inactive,
        terms_known,
    ) = raw;
    Ok(PartyRecord {
        party: Party {
            id: Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4()),
            name,
            terms: Terms {
                net_days,
                discount_days,
                discount_percent,
            },
            credit_limit: credit_limit.map(Cents::from_cents),
            open_balance: Cents::ZERO,
        },
        kind: PartyKind::parse(&kind)?,
        inactive: inactive != 0,
        terms_known: terms_known != 0,
    })
}

/// Writes one party inside the caller's transaction.
pub(crate) fn save_party_in(tx: &Connection, record: &PartyRecord) -> Result<(), StoreError> {
    let party = &record.party;
    tx.execute(
        "INSERT INTO party(id,name,kind,net_days,discount_days,discount_percent,credit_limit,inactive,terms_known)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)
         ON CONFLICT(id) DO UPDATE SET
           name=excluded.name, kind=excluded.kind, net_days=excluded.net_days,
           discount_days=excluded.discount_days,
           discount_percent=excluded.discount_percent,
           credit_limit=excluded.credit_limit, inactive=excluded.inactive,
           terms_known=excluded.terms_known",
        params![
            party.id.to_string(),
            party.name,
            record.kind.as_str(),
            party.terms.net_days,
            party.terms.discount_days,
            party.terms.discount_percent,
            party.credit_limit.map(Cents::cents),
            record.inactive as i64,
            record.terms_known as i64
        ],
    )?;
    audit(tx, "save", "party", &party.id.to_string())?;
    change(tx, "party", &party.id.to_string())?;
    Ok(())
}

/// Replaces every stored field of one party inside the caller's transaction.
fn write_party_fields_in(
    tx: &Connection,
    party_id: Uuid,
    fields: &std::collections::BTreeMap<String, String>,
) -> Result<(), StoreError> {
    tx.execute(
        "DELETE FROM party_field WHERE party_id=?1",
        params![party_id.to_string()],
    )?;
    for (label, value) in fields {
        if value.trim().is_empty() {
            continue;
        }
        tx.execute(
            "INSERT INTO party_field(party_id,label,value) VALUES(?1,?2,?3)",
            params![party_id.to_string(), label, value],
        )?;
    }
    change(tx, "party_field", &party_id.to_string())?;
    Ok(())
}

/// Replaces one document's item lines inside the caller's transaction, bound to
/// the document id the posting wrote.
fn write_document_lines_in(
    tx: &Connection,
    document_id: Uuid,
    lines: &[DocumentLineRecord],
) -> Result<(), StoreError> {
    tx.execute(
        "DELETE FROM document_line WHERE document_id=?1",
        params![document_id.to_string()],
    )?;
    for line in lines {
        tx.execute(
            "INSERT INTO document_line(document_id,line_no,item,description,quantity,
                                       unit_price,amount_cents,cost_cents,account)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                document_id.to_string(),
                line.line_no,
                line.item,
                line.description,
                line.quantity,
                line.unit_price,
                line.amount.cents(),
                line.cost.cents(),
                line.account
            ],
        )?;
    }
    audit(tx, "save", "document_line", &document_id.to_string())?;
    Ok(())
}

fn first_filled(first: &str, second: &str) -> String {
    if first.trim().is_empty() {
        second.trim().to_string()
    } else {
        first.trim().to_string()
    }
}

/// The net amount an entry moved through one account, whichever way it went.
fn moved_through(entry: &JournalEntry, account: &str) -> Cents {
    let net = entry
        .rows
        .iter()
        .filter(|row| row.account == account)
        .fold(Cents::ZERO, |sum, row| sum + row.credit - row.debit);
    if net < Cents::ZERO {
        Cents::ZERO - net
    } else {
        net
    }
}

/// Records what a cash journal is, inside the transaction that posts it. The
/// journal's own audit and change rows cover the link.
#[allow(clippy::too_many_arguments)]
fn link_cash_in(
    tx: &Connection,
    source: &str,
    entry: &JournalEntry,
    payment: Option<Uuid>,
    number: &str,
    date: Date,
    payee: &str,
    cash_account: &str,
) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO cash_transaction(journal_id,payment_id,source,number,date,payee,cash_account)
         VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![
            entry.id.to_string(),
            payment.map(|id| id.to_string()),
            source,
            number,
            date_string(date),
            payee,
            cash_account
        ],
    )?;
    Ok(())
}

/// Whether a journal line is the cash side of an older payment row.
fn is_cash_side(
    row: &figtree_core::journal::JournalRow,
    payment: &PaymentRecord,
    source: CashSource,
    cash_accounts: &HashSet<String>,
) -> bool {
    let moved = if source == CashSource::Receipt {
        row.debit
    } else {
        row.credit
    };
    moved == payment.amount
        && cash_accounts.contains(&row.account)
        && (payment.cash_account.is_empty() || payment.cash_account == row.account)
}

/// The one journal an unlinked payment can have posted, or none when nothing
/// fits or several do.
fn legacy_journal(
    payment: &PaymentRecord,
    source: CashSource,
    journals: &HashMap<Uuid, JournalEntry>,
    cash_accounts: &HashSet<String>,
) -> Option<Uuid> {
    let paid_on = Date::parse(&payment.date).ok();
    let party = payment.party.to_string();
    let mut fits: Vec<&JournalEntry> = journals
        .values()
        .filter(|entry| {
            let Some(cash) = entry
                .rows
                .iter()
                .find(|row| is_cash_side(row, payment, source, cash_accounts))
            else {
                return false;
            };
            let same_day = paid_on.is_some() && Date::parse(&entry.date).ok() == paid_on;
            // The wording and line text the posting code itself writes.
            let settled = |word: &str| {
                same_day
                    && entry.description == format!("{word} {}", entry.reference)
                    && cash.description == party[..8]
            };
            !entry.reversing
                && match source {
                    CashSource::Receipt => settled("Receipt"),
                    CashSource::Payment => settled("Payment"),
                    // Older builds stamped the row with the system date, so a
                    // numbered check is known by its number instead.
                    CashSource::Check => {
                        entry.reference == payment.number
                            && (same_day || !payment.number.is_empty())
                            && entry.rows.len() == 2
                            && entry.rows[0].description == entry.rows[1].description
                    }
                    CashSource::Payroll => false,
                }
        })
        .collect();
    if fits.len() > 1 && !payment.number.is_empty() {
        fits.retain(|entry| entry.reference == payment.number);
    }
    match fits.as_slice() {
        [entry] => Some(entry.id),
        _ => None,
    }
}

/// Writes one payment row inside the caller's transaction.
fn insert_payment_in(
    tx: &Connection,
    payment: &Payment,
    kind: &str,
    details: &PaymentDetails,
) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO payment(id,kind,party_id,number,date,period,amount,cash_account,memo)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            payment.id.to_string(),
            kind,
            payment.party.to_string(),
            details.number,
            date_string(payment.date),
            details.period,
            payment.amount.cents(),
            details.cash_account,
            details.memo
        ],
    )?;
    Ok(())
}

/// Validates a payment against the documents stored in `conn` and writes the
/// payment, its applications, the paid totals and the audit/change rows inside
/// the caller's transaction. `settled` fills the Payment List columns; a direct
/// caller leaves them at the schema's defaults.
fn apply_payment_in(
    tx: &Connection,
    payment: &Payment,
    settled: Option<(Settlement, &PaymentDetails)>,
) -> Result<(), StoreError> {
    let mut documents: Vec<Document> = documents_in(tx)?
        .into_iter()
        .map(|record| record.document)
        .collect();
    arap::apply_payment(payment, &mut documents)?;
    let mut applied: Vec<(Uuid, Cents)> = Vec::new();
    for application in &payment.applications {
        match applied
            .iter_mut()
            .find(|(id, _)| *id == application.document)
        {
            Some((_, total)) => *total += application.amount,
            None => applied.push((application.document, application.amount)),
        }
    }
    match settled {
        Some((kind, details)) => insert_payment_in(tx, payment, kind.as_str(), details)?,
        None => {
            tx.execute(
                "INSERT INTO payment(id,party_id,date,amount) VALUES(?1,?2,?3,?4)",
                params![
                    payment.id.to_string(),
                    payment.party.to_string(),
                    date_string(payment.date),
                    payment.amount.cents()
                ],
            )?;
        }
    }
    for (document, amount) in applied {
        tx.execute(
            "INSERT INTO party_application(payment_id,document_id,amount) VALUES(?1,?2,?3)",
            params![payment.id.to_string(), document.to_string(), amount.cents()],
        )?;
    }
    for document in &documents {
        if document.applied.iter().any(|a| a.payment == payment.id) {
            tx.execute(
                "UPDATE party_document SET paid=?2 WHERE id=?1",
                params![document.id.to_string(), document.paid.cents()],
            )?;
        }
    }
    audit(tx, "save", "payment", &payment.id.to_string())?;
    change(tx, "payment", &payment.id.to_string())?;
    Ok(())
}

/// Reads every document and its applications.
fn documents_in(conn: &Connection) -> Result<Vec<DocumentRecord>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT id,party_id,kind,date,due_date,amount,paid,
                net_days,discount_days,discount_percent,number
         FROM party_document ORDER BY date, id",
    )?;
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let id = Uuid::parse_str(&text(row, 0)?).unwrap_or_else(|_| Uuid::new_v4());
        let party = Uuid::parse_str(&text(row, 1)?).unwrap_or_else(|_| Uuid::new_v4());
        let kind = DocumentKind::parse(&text(row, 2)?)?;
        let date: String = row.get(3)?;
        let due_date: String = row.get(4)?;
        let terms = Terms {
            net_days: row.get(7)?,
            discount_days: row.get(8)?,
            discount_percent: row.get(9)?,
        };
        let mut applied = conn.prepare(
            "SELECT payment_id,amount FROM party_application
             WHERE document_id=?1 ORDER BY payment_id",
        )?;
        let applied = applied
            .query_map(params![id.to_string()], |r| {
                Ok(arap::Applied {
                    payment: Uuid::parse_str(&r.get::<_, String>(0)?)
                        .unwrap_or_else(|_| Uuid::new_v4()),
                    amount: Cents::from_cents(r.get(1)?),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let number: String = row.get(10)?;
        out.push(DocumentRecord {
            number,
            document: Document {
                id,
                party,
                date: parse_date(&date)?,
                due_date: parse_date(&due_date)?,
                amount: Cents::from_cents(row.get(5)?),
                paid: Cents::from_cents(row.get(6)?),
                applied,
            },
            kind,
            terms,
        });
    }
    Ok(out)
}

/// Writes one document inside the caller's transaction.
fn save_document_in(tx: &Connection, record: &DocumentRecord) -> Result<(), StoreError> {
    let document = &record.document;
    tx.execute(
        "INSERT INTO party_document(id,party_id,kind,date,due_date,amount,paid,
                                    net_days,discount_days,discount_percent,number)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
         ON CONFLICT(id) DO UPDATE SET
           party_id=excluded.party_id, kind=excluded.kind, date=excluded.date,
           due_date=excluded.due_date, amount=excluded.amount, paid=excluded.paid,
           net_days=excluded.net_days, discount_days=excluded.discount_days,
           discount_percent=excluded.discount_percent, number=excluded.number",
        params![
            document.id.to_string(),
            document.party.to_string(),
            record.kind.as_str(),
            date_string(document.date),
            date_string(document.due_date),
            document.amount.cents(),
            document.paid.cents(),
            record.terms.net_days,
            record.terms.discount_days,
            record.terms.discount_percent,
            record.number
        ],
    )?;
    tx.execute(
        "DELETE FROM party_application WHERE document_id=?1",
        params![document.id.to_string()],
    )?;
    for applied in &document.applied {
        tx.execute(
            "INSERT INTO party_application(payment_id,document_id,amount) VALUES(?1,?2,?3)",
            params![
                applied.payment.to_string(),
                document.id.to_string(),
                applied.amount.cents()
            ],
        )?;
    }
    audit(tx, "save", "party_document", &document.id.to_string())?;
    change(tx, "party_document", &document.id.to_string())?;
    Ok(())
}

/// One typed field of a maintain window, keyed by the reference's label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyField {
    pub party_id: Uuid,
    pub label: String,
    pub value: String,
}

impl CompanyDb {
    /// Replaces every stored field for one party inside a transaction, so a
    /// window save never leaves half of a customer behind.
    pub fn save_party_fields(
        &mut self,
        party_id: Uuid,
        fields: &std::collections::BTreeMap<String, String>,
    ) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        write_party_fields_in(&tx, party_id, fields)?;
        tx.commit()?;
        Ok(())
    }

    /// Stored fields for one party, in label order.
    pub fn party_fields(
        &self,
        party_id: Uuid,
    ) -> Result<std::collections::BTreeMap<String, String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT label, value FROM party_field WHERE party_id=?1 ORDER BY label")?;
        let rows = stmt.query_map(params![party_id.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut out = std::collections::BTreeMap::new();
        for row in rows {
            let (label, value) = row?;
            out.insert(label, value);
        }
        Ok(out)
    }
}

/// One item line of an invoice or bill, as it was typed into the grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLineRecord {
    pub document_id: Uuid,
    pub line_no: i64,
    pub item: String,
    pub description: String,
    pub quantity: String,
    pub unit_price: String,
    pub amount: Cents,
    /// What the item cost the company, from its last unit cost.
    pub cost: Cents,
    pub account: String,
}

impl CompanyDb {
    /// Replaces the stored lines of one document. Lines are part of the record,
    /// so the write is one transaction and leaves an audit row.
    pub fn save_document_lines(
        &mut self,
        document_id: Uuid,
        lines: &[DocumentLineRecord],
    ) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        write_document_lines_in(&tx, document_id, lines)?;
        tx.commit()?;
        Ok(())
    }

    /// Every stored item line, in document and line order.
    pub fn document_lines(&self) -> Result<Vec<DocumentLineRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT document_id,line_no,item,description,quantity,unit_price,amount_cents,
                    cost_cents,account
             FROM document_line ORDER BY document_id, line_no",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(DocumentLineRecord {
                document_id: Uuid::parse_str(&text(row, 0)?)
                    .map_err(|_| rusqlite::Error::InvalidQuery)?,
                line_no: row.get(1)?,
                item: text(row, 2)?,
                description: text(row, 3)?,
                quantity: text(row, 4)?,
                unit_price: text(row, 5)?,
                amount: Cents::from_cents(row.get(6)?),
                cost: Cents::from_cents(row.get(7)?),
                account: text(row, 8)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}
