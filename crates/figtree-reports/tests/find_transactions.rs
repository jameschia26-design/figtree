//! The Find Transactions Report, from capture p-525.
use figtree_core::money::Cents;
use figtree_reports::lists::{find_transactions, FoundRow};

#[test]
fn the_report_prints_the_captured_columns_and_a_total() {
    let report = find_transactions(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 7, 2026 to Dec 7, 2026",
        &[FoundRow {
            date: "2026-12-07".into(),
            kind: "General Journal".into(),
            reference: "GJ-1".into(),
            id: String::new(),
            name: String::new(),
            amount: Cents::from_cents(50_000),
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Find Transactions Report",
        "Type",
        "Reference",
        "Amount",
        "Total",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn an_empty_search_prints_the_reference_message() {
    let text = find_transactions("C", "For the Period", &[])
        .render_text()
        .lines
        .join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
}
