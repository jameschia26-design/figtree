//! Order registers, from captures p-444, p-447 and p-458.
use figtree_core::money::Cents;
use figtree_reports::lists::order_register;
use figtree_reports::{Align, Cell};

fn amount(text: &str) -> Cents {
    Cents::from_str_amount(text).expect("amount")
}

fn row(number: &str, party: &str, total: &str) -> Vec<Cell> {
    vec![
        Cell::text(number.to_string()),
        Cell::text("12/6/26".to_string()),
        Cell::text("1/5/27".to_string()),
        Cell::text(party.to_string()),
        Cell::amount(amount(total)),
    ]
}

#[test]
fn the_quote_register_prints_its_captured_columns() {
    let headers = [
        ("Quote No.", 12, Align::Left),
        ("Date", 11, Align::Left),
        ("Good Thru", 11, Align::Left),
        ("Name", 24, Align::Left),
        ("Amount", 13, Align::Right),
    ];
    let report = order_register(
        "SYNTHETIC PARITY FIXTURE",
        "Quote Register",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        "Filter Criteria includes: 1) Unconverted Transactions only. Report order is by Quote Date.",
        &headers,
        &[row("Q-1", "Synthetic Customer", "1,000.00")],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Quote Register",
        "Quote No.",
        "Good Thru",
        "Unconverted Transactions only",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("Q-1"), "{text}");
    assert!(text.contains("1,000.00"), "{text}");
}

#[test]
fn an_empty_register_prints_the_reference_message() {
    let headers = [("PO No", 12, Align::Left)];
    let report = order_register(
        "SYNTHETIC PARITY FIXTURE",
        "Purchase Order Register",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        "Filter Criteria includes: Report order is by Date.",
        &headers,
        &[],
    );
    let text = report.render_text().lines.join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
}
