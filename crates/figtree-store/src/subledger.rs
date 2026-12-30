//! Receivables/payables and inventory persistence.
//!
//! Item rows hold a snapshot of on-hand quantity and value; the authoritative
//! state is the ordered `item_move` history, replayed on load.
use crate::{audit, CompanyDb, StoreError};
use figtree_core::arap::{self, Date, Document, Party, Payment, Terms};
use figtree_core::inventory::{CostingMethod, Inventory, Item, Qty};
use figtree_core::money::Cents;
use rusqlite::{params, Connection, Row};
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
/// own Payment id: the display kind (`payment` or `receipt`), the check or
/// receipt number, the period, the cash account and the memo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentDetails {
    pub kind: String,
    pub number: String,
    pub period: i64,
    pub cash_account: String,
    pub memo: String,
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
        let tx = self.conn.transaction()?;
        save_party_in(&tx, record)?;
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

    /// Writes one payment row where the posting does not write its own, as a
    /// written check does (capture p-582 lists them).
    #[allow(clippy::too_many_arguments)]
    pub fn insert_payment(
        &self,
        kind: &str,
        party: Uuid,
        number: &str,
        date: &str,
        period: i64,
        amount: Cents,
        cash_account: &str,
        memo: &str,
    ) -> Result<Uuid, StoreError> {
        let id = Uuid::new_v4();
        self.conn.execute(
            "INSERT INTO payment
             (id,kind,party_id,number,date,period,amount,cash_account,memo)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                id.to_string(),
                kind,
                party.to_string(),
                number,
                date,
                period,
                amount.cents(),
                cash_account,
                memo
            ],
        )?;
        Ok(id)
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
        apply_payment_in(&tx, &payment, Some(details))?;
        crate::insert_journal(&tx, &entry)?;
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

/// Validates a payment against the documents stored in `conn` and writes the
/// payment, its applications, the paid totals and the audit/change rows inside
/// the caller's transaction. `details` fills the Payment List columns; a direct
/// caller leaves them at the schema's defaults.
fn apply_payment_in(
    tx: &Connection,
    payment: &Payment,
    details: Option<&PaymentDetails>,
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
    match details {
        Some(details) => {
            tx.execute(
                "INSERT INTO payment(id,kind,party_id,number,date,period,amount,cash_account,memo)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    payment.id.to_string(),
                    details.kind,
                    payment.party.to_string(),
                    details.number,
                    date_string(payment.date),
                    details.period,
                    payment.amount.cents(),
                    details.cash_account,
                    details.memo
                ],
            )?;
        }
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
        let tx = self.conn.unchecked_transaction()?;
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
        change(&tx, "party_field", &party_id.to_string())?;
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
