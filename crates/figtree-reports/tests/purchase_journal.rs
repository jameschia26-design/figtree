//! The purchase journal reproduces the reference's own capture
//! (p-224-purchase-journal.png) from the fixture bill B-1.
use figtree_core::money::Cents;
use figtree_reports::{
    check_register, filter_criteria, journal_report, CheckRegisterRow, JournalLineRow,
};

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

#[test]
fn the_purchase_journal_shows_both_sides_of_bill_b1_and_totals_them() {
    let rows = vec![
        JournalLineRow {
            date: "12/12/26".into(),
            account_id: "5000".into(),
            account_description: "Cost of Sales".into(),
            number: "B-1".into(),
            line_description: "Synthetic supplies".into(),
            debit: cents(50_000),
            credit: Cents::ZERO,
        },
        JournalLineRow {
            date: "".into(),
            account_id: "2000".into(),
            account_description: "Accounts Payable".into(),
            number: "".into(),
            line_description: "Synthetic Vendor One".into(),
            debit: Cents::ZERO,
            credit: cents(50_000),
        },
    ];
    let out = journal_report(
        "SYNTHETIC PARITY FIXTURE",
        "Purchase Journal",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        "Invoice/CM #",
        false,
        &rows,
    );
    let heads: Vec<&str> = out.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        heads,
        [
            "Date",
            "Account ID",
            "Invoice/CM #",
            "Line Description",
            "Debit Amount",
            "Credit Amount"
        ]
    );
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("For the Period From Dec 1, 2026 to Dec 31, 2026"));
    assert!(text.contains("Cost of Sales"), "{text}");
    assert!(text.contains("Accounts Payable"), "{text}");
    assert!(text.contains("B-1"), "{text}");
    assert!(text.contains("Synthetic supplies"), "{text}");
    assert_eq!(text.matches("500.00").count(), 4, "{text}");
}

#[test]
fn the_check_register_has_its_own_columns_and_the_reference_empty_sentence() {
    let filter = filter_criteria(&[], "Date", false);
    let period = "For the Period From Dec 1, 2026 to Dec 31, 2026";
    let empty = check_register("SYNTHETIC PARITY FIXTURE", period, &filter, &[]);
    let heads: Vec<&str> = empty.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        heads,
        ["Check #", "Date", "Payee", "Cash Account", "Amount"]
    );
    let text = empty.render_text().lines.join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
    assert!(
        text.contains("Filter Criteria includes: Report order is by Date."),
        "{text}"
    );

    let check = CheckRegisterRow {
        number: "1001".into(),
        date: "12/5/26".into(),
        payee: "Synthetic Payee".into(),
        cash_account: "1020".into(),
        amount: cents(4_500),
    };
    let out = check_register(
        "SYNTHETIC PARITY FIXTURE",
        period,
        &filter,
        &[check.clone(), check],
    );
    assert_eq!(out.lines.len(), 2, "one line per check, equal or not");
    assert!(out.note.is_none());
}

#[test]
fn an_empty_journal_says_so_in_the_reference_wording() {
    let out = journal_report(
        "SYNTHETIC PARITY FIXTURE",
        "Cash Disbursements Journal",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        "Check #",
        true,
        &[],
    );
    let heads: Vec<&str> = out.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(heads[1], "Check #");
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
}
