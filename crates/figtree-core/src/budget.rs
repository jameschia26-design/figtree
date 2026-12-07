//! Budgets: one amount per account per fiscal period, with the actual-versus-
//! budget comparison the reference shows on Maintain > Budgets.
use crate::journal::{net, JournalEntry};
use crate::money::Cents;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Budget {
    /// account number -> [12 monthly amounts, period 1 first]
    amounts: BTreeMap<String, [Cents; 12]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetLine {
    pub account: String,
    pub budget: Cents,
    pub actual: Cents,
    /// Positive means over budget for expenses, under for income; the caller
    /// knows which accounts are which. Always `actual - budget`.
    pub variance: Cents,
    /// Share of the budget used, in basis points; 0 when the budget is zero.
    pub used_basis_points: i32,
}

impl Budget {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets one period's amount. Periods are 1..=12, as in the rest of the app.
    pub fn set(&mut self, account: &str, period: u8, amount: Cents) -> Result<(), BudgetError> {
        if !(1..=12).contains(&period) {
            return Err(BudgetError::BadPeriod(period));
        }
        let slot = self
            .amounts
            .entry(account.to_string())
            .or_insert([Cents::ZERO; 12]);
        slot[usize::from(period - 1)] = amount;
        Ok(())
    }

    pub fn get(&self, account: &str, period: u8) -> Cents {
        self.amounts
            .get(account)
            .and_then(|a| {
                (1..=12)
                    .contains(&period)
                    .then(|| a[usize::from(period - 1)])
            })
            .unwrap_or(Cents::ZERO)
    }

    /// Fills every period of the year with the same amount, the usual way a
    /// budget is entered.
    pub fn set_year(&mut self, account: &str, amount: Cents) {
        let slot = self
            .amounts
            .entry(account.to_string())
            .or_insert([Cents::ZERO; 12]);
        *slot = [amount; 12];
    }

    /// Every account with its twelve monthly amounts, for the statements.
    pub fn amounts(&self) -> impl Iterator<Item = (&String, &[Cents; 12])> {
        self.amounts.iter()
    }

    pub fn accounts(&self) -> impl Iterator<Item = &str> {
        self.amounts.keys().map(|s| s.as_str())
    }

    /// Budget for one period across every account that has one.
    pub fn period_total(&self, period: u8) -> Cents {
        self.accounts()
            .fold(Cents::ZERO, |acc, a| acc + self.get(a, period))
    }

    /// Actual-versus-budget for one period, using the signed journal net for
    /// each account (debits minus credits).
    pub fn compare(&self, entries: &[JournalEntry], period: u8) -> Vec<BudgetLine> {
        self.accounts()
            .map(|account| {
                let actual = entries
                    .iter()
                    .filter(|e| e.posted && e.period.month == period)
                    .flat_map(|e| e.rows.iter())
                    .filter(|r| r.account == account)
                    .fold(Cents::ZERO, |acc, r| acc + net(r));
                let budget = self.get(account, period);
                BudgetLine {
                    account: account.to_string(),
                    budget,
                    actual,
                    variance: actual - budget,
                    used_basis_points: if budget == Cents::ZERO {
                        0
                    } else {
                        ((i128::from(actual.cents()) * 10_000) / i128::from(budget.cents()))
                            .clamp(i128::from(i32::MIN), i128::from(i32::MAX))
                            as i32
                    },
                }
            })
            .collect()
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum BudgetError {
    #[error("period {0} is outside 1..=12")]
    BadPeriod(u8),
}
