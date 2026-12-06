//! Bank reconciliation: clear transactions against a statement and prove the
//! difference is zero before the reconciliation can be saved.
use crate::money::Cents;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ReconcileError {
    #[error("statement ending date {0} is before the reconciliation start {1}")]
    BadDate(String, String),
    #[error("{0} transactions are not cleared; the difference is {1}")]
    Outstanding(usize, Cents),
    #[error("difference {0} cannot be posted from the reconciliation")]
    Difference(Cents),
}

/// One line from the register that can be cleared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterLine {
    pub id: Uuid,
    pub date: String,
    /// Signed amount: positive is a deposit, negative a payment.
    pub amount: Cents,
    pub cleared: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reconciliation {
    pub account: String,
    pub statement_date: String,
    /// Balance the bank printed on the statement.
    pub statement_balance: Cents,
    pub lines: Vec<RegisterLine>,
    /// Service charge or interest the reconciliation itself posts.
    pub adjustments: Vec<(String, Cents)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconcileResult {
    pub cleared_total: Cents,
    pub outstanding: Vec<Uuid>,
    pub difference: Cents,
    pub balanced: bool,
}

impl Reconciliation {
    pub fn new(account: &str, statement_date: &str, statement_balance: Cents) -> Self {
        Self {
            account: account.to_string(),
            statement_date: statement_date.to_string(),
            statement_balance,
            lines: Vec::new(),
            adjustments: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: RegisterLine) {
        self.lines.push(line);
    }

    pub fn clear(&mut self, id: Uuid) {
        if let Some(line) = self.lines.iter_mut().find(|l| l.id == id) {
            line.cleared = true;
        }
    }

    pub fn uncleared(&mut self, id: Uuid) {
        if let Some(line) = self.lines.iter_mut().find(|l| l.id == id) {
            line.cleared = false;
        }
    }

    /// Clears every line dated on or before the statement date, which is what
    /// the reference's "select all" does.
    /// Clears everything dated on or before the statement, comparing real dates
    /// rather than text, so 12/5/2026 counts as before 12/10/2026.
    pub fn clear_through_statement_date(&mut self) {
        let key = |text: &str| match crate::arap::Date::parse(text) {
            Ok(date) => (date.year, date.month, date.day),
            Err(_) => (0, 0, 0),
        };
        let statement = key(&self.statement_date);
        for line in self.lines.iter_mut() {
            line.cleared = key(&line.date) <= statement;
        }
    }

    /// Statement balance minus cleared activity minus adjustments: zero when
    /// the reconciliation is in balance.
    pub fn evaluate(&self) -> ReconcileResult {
        let cleared_total = self
            .lines
            .iter()
            .filter(|l| l.cleared)
            .fold(Cents::ZERO, |acc, l| acc + l.amount);
        let adjustment_total = self
            .adjustments
            .iter()
            .fold(Cents::ZERO, |acc, (_, amount)| acc + *amount);
        let difference = self.statement_balance - cleared_total - adjustment_total;
        let outstanding: Vec<Uuid> = self
            .lines
            .iter()
            .filter(|l| !l.cleared)
            .map(|l| l.id)
            .collect();
        ReconcileResult {
            cleared_total,
            outstanding,
            difference,
            balanced: difference == Cents::ZERO,
        }
    }

    /// Refuses to save an unbalanced reconciliation, exactly like the
    /// reference's "The reconciliation is not in balance" gate.
    pub fn finish(&self) -> Result<ReconcileResult, ReconcileError> {
        let result = self.evaluate();
        if result.balanced {
            Ok(result)
        } else {
            Err(ReconcileError::Outstanding(
                result.outstanding.len(),
                result.difference,
            ))
        }
    }

    /// A service charge reduces the bank balance, so it is a negative
    /// adjustment; interest is positive.
    pub fn add_service_charge(&mut self, memo: &str, amount: Cents) {
        self.adjustments
            .push((memo.to_string(), Cents::ZERO - amount));
    }

    pub fn add_interest(&mut self, memo: &str, amount: Cents) {
        self.adjustments.push((memo.to_string(), amount));
    }
}
