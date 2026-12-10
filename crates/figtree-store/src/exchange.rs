//! A company in one neutral JSON document.
//!
//! The desktop app and any other reader of the same company need a format that
//! neither owns. This is it: the chart, the journals and the parties, with the
//! identifiers the records already carry, plus a checksum per table so a
//! damaged file is refused whole instead of imported halfway.
//!
//! Amounts are integer cents, dates are `YYYY-MM-DD`, and nothing is rounded.

use crate::subledger::PartyRecord;
use crate::PartyKind;
use crate::{CompanyDb, StoreError};
use figtree_core::account::Account;
use figtree_core::arap::{Party, Terms};
use figtree_core::journal::JournalEntry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

/// Bumped when a field changes meaning. A reader refuses a version it does not
/// know rather than guessing at the fields it does not recognise.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExchangeParty {
    /// `"customer"` or `"vendor"`.
    pub kind: String,
    pub name: String,
    pub net_days: i64,
    pub discount_days: i64,
    pub discount_percent: i64,
    pub inactive: bool,
    /// False when the terms in this record are a placeholder because the source
    /// backup states terms this build cannot read. A reader that cares about
    /// terms must check this before trusting the three numbers above.
    #[serde(default = "terms_known_default")]
    pub terms_known: bool,
}

fn terms_known_default() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exchange {
    pub format: u32,
    pub company: String,
    pub accounts: Vec<Account>,
    pub journals: Vec<JournalEntry>,
    pub parties: Vec<ExchangeParty>,
    /// One hex checksum per table, over that table's own JSON.
    pub checksums: BTreeMap<String, String>,
}

/// Cents as decimal text: `-1234.56`. The comparison sheet never carries a
/// float, so a reader in another language cannot round it differently.
fn amount(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.abs();
    format!("{sign}{}.{:02}", cents / 100, cents % 100)
}

fn checksum<T: Serialize>(value: &T) -> Result<String, StoreError> {
    let json = serde_json::to_string(value).map_err(|e| StoreError::Exchange(e.to_string()))?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    json.hash(&mut hasher);
    Ok(format!("{:016x}", hasher.finish()))
}

impl Exchange {
    /// Reads everything the format carries out of a company.
    pub fn read(db: &CompanyDb) -> Result<Self, StoreError> {
        let accounts = db.chart()?.accounts().to_vec();
        let journals = db.journals()?;
        let mut parties: Vec<ExchangeParty> = db
            .parties()?
            .into_iter()
            .map(|record| ExchangeParty {
                kind: match record.kind {
                    PartyKind::Customer => "customer",
                    PartyKind::Vendor => "vendor",
                }
                .to_string(),
                name: record.party.name,
                net_days: record.party.terms.net_days,
                discount_days: record.party.terms.discount_days,
                discount_percent: record.party.terms.discount_percent,
                inactive: record.inactive,
                terms_known: record.terms_known,
            })
            .collect();
        parties.sort_by(|a, b| (&a.kind, &a.name).cmp(&(&b.kind, &b.name)));
        let mut checksums = BTreeMap::new();
        checksums.insert("accounts".into(), checksum(&accounts)?);
        checksums.insert("journals".into(), checksum(&journals)?);
        checksums.insert("parties".into(), checksum(&parties)?);
        Ok(Self {
            format: FORMAT_VERSION,
            company: db.company_name()?,
            accounts,
            journals,
            parties,
            checksums,
        })
    }

    /// The comparison sheet the compatibility harness reads: what each account
    /// ends up owing or holding, and what each journal line says, with amounts
    /// as plain decimal text so a program in another language can read them.
    ///
    /// Two exports of the same backup must agree here to the cent; the checksums
    /// above guard the document, this guards the numbers.
    pub fn comparison(&self) -> serde_json::Value {
        use serde_json::json;
        let mut totals: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
        for account in &self.accounts {
            totals.insert(account.number.as_str(), (0, 0));
        }
        let mut journals = Vec::with_capacity(self.journals.len());
        for entry in &self.journals {
            let mut lines = Vec::with_capacity(entry.rows.len());
            for row in &entry.rows {
                let (debit, credit) = (row.debit.cents(), row.credit.cents());
                if let Some(total) = totals.get_mut(row.account.as_str()) {
                    total.0 += debit;
                    total.1 += credit;
                }
                lines.push(json!({
                    "account": row.account,
                    "description": row.description,
                    "debit": amount(debit),
                    "credit": amount(credit),
                }));
            }
            journals.push(json!({
                "date": entry.date,
                "reference": entry.reference,
                "description": entry.description,
                "lines": lines,
            }));
        }
        let accounts: Vec<serde_json::Value> = self
            .accounts
            .iter()
            .map(|account| {
                let (debit, credit) = totals[account.number.as_str()];
                json!({
                    "number": account.number,
                    "description": account.description,
                    "type": account.kind.label(),
                    "normal_balance": if account.kind.is_credit_balance() { "credit" } else { "debit" },
                    "debit": amount(debit),
                    "credit": amount(credit),
                })
            })
            .collect();
        json!({
            "format": self.format,
            "company": self.company,
            "accounts": accounts,
            "journals": journals,
            "journal_totals": {
                "debit": amount(self.journals.iter().map(|e| e.totals().0.cents()).sum()),
                "credit": amount(self.journals.iter().map(|e| e.totals().1.cents()).sum()),
            },
        })
    }

    pub fn to_comparison_json(&self) -> Result<String, StoreError> {
        serde_json::to_string_pretty(&self.comparison())
            .map_err(|e| StoreError::Exchange(e.to_string()))
    }

    pub fn to_json(&self) -> Result<String, StoreError> {
        serde_json::to_string_pretty(self).map_err(|e| StoreError::Exchange(e.to_string()))
    }

    pub fn from_json(text: &str) -> Result<Self, StoreError> {
        let exchange: Self =
            serde_json::from_str(text).map_err(|e| StoreError::Exchange(e.to_string()))?;
        exchange.verify()?;
        Ok(exchange)
    }

    /// Refuses a document whose version, table checksum or balance is wrong.
    fn verify(&self) -> Result<(), StoreError> {
        if self.format != FORMAT_VERSION {
            return Err(StoreError::Exchange(format!(
                "format {} is not the one this build reads ({FORMAT_VERSION})",
                self.format
            )));
        }
        for (table, expected) in &self.checksums {
            let actual = match table.as_str() {
                "accounts" => checksum(&self.accounts)?,
                "journals" => checksum(&self.journals)?,
                "parties" => checksum(&self.parties)?,
                other => {
                    return Err(StoreError::Exchange(format!("unknown table {other}")));
                }
            };
            if &actual != expected {
                return Err(StoreError::Exchange(format!(
                    "{table} does not match its checksum"
                )));
            }
        }
        for entry in &self.journals {
            if !entry.out_of_balance().is_zero() {
                return Err(StoreError::Exchange(format!(
                    "journal {} does not balance",
                    entry.reference
                )));
            }
        }
        Ok(())
    }

    /// Writes the whole document into an empty company: every account, every
    /// journal and every party, or an error naming the record that stopped it.
    /// The identifiers travel with the records, so two imports of the same
    /// document produce the same company.
    pub fn write(&self, db: &mut CompanyDb) -> Result<(), StoreError> {
        self.verify()?;
        if !db.chart()?.accounts().is_empty() {
            return Err(StoreError::Exchange(
                "the company already holds a chart".into(),
            ));
        }
        for account in &self.accounts {
            db.add_account(account)?;
        }
        for entry in &self.journals {
            db.save_journal(entry)?;
        }
        for party in &self.parties {
            let kind = match party.kind.as_str() {
                "customer" => PartyKind::Customer,
                "vendor" => PartyKind::Vendor,
                other => {
                    return Err(StoreError::Exchange(format!("unknown party kind {other}")));
                }
            };
            let mut record = Party::new(
                &party.name,
                Terms {
                    net_days: party.net_days,
                    discount_days: party.discount_days,
                    discount_percent: party.discount_percent,
                },
            );
            record.open_balance = figtree_core::money::Cents::ZERO;
            db.save_party(&PartyRecord {
                party: record,
                kind,
                inactive: party.inactive,
                terms_known: party.terms_known,
            })?;
        }
        Ok(())
    }
}
