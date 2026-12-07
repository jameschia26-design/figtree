//! Account reconciliation reports, laid out from captures p-521 to p-524.
use crate::{Align, Cell, Column, Report};
use figtree_core::money::Cents;

fn text(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Left,
        money: false,
    }
}

fn money(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Right,
        money: true,
    }
}

/// One uncleared register line.
pub struct RecRow {
    pub reference: String,
    pub date: String,
    pub description: String,
    pub amount: Cents,
}

/// "As of Dec 31, 2026", or whatever the caller already labelled that way.
fn as_of_label(as_of: &str) -> String {
    if as_of.starts_with("As of") {
        as_of.to_string()
    } else {
        format!("As of {as_of}")
    }
}

fn titled(company: &str, title: &str, when: &str, account: &str, columns: Vec<Column>) -> Report {
    Report::new(
        vec![
            company.to_string(),
            title.to_string(),
            when.to_string(),
            account.to_string(),
        ],
        columns,
    )
}

/// `Outstanding Checks` (capture p-524).
pub fn outstanding_checks(company: &str, as_of: &str, account: &str, rows: &[RecRow]) -> Report {
    let mut report = titled(
        company,
        "Outstanding Checks",
        &as_of_label(as_of),
        account,
        vec![
            text("Trans No", 13),
            text("Date", 12),
            text("Trans Desc", 26),
            money("Trans Amt", 14),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: 1) Uncleared Transactions; 2) Checks. Report order is by Number."
            .into(),
    );
    let mut total = Cents::ZERO;
    for row in rows {
        total += row.amount;
        report.row(vec![
            Cell::text(row.reference.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.description.clone()),
            Cell::amount(row.amount),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Total"),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(total),
    ]);
    report
}

/// `Deposits in Transit` (capture p-522).
pub fn deposits_in_transit(company: &str, as_of: &str, account: &str, rows: &[RecRow]) -> Report {
    let mut report = titled(
        company,
        "Deposits in Transit",
        &as_of_label(as_of),
        account,
        vec![
            text("Trans No", 13),
            text("Date", 12),
            text("Reference", 14),
            text("Trans Desc", 24),
            money("Trans Amt", 13),
            money("Deposit Amt", 13),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: 1) Uncleared Transactions; 2) Deposits. Report order is by Number."
            .into(),
    );
    let mut total = Cents::ZERO;
    for row in rows {
        total += row.amount;
        report.row(vec![
            Cell::text(row.reference.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.description.clone()),
            Cell::amount(row.amount),
            Cell::amount(row.amount),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Total"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(total),
        Cell::amount(total),
    ]);
    report
}

/// `Other Outstanding Items` (capture p-523).
pub fn other_outstanding(company: &str, as_of: &str, account: &str, rows: &[RecRow]) -> Report {
    let mut report = titled(
        company,
        "Other Outstanding Items",
        &as_of_label(as_of),
        account,
        vec![
            text("Trans No", 13),
            text("Date", 12),
            text("Trans Desc", 24),
            money("Trans Amt", 13),
            money("Balance", 13),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: 1) Uncleared Transactions; 2) Others. Report order is by Number."
            .into(),
    );
    let mut total = Cents::ZERO;
    let mut running = Cents::ZERO;
    for row in rows {
        total += row.amount;
        running += row.amount;
        report.row(vec![
            Cell::text(row.reference.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.description.clone()),
            Cell::amount(row.amount),
            Cell::amount(running),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Total"),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(total),
        Cell::text(""),
    ]);
    report
}

/// One line of the Bank Deposit Report (capture p-521).
pub struct DepositLine {
    pub ticket: String,
    pub ticket_date: String,
    pub receipt_date: String,
    pub reference: String,
    pub description: String,
    pub amount: Cents,
}

/// `Bank Deposit Report`: every deposit ticket and the receipts on it.
pub fn bank_deposit_report(
    company: &str,
    period: &str,
    account: &str,
    rows: &[DepositLine],
) -> Report {
    let mut report = titled(
        company,
        "Bank Deposit Report",
        period,
        account,
        vec![
            text("Deposit Ticket ID", 14),
            text("Deposit Ticket Date", 16),
            text("Receipt Date", 12),
            text("Reference", 14),
            text("Description", 24),
            money("Amount", 13),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Deposit Ticket ID. Report is printed in Detail Format."
            .into(),
    );
    let mut total = Cents::ZERO;
    for row in rows {
        total += row.amount;
        report.row(vec![
            Cell::text(row.ticket.clone()),
            Cell::text(row.ticket_date.clone()),
            Cell::text(row.receipt_date.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.description.clone()),
            Cell::amount(row.amount),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Total Deposit"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(total),
    ]);
    report
}
