//! Items Sold and Items Purchased layouts, from captures p-442 and p-455.
use figtree_core::money::Cents;
use figtree_reports::lists::{items_purchased, items_sold, ItemLineRow};

fn amount(text: &str) -> Cents {
    Cents::from_str_amount(text).expect("amount")
}

fn row(party: &str, item: &str) -> ItemLineRow {
    ItemLineRow {
        party_id: party.into(),
        party_name: "Synthetic Party".into(),
        item: item.into(),
        description: "Synthetic item".into(),
        quantity: 4_000,
        amount: amount("500.00"),
        cost: Cents::ZERO,
    }
}

#[test]
fn the_items_sold_report_prints_the_captured_columns_and_totals() {
    let report = items_sold(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[row("SYN-C1", "SYN-1")],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Items Sold to Customers",
        "Item ID",
        "Qty",
        "Amount",
        "Cost of Sales",
        "Gross Profit",
        "Gross Margin",
        "Report Totals",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn the_items_purchased_report_prints_the_captured_columns() {
    let report = items_purchased(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[row("SYN-V1", "SYN-1")],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Items Purchased from Vendors",
        "Qty",
        "Amount",
        "Report Totals",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}
