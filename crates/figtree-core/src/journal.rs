//! General journal entries and posting, including Peachtree's save-time checks.
use crate::account::{AccountType, Chart, ChartError};
use crate::money::Cents;
use crate::period::{Period, PeriodError, PeriodSettings};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalRow {
    pub account: String,
    pub description: String,
    pub debit: Cents,
    pub credit: Cents,
    pub job: Option<String>,
}

impl JournalRow {
    pub fn debit(account: &str, description: &str, amount: Cents) -> Self {
        Self {
            account: account.into(),
            description: description.into(),
            debit: amount,
            credit: Cents::ZERO,
            job: None,
        }
    }

    pub fn credit(account: &str, description: &str, amount: Cents) -> Self {
        Self {
            account: account.into(),
            description: description.into(),
            debit: Cents::ZERO,
            credit: amount,
            job: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: Uuid,
    pub date: String,
    pub period: Period,
    pub reference: String,
    pub description: String,
    pub reversing: bool,
    pub rows: Vec<JournalRow>,
    pub posted: bool,
}

impl JournalEntry {
    pub fn totals(&self) -> (Cents, Cents) {
        let mut dr = Cents::ZERO;
        let mut cr = Cents::ZERO;
        for r in &self.rows {
            dr += r.debit;
            cr += r.credit;
        }
        (dr, cr)
    }

    pub fn out_of_balance(&self) -> Cents {
        let (dr, cr) = self.totals();
        dr - cr
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PostError {
    #[error("entry is out of balance by {0}")]
    OutOfBalance(Cents),
    #[error("entry has no lines")]
    Empty,
    #[error("account {0} does not exist")]
    NoAccount(String),
    #[error("account {0} is inactive")]
    InactiveAccount(String),
    #[error("account {0} has no debit or credit")]
    EmptyLine(String),
    #[error("unable to find the retained earnings account")]
    NoRetainedEarnings,
    #[error(transparent)]
    Period(#[from] PeriodError),
    #[error(transparent)]
    Chart(#[from] ChartError),
}

/// Peachtree refuses to save any journal until the company has a retained
/// earnings account, even when the entry itself does not touch equity.
pub fn company_can_save(chart: &Chart) -> Result<(), PostError> {
    match chart.retained_earnings() {
        Some(_) => Ok(()),
        None => Err(PostError::NoRetainedEarnings),
    }
}

pub fn validate(
    entry: &JournalEntry,
    chart: &Chart,
    periods: &PeriodSettings,
) -> Result<(), PostError> {
    company_can_save(chart)?;
    if entry.rows.is_empty() {
        return Err(PostError::Empty);
    }
    let oob = entry.out_of_balance();
    if !oob.is_zero() {
        return Err(PostError::OutOfBalance(oob));
    }
    if !periods.is_open(entry.period) {
        return Err(PostError::Period(PeriodError::Closed {
            period: entry.period,
        }));
    }
    for row in &entry.rows {
        let account = chart
            .get(&row.account)
            .ok_or_else(|| PostError::NoAccount(row.account.clone()))?;
        if account.inactive {
            return Err(PostError::InactiveAccount(row.account.clone()));
        }
        if row.debit.is_zero() && row.credit.is_zero() {
            return Err(PostError::EmptyLine(row.account.clone()));
        }
        if !row.debit.is_zero() && !row.credit.is_zero() {
            return Err(PostError::EmptyLine(row.account.clone()));
        }
    }
    Ok(())
}

/// Signed movement for one account: debits positive, credits negative.
pub fn net(row: &JournalRow) -> Cents {
    row.debit - row.credit
}

/// Trial balance row: `debit`/`credit` are the account's net side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialRow {
    pub account: String,
    pub description: String,
    pub kind: AccountType,
    pub debit: Cents,
    pub credit: Cents,
}

pub fn trial_balance(chart: &Chart, posted: &[JournalEntry]) -> Vec<TrialRow> {
    let mut balances: Vec<(String, Cents)> = Vec::new();
    for entry in posted.iter().filter(|e| e.posted) {
        for row in &entry.rows {
            let value = net(row);
            match balances.iter_mut().find(|(a, _)| a == &row.account) {
                Some((_, b)) => *b += value,
                None => balances.push((row.account.clone(), value)),
            }
        }
    }
    let mut out = Vec::new();
    for (number, balance) in balances {
        if balance.is_zero() {
            continue;
        }
        if let Some(account) = chart.get(&number) {
            let (debit, credit) = if balance > Cents::ZERO {
                (balance, Cents::ZERO)
            } else {
                (Cents::ZERO, -balance)
            };
            out.push(TrialRow {
                account: account.number.clone(),
                description: account.description.clone(),
                kind: account.kind,
                debit,
                credit,
            });
        }
    }
    out.sort_by(|a, b| a.account.cmp(&b.account));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::Chart;

    fn company() -> (Chart, PeriodSettings) {
        let mut chart = Chart::default();
        chart
            .add(Chart::new_account(
                "1000",
                "Synthetic Cash",
                AccountType::Cash,
            ))
            .unwrap();
        chart
            .add(Chart::new_account(
                "3000",
                "Synthetic Capital",
                AccountType::EquityDoesntClose,
            ))
            .unwrap();
        let periods = PeriodSettings::new(1, Period::new(2026, 12));
        (chart, periods)
    }

    fn funding() -> JournalEntry {
        JournalEntry {
            id: Uuid::new_v4(),
            date: "12/05/26".into(),
            period: Period::new(2026, 12),
            reference: String::new(),
            description: "Synthetic funding".into(),
            reversing: false,
            rows: vec![
                JournalRow::debit(
                    "1000",
                    "Synthetic funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
                JournalRow::credit(
                    "3000",
                    "Synthetic funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
            ],
            posted: false,
        }
    }

    #[test]
    fn saving_needs_a_retained_earnings_account() {
        // Reference VM: "Unable to find the Retained Earnings Account."
        let (chart, periods) = company();
        let entry = funding();
        assert_eq!(
            validate(&entry, &chart, &periods),
            Err(PostError::NoRetainedEarnings)
        );
    }

    #[test]
    fn a_balanced_entry_posts_and_shows_in_the_trial_balance() {
        let (mut chart, periods) = company();
        chart
            .add(Chart::new_account(
                "3100",
                "Synthetic Retained Earnings",
                AccountType::EquityRetainedEarnings,
            ))
            .unwrap();
        let mut entry = funding();
        validate(&entry, &chart, &periods).unwrap();
        entry.posted = true;
        let rows = trial_balance(&chart, std::slice::from_ref(&entry));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].account, "1000");
        assert_eq!(rows[0].debit.display(), "1,250.00");
        assert_eq!(rows[1].account, "3000");
        assert_eq!(rows[1].credit.display(), "1,250.00");
    }

    #[test]
    fn closed_period_and_unbalanced_entries_are_refused() {
        let (mut chart, mut periods) = company();
        chart
            .add(Chart::new_account(
                "3100",
                "Synthetic Retained Earnings",
                AccountType::EquityRetainedEarnings,
            ))
            .unwrap();
        let mut entry = funding();
        entry.period = Period::new(2025, 12);
        assert!(matches!(
            validate(&entry, &chart, &periods),
            Err(PostError::Period(PeriodError::Closed { .. }))
        ));
        periods.current = Period::new(2026, 12);
        let mut bad = funding();
        bad.rows[1].credit = Cents::from_str_amount("1200.00").unwrap();
        assert!(matches!(
            validate(&bad, &chart, &periods),
            Err(PostError::OutOfBalance(_))
        ));
    }
}
