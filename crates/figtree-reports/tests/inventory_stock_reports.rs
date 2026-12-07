//! Stock status and reorder worksheets, from captures p-487 and p-486.
use figtree_reports::lists::{
    inventory_reorder, inventory_stock_status, ReorderRow, StockStatusRow,
};

#[test]
fn the_stock_status_report_prints_the_item_settings() {
    let report = inventory_stock_status(
        "SYNTHETIC PARITY FIXTURE",
        "Dec 31, 2026",
        &[StockStatusRow {
            id: "SYN-1".into(),
            description: "Synthetic item".into(),
            class: "Stock".into(),
            stocking_unit: "Each".into(),
            on_hand: 2_000,
            minimum: 5_000,
            reorder: 8_000,
            location: "A1".into(),
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Inventory Stock Status Report",
        "Item Class",
        "Stocking UM",
        "Qty on Hand",
        "Min Stock",
        "Reorder Qty",
        "Location",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("SYN-1"), "{text}");
    assert!(text.contains("5.00"), "{text}");
}

#[test]
fn the_reorder_worksheet_prints_below_minimum_items_and_amount_to_order() {
    let report = inventory_reorder(
        "SYNTHETIC PARITY FIXTURE",
        "Dec 7, 2026",
        &[ReorderRow {
            id: "SYN-1".into(),
            description: "Synthetic item".into(),
            purchase_description: "Buy the synthetic item".into(),
            vendor_id: "SYN-V1".into(),
            vendor_name: "Synthetic Vendor".into(),
            on_hand: 2_000,
            on_order: 0,
            sales_backorders: 0,
            minimum: 5_000,
            reorder: 8_000,
            to_order: 8_000,
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Inventory Reorder Worksheet",
        "Pref Vendor ID",
        "Qty on Hand",
        "Qty on Order",
        "Sales BOs",
        "Min Stock",
        "Reorder Qty",
        "Qty to Order",
        "Below Minimum",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("8.00"), "{text}");
}

#[test]
fn the_buyer_report_prints_the_buyer_and_the_preferred_vendor() {
    use figtree_reports::lists::{buyer_report, BuyerRow};
    let report = buyer_report(
        "SYNTHETIC PARITY FIXTURE",
        &[BuyerRow {
            id: "SYN-1".into(),
            description: "Synthetic item".into(),
            buyer: "SYN-B1".into(),
            vendor_id: "SYN-V1".into(),
            vendor_name: "Synthetic Vendor".into(),
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Buyer Report",
        "Item Description",
        "Buyer ID",
        "Preferred Vendor ID",
        "Preferred Vendor Name",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("SYN-V1"), "{text}");
}

#[test]
fn the_item_price_list_prints_ten_price_levels() {
    use figtree_core::money::Cents;
    use figtree_reports::lists::{item_price_list, PriceRow};
    let mut prices = [Cents::ZERO; 10];
    prices[0] = Cents::from_str_amount("12.50").expect("price");
    let report = item_price_list(
        "SYNTHETIC PARITY FIXTURE",
        &[PriceRow {
            id: "SYN-1".into(),
            description: "Synthetic item".into(),
            tax_type: "1".into(),
            commission: "No".into(),
            stocking: "Each".into(),
            prices,
            on_hand: 3_000,
        }],
    );
    let text = report.render_text().lines.join("\n");
    assert!(text.contains("Item Price List"), "{text}");
    assert!(text.contains("Price Level 10"), "{text}");
    assert!(text.contains("12.50"), "{text}");
    assert!(text.contains("3.00"), "{text}");
}
