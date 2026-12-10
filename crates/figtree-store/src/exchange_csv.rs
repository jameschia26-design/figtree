//! The same company as four CSVs, in the shapes a list export already has.
//!
//! The JSON document next door is for a reader that can carry identifiers and
//! checksums. Not every reader can: a spreadsheet, or an importer that only
//! knows Peachtree's own list exports. Those four files are the chart with a
//! balance column, the general journal with one signed amount per distribution,
//! and the two party lists.
//!
//! Conventions, so another reader cannot disagree:
//! - money is decimal text (`-1234.56`), never a float;
//! - a journal amount is signed, debit positive and credit negative, so a
//!   transaction that balances sums to zero;
//! - `Transaction Number` is the entry's position in this export, so two
//!   entries on one date never merge.

use crate::exchange::Exchange;
use crate::StoreError;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// Cents as decimal text, the one form both sides read exactly.
fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.abs();
    format!("{sign}{}.{:02}", cents / 100, cents % 100)
}

/// One cell, quoted when it would otherwise split the row.
fn cell(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

fn row(out: &mut String, cells: &[String]) {
    let line: Vec<String> = cells.iter().map(|c| cell(c)).collect();
    out.push_str(&line.join(","));
    out.push('\n');
}

impl Exchange {
    /// The chart with each account's net movement: `Chart of Accounts.csv`.
    ///
    /// A balance column, not a debit and a credit one: the account already says
    /// which side is normal, and a reader that wants the split has the journal.
    pub fn chart_csv(&self) -> String {
        let mut out = String::from("Account ID,Account Description,Account Type,Balance\n");
        for account in &self.accounts {
            row(
                &mut out,
                &[
                    account.number.clone(),
                    account.description.clone(),
                    account.kind.label().to_string(),
                    money(self.balance(&account.number)),
                ],
            );
        }
        out
    }

    /// One row per distribution: `General Journal.csv`.
    pub fn journal_csv(&self) -> String {
        let mut out =
            String::from("Date,Transaction Number,Account ID,Description,Reference,Amount\n");
        for (number, entry) in self.journals.iter().enumerate() {
            let number = (number + 1).to_string();
            for line in &entry.rows {
                let signed = line.debit.cents() - line.credit.cents();
                let description = if line.description.is_empty() {
                    entry.description.clone()
                } else {
                    line.description.clone()
                };
                row(
                    &mut out,
                    &[
                        entry.date.clone(),
                        number.clone(),
                        line.account.clone(),
                        description,
                        entry.reference.clone(),
                        money(signed),
                    ],
                );
            }
        }
        out
    }

    /// Both party lists, one file each, keyed by the file name a reader expects.
    pub fn party_csvs(&self) -> [(&'static str, String); 2] {
        let mut customer = String::from("Name,Balance\n");
        let mut vendor = String::from("Name,Balance\n");
        // No ID column on purpose: this build reads no party identifier from a
        // backup, so a reader that needs one generates its own rather than
        // matching against a number that would be made up here.
        for party in &self.parties {
            let target = if party.kind == "customer" {
                &mut customer
            } else {
                &mut vendor
            };
            row(target, &[party.name.clone(), money(0)]);
        }
        [("Customer List.csv", customer), ("Vendor List.csv", vendor)]
    }

    /// Writes the four files into `dir`, returning their paths.
    pub fn write_csv_dir(&self, dir: &Path) -> Result<Vec<std::path::PathBuf>, StoreError> {
        let mut files = vec![
            ("Chart of Accounts.csv".to_string(), self.chart_csv()),
            ("General Journal.csv".to_string(), self.journal_csv()),
        ];
        for (name, text) in self.party_csvs() {
            files.push((name.to_string(), text));
        }
        std::fs::create_dir_all(dir).map_err(|e| StoreError::Exchange(e.to_string()))?;
        let mut written = Vec::with_capacity(files.len());
        for (name, text) in files {
            let path = dir.join(name);
            std::fs::write(&path, text).map_err(|e| StoreError::Exchange(e.to_string()))?;
            written.push(path);
        }
        Ok(written)
    }

    /// Debits minus credits for one account, over the journals in this document.
    fn balance(&self, account: &str) -> i64 {
        let mut totals: BTreeMap<&str, i64> = BTreeMap::new();
        for entry in &self.journals {
            for line in &entry.rows {
                if line.account == account {
                    *totals.entry(account).or_default() += line.debit.cents() - line.credit.cents();
                }
            }
        }
        totals.get(account).copied().unwrap_or(0)
    }

    /// A one-line summary of what the CSVs hold, for a caller's log.
    pub fn csv_summary(&self) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "{} accounts, {} journals, {} lines, {} parties",
            self.accounts.len(),
            self.journals.len(),
            self.journals.iter().map(|j| j.rows.len()).sum::<usize>(),
            self.parties.len()
        );
        out
    }
}
