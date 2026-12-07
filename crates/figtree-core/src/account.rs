//! Chart of accounts: Peachtree's 16 user types and their close behaviour.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Peachtree 2010 account types, in menu order (string ids 2220..2237).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AccountType {
    Cash,
    AccountsReceivable,
    ReceivableRetainage,
    Inventory,
    OtherCurrentAssets,
    FixedAssets,
    AccumulatedDepreciation,
    OtherAssets,
    AccountsPayable,
    PayableRetainage,
    OtherCurrentLiabilities,
    LongTermLiabilities,
    EquityDoesntClose,
    EquityRetainedEarnings,
    EquityGetsClosed,
    Income,
    CostOfSales,
    Expenses,
}

impl AccountType {
    /// The type a name prints as, read back. Unknown names fail closed.
    pub fn from_name(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|kind| format!("{kind:?}") == text.trim())
    }

    pub const ALL: [AccountType; 18] = [
        Self::Cash,
        Self::AccountsReceivable,
        Self::ReceivableRetainage,
        Self::Inventory,
        Self::OtherCurrentAssets,
        Self::FixedAssets,
        Self::AccumulatedDepreciation,
        Self::OtherAssets,
        Self::AccountsPayable,
        Self::PayableRetainage,
        Self::OtherCurrentLiabilities,
        Self::LongTermLiabilities,
        Self::EquityDoesntClose,
        Self::EquityRetainedEarnings,
        Self::EquityGetsClosed,
        Self::Income,
        Self::CostOfSales,
        Self::Expenses,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cash => "Cash",
            Self::AccountsReceivable => "Accounts Receivable",
            Self::ReceivableRetainage => "Receivable Retainage",
            Self::Inventory => "Inventory",
            Self::OtherCurrentAssets => "Other Current Assets",
            Self::FixedAssets => "Fixed Assets",
            Self::AccumulatedDepreciation => "Accumulated Depreciation",
            Self::OtherAssets => "Other Assets",
            Self::AccountsPayable => "Accounts Payable",
            Self::PayableRetainage => "Payable Retainage",
            Self::OtherCurrentLiabilities => "Other Current Liabilities",
            Self::LongTermLiabilities => "Long Term Liabilities",
            Self::EquityDoesntClose => "Equity-doesn't close",
            Self::EquityRetainedEarnings => "Equity-Retained Earnings",
            Self::EquityGetsClosed => "Equity-gets closed",
            Self::Income => "Income",
            Self::CostOfSales => "Cost of Sales",
            Self::Expenses => "Expenses",
        }
    }

    /// Balance-sheet types survive year-end; income and cost of sales close
    /// into retained earnings.
    pub fn is_balance_sheet(self) -> bool {
        !matches!(self, Self::Income | Self::CostOfSales | Self::Expenses)
    }

    /// Normal side: liabilities, equity and income carry credit balances.
    pub fn is_credit_balance(self) -> bool {
        matches!(
            self,
            Self::AccountsPayable
                | Self::PayableRetainage
                | Self::OtherCurrentLiabilities
                | Self::LongTermLiabilities
                | Self::EquityDoesntClose
                | Self::EquityRetainedEarnings
                | Self::EquityGetsClosed
                | Self::Income
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: Uuid,
    pub number: String,
    pub description: String,
    pub kind: AccountType,
    pub inactive: bool,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ChartError {
    #[error("account ID is required")]
    EmptyId,
    #[error("account ID is longer than 15 characters")]
    IdTooLong,
    #[error("account {0} already exists")]
    Duplicate(String),
    #[error("account {0} not found")]
    NotFound(String),
    #[error("retained earnings account already exists")]
    RetainedEarningsExists,
    #[error("account is in use and cannot be deleted")]
    InUse,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Chart {
    accounts: Vec<Account>,
}

impl Chart {
    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    pub fn get(&self, number: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.number == number)
    }

    pub fn retained_earnings(&self) -> Option<&Account> {
        self.accounts
            .iter()
            .find(|a| a.kind == AccountType::EquityRetainedEarnings)
    }

    pub fn add(&mut self, account: Account) -> Result<(), ChartError> {
        if account.number.trim().is_empty() {
            return Err(ChartError::EmptyId);
        }
        if account.number.chars().count() > 15 {
            return Err(ChartError::IdTooLong);
        }
        if self.get(&account.number).is_some() {
            return Err(ChartError::Duplicate(account.number));
        }
        if account.kind == AccountType::EquityRetainedEarnings && self.retained_earnings().is_some()
        {
            return Err(ChartError::RetainedEarningsExists);
        }
        self.accounts.push(account);
        self.accounts.sort_by(|a, b| a.number.cmp(&b.number));
        Ok(())
    }

    pub fn new_account(number: &str, description: &str, kind: AccountType) -> Account {
        Account {
            id: Uuid::new_v4(),
            number: number.trim().to_string(),
            description: description.trim().to_string(),
            kind,
            inactive: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_labels_match_the_captured_list() {
        assert_eq!(AccountType::ALL.len(), 18);
        assert_eq!(AccountType::Cash.label(), "Cash");
        assert_eq!(
            AccountType::EquityDoesntClose.label(),
            "Equity-doesn't close"
        );
        assert_eq!(
            AccountType::EquityRetainedEarnings.label(),
            "Equity-Retained Earnings"
        );
    }

    #[test]
    fn only_one_retained_earnings_account_is_allowed() {
        let mut chart = Chart::default();
        chart
            .add(Chart::new_account(
                "3100",
                "Retained Earnings",
                AccountType::EquityRetainedEarnings,
            ))
            .unwrap();
        let second = Chart::new_account("3200", "Another", AccountType::EquityRetainedEarnings);
        assert_eq!(chart.add(second), Err(ChartError::RetainedEarningsExists));
    }

    #[test]
    fn duplicate_and_long_ids_are_rejected() {
        let mut chart = Chart::default();
        chart
            .add(Chart::new_account("1000", "Cash", AccountType::Cash))
            .unwrap();
        assert_eq!(
            chart.add(Chart::new_account("1000", "Dup", AccountType::Cash)),
            Err(ChartError::Duplicate("1000".into()))
        );
        let long = "1234567890123456";
        assert_eq!(
            chart.add(Chart::new_account(long, "Long", AccountType::Cash)),
            Err(ChartError::IdTooLong)
        );
    }
}
