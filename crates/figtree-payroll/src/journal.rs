//! Payroll journal: one entry per pay run, posting wages, employer
//! contributions, statutory payables and the net pay clearing account.
//!
//! Figures come from the statutory engines (`cpf`, `sdl`, `shg`, `deductions`),
//! so this module only decides which side each amount lands on.
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Accounts a pay run touches. Peachtree keeps these on the payroll setup
/// page; the caller supplies them so nothing is guessed here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayrollAccounts {
    pub wages_expense: String,
    pub employer_cpf_expense: String,
    pub sdl_expense: String,
    pub cpf_payable: String,
    pub sdl_payable: String,
    pub shg_payable: String,
    pub other_deductions_payable: String,
    pub net_pay: String,
}

/// One pay run's totals, already rounded by the statutory engines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayRun {
    pub gross: Cents,
    pub employee_cpf: Cents,
    pub employer_cpf: Cents,
    pub sdl: Cents,
    pub employee_shg: Cents,
    pub employer_shg: Cents,
    pub other_deductions: Cents,
}

impl PayRun {
    pub fn net_pay(&self) -> Cents {
        self.gross - self.employee_cpf - self.employee_shg - self.other_deductions
    }

    pub fn total_cost(&self) -> Cents {
        self.gross + self.employer_cpf + self.employer_shg + self.sdl
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PayrollPostError {
    #[error("net pay {0} is negative: deductions exceed gross wages")]
    NegativeNet(Cents),
    #[error("entry does not balance by {0}")]
    Unbalanced(Cents),
}

/// Builds the pay-run journal. Debits carry the wage cost and employer
/// contributions; credits carry every statutory payable, the other deductions
/// and the net pay owed to employees.
pub fn payroll_journal(
    accounts: &PayrollAccounts,
    date: &str,
    period: Period,
    reference: &str,
    run: &PayRun,
) -> Result<JournalEntry, PayrollPostError> {
    let net = run.net_pay();
    if net < Cents::ZERO {
        return Err(PayrollPostError::NegativeNet(net));
    }
    let mut rows = vec![
        JournalRow::debit(&accounts.wages_expense, "Wages", run.gross),
        JournalRow::debit(
            &accounts.employer_cpf_expense,
            "Employer CPF",
            run.employer_cpf,
        ),
        JournalRow::debit(&accounts.sdl_expense, "SDL", run.sdl),
    ];
    if run.employer_shg != Cents::ZERO {
        rows.push(JournalRow::debit(
            &accounts.wages_expense,
            "Employer SHG",
            run.employer_shg,
        ));
    }
    let cpf = run.employee_cpf + run.employer_cpf;
    if cpf != Cents::ZERO {
        rows.push(JournalRow::credit(&accounts.cpf_payable, "CPF", cpf));
    }
    if run.sdl != Cents::ZERO {
        rows.push(JournalRow::credit(&accounts.sdl_payable, "SDL", run.sdl));
    }
    let shg = run.employee_shg + run.employer_shg;
    if shg != Cents::ZERO {
        rows.push(JournalRow::credit(&accounts.shg_payable, "SHG", shg));
    }
    if run.other_deductions != Cents::ZERO {
        rows.push(JournalRow::credit(
            &accounts.other_deductions_payable,
            "Deductions",
            run.other_deductions,
        ));
    }
    if net != Cents::ZERO {
        rows.push(JournalRow::credit(&accounts.net_pay, "Net pay", net));
    }

    let entry = JournalEntry {
        id: Uuid::new_v4(),
        date: date.to_string(),
        period,
        reference: reference.to_string(),
        description: format!("Payroll {reference}"),
        reversing: false,
        rows,
        posted: true,
    };
    let (debit, credit) = entry.totals();
    if debit != credit {
        return Err(PayrollPostError::Unbalanced(debit - credit));
    }
    Ok(entry)
}

/// Paying the employees: net pay clearing goes to the bank.
pub fn net_pay_journal(
    accounts: &PayrollAccounts,
    bank: &str,
    date: &str,
    period: Period,
    reference: &str,
    net: Cents,
) -> Result<JournalEntry, PayrollPostError> {
    let entry = JournalEntry {
        id: Uuid::new_v4(),
        date: date.to_string(),
        period,
        reference: reference.to_string(),
        description: format!("Net pay {reference}"),
        reversing: false,
        rows: vec![
            JournalRow::debit(&accounts.net_pay, "Net pay", net),
            JournalRow::credit(bank, "Net pay", net),
        ],
        posted: true,
    };
    let (debit, credit) = entry.totals();
    if debit != credit {
        return Err(PayrollPostError::Unbalanced(debit - credit));
    }
    Ok(entry)
}

/// Paying the statutory boards: CPF goes out first, then SDL on the same
/// voucher or its own.
pub fn statutory_payment_journal(
    accounts: &PayrollAccounts,
    bank: &str,
    date: &str,
    period: Period,
    reference: &str,
    cpf: Cents,
    sdl: Cents,
) -> Result<JournalEntry, PayrollPostError> {
    let total = cpf + sdl;
    if total == Cents::ZERO {
        return Err(PayrollPostError::Unbalanced(Cents::ZERO));
    }
    let mut rows = Vec::new();
    if cpf != Cents::ZERO {
        rows.push(JournalRow::debit(&accounts.cpf_payable, "CPF", cpf));
    }
    if sdl != Cents::ZERO {
        rows.push(JournalRow::debit(&accounts.sdl_payable, "SDL", sdl));
    }
    rows.push(JournalRow::credit(bank, "Statutory", total));
    let entry = JournalEntry {
        id: Uuid::new_v4(),
        date: date.to_string(),
        period,
        reference: reference.to_string(),
        description: format!("Statutory payment {reference}"),
        reversing: false,
        rows,
        posted: true,
    };
    let (debit, credit) = entry.totals();
    if debit != credit {
        return Err(PayrollPostError::Unbalanced(debit - credit));
    }
    Ok(entry)
}
