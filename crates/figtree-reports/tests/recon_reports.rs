//! Reconciliation reports, from captures p-521 to p-524.
use figtree_core::money::Cents;
use figtree_reports::recon::{
    bank_deposit_report, deposits_in_transit, other_outstanding, outstanding_checks, DepositLine,
    RecRow,
};

fn row(reference: &str, amount: i64) -> RecRow {
    RecRow {
        reference: reference.into(),
        date: "12/7/2026".into(),
        description: "Synthetic line".into(),
        amount: Cents::from_cents(amount),
    }
}

#[test]
fn outstanding_checks_prints_the_account_and_the_total() {
    let report = outstanding_checks(
        "SYNTHETIC PARITY FIXTURE",
        "Dec 31, 2026",
        "1020 - Checking Account",
        &[row("Check 1001", -50_000)],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Outstanding Checks",
        "1020 - Checking Account",
        "Trans No",
        "Trans Desc",
        "Trans Amt",
        "Total",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn deposits_in_transit_prints_both_amount_columns() {
    let report = deposits_in_transit(
        "SYNTHETIC PARITY FIXTURE",
        "Dec 31, 2026",
        "1020 - Checking Account",
        &[row("Receipt R-1", 250_000)],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Deposits in Transit",
        "Reference",
        "Deposit Amt",
        "2,500.00",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

#[test]
fn other_outstanding_items_prints_a_running_balance() {
    let report = other_outstanding(
        "SYNTHETIC PARITY FIXTURE",
        "Dec 31, 2026",
        "1020 - Checking Account",
        &[row("GJ-1", -10_000)],
    );
    let text = report.render_text().lines.join("\n");
    for title in ["Other Outstanding Items", "Balance", "100.00"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

#[test]
fn the_bank_deposit_report_lists_each_deposit_and_its_total() {
    let report = bank_deposit_report(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        "1020 - Checking Account",
        &[DepositLine {
            ticket: "1".into(),
            ticket_date: "12/9/2026".into(),
            receipt_date: "12/7/2026".into(),
            reference: "R-1".into(),
            description: "Receipt R-1".into(),
            amount: Cents::from_cents(125_000),
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Bank Deposit Report",
        "Deposit Ticket ID",
        "Receipt Date",
        "Total Deposit",
        "1,250.00",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}
