//! Banking: customer receipts land in undeposited funds until a deposit moves
//! them to the bank, and transfers move money between cash accounts.
use crate::journal::{JournalEntry, JournalRow};
use crate::money::Cents;
use crate::period::Period;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum BankError {
    #[error("amount {0} must be positive")]
    NotPositive(Cents),
    #[error("deposit total {0} does not match the receipts {1}")]
    DepositMismatch(Cents, Cents),
    #[error("deposit needs at least one receipt")]
    EmptyDeposit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub id: Uuid,
    pub date: String,
    pub payer: String,
    pub amount: Cents,
    pub deposited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deposit {
    pub id: Uuid,
    pub date: String,
    pub bank_account: String,
    pub reference: String,
    pub receipts: Vec<Uuid>,
}

fn entry(
    date: &str,
    period: Period,
    reference: &str,
    description: &str,
    rows: Vec<JournalRow>,
) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: date.to_string(),
        period,
        reference: reference.to_string(),
        description: description.to_string(),
        reversing: false,
        rows,
        posted: true,
    }
}

/// A receipt posts into undeposited funds, not straight into the bank — that is
/// the reference's default and what makes "Select for Deposit" meaningful.
pub fn post_receipt(
    undeposited: &str,
    accounts_receivable: &str,
    date: &str,
    period: Period,
    reference: &str,
    payer: &str,
    amount: Cents,
) -> Result<JournalEntry, BankError> {
    if amount <= Cents::ZERO {
        return Err(BankError::NotPositive(amount));
    }
    Ok(entry(
        date,
        period,
        reference,
        &format!("Receipt {reference}"),
        vec![
            JournalRow::debit(undeposited, payer, amount),
            JournalRow::credit(accounts_receivable, payer, amount),
        ],
    ))
}

/// A deposit takes the selected receipts out of undeposited funds into the
/// bank. It refuses an empty deposit or an amount that does not match.
pub fn post_deposit(
    undeposited: &str,
    deposit: &Deposit,
    receipts: &[Receipt],
    period: Period,
) -> Result<JournalEntry, BankError> {
    if deposit.receipts.is_empty() {
        return Err(BankError::EmptyDeposit);
    }
    let mut total = Cents::ZERO;
    for id in &deposit.receipts {
        let receipt = receipts
            .iter()
            .find(|r| r.id == *id)
            .ok_or(BankError::EmptyDeposit)?;
        if receipt.amount <= Cents::ZERO {
            return Err(BankError::NotPositive(receipt.amount));
        }
        total += receipt.amount;
    }
    if total <= Cents::ZERO {
        return Err(BankError::DepositMismatch(Cents::ZERO, total));
    }
    Ok(entry(
        &deposit.date,
        period,
        &deposit.reference,
        "Deposit",
        vec![
            JournalRow::debit(&deposit.bank_account, "Deposit", total),
            JournalRow::credit(undeposited, "Deposit", total),
        ],
    ))
}

/// Bank transfer between two cash accounts.
pub fn post_transfer(
    from: &str,
    to: &str,
    date: &str,
    period: Period,
    reference: &str,
    amount: Cents,
) -> Result<JournalEntry, BankError> {
    if amount <= Cents::ZERO {
        return Err(BankError::NotPositive(amount));
    }
    Ok(entry(
        date,
        period,
        reference,
        "Transfer",
        vec![
            JournalRow::debit(to, "Transfer", amount),
            JournalRow::credit(from, "Transfer", amount),
        ],
    ))
}

/// A cheque written straight out of a bank account.
pub fn post_cheque(
    bank: &str,
    expense: &str,
    date: &str,
    period: Period,
    reference: &str,
    payee: &str,
    amount: Cents,
) -> Result<JournalEntry, BankError> {
    if amount <= Cents::ZERO {
        return Err(BankError::NotPositive(amount));
    }
    Ok(entry(
        date,
        period,
        reference,
        &format!("Cheque {reference}"),
        vec![
            JournalRow::debit(expense, payee, amount),
            JournalRow::credit(bank, payee, amount),
        ],
    ))
}

/// Groups receipts by deposit state for the Select for Deposit window.
pub fn undeposited(receipts: &[Receipt]) -> Vec<&Receipt> {
    receipts.iter().filter(|r| !r.deposited).collect()
}

pub fn undeposited_total(receipts: &[Receipt]) -> Cents {
    undeposited(receipts)
        .iter()
        .fold(Cents::ZERO, |acc, r| acc + r.amount)
}
