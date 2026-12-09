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
            })?;
        }
        Ok(())
    }
}
