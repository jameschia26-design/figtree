//! Inventory report layouts, from captures p-489 and p-490.
use figtree_core::money::Cents;
use figtree_reports::lists::{
    inventory_valuation, item_costing, qty_text, CostingRow, ValuationRow,
};

fn amount(text: &str) -> Cents {
    Cents::from_str_amount(text).expect("amount")
}

#[test]
fn quantities_print_whole_units_and_fractions() {
    assert_eq!(qty_text(0), "0.00");
    assert_eq!(qty_text(1_000), "1.00");
    assert_eq!(qty_text(1_250), "1.250");
    assert_eq!(qty_text(-2_000), "-2.00");
}

#[test]
fn the_valuation_report_prints_the_captured_columns_and_share() {
    let rows = vec![
        ValuationRow {
            id: "SYN-ITEM".into(),
            description: "Synthetic Item".into(),
            method: "FIFO".into(),
            qty: 2_000,
            value: amount("40.00"),
            unit_cost: amount("20.00"),
        },
        ValuationRow {
            id: "SYN-ITEM2".into(),
            description: "Synthetic Item Two".into(),
            method: "Average".into(),
            qty: 1_000,
            value: amount("60.00"),
            unit_cost: amount("60.00"),
        },
    ];
    let report = inventory_valuation("SYNTHETIC PARITY FIXTURE", "Dec 31, 2026", &rows);
    let text = report.render_text().lines.join("\n");
    for title in [
        "Inventory Valuation Report",
        "Stocking UM",
        "Cost Method",
        "Qty on Hand",
        "Item Value",
        "Avg Cost",
        "% of Inv Value",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("40.00"), "{text}");
    assert!(text.contains("40.00"), "40% of 100 should print:\n{text}");
}

#[test]
fn an_empty_valuation_report_prints_the_reference_message() {
    let report = inventory_valuation("SYNTHETIC PARITY FIXTURE", "Dec 31, 2026", &[]);
    let text = report.render_text().lines.join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
}

#[test]
fn the_item_costing_report_prints_the_captured_columns() {
    let rows = vec![CostingRow {
        id: "SYN-ITEM".into(),
        description: "Synthetic Item".into(),
        date: "12/6/26".into(),
        qty_received: 2_000,
        item_cost: amount("40.00"),
        actual_cost: amount("40.00"),
        qty_sold: 1_000,
        remaining: 1_000,
    }];
    let report = item_costing(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Jan 1, 2026 to Dec 31, 2027",
        &rows,
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Item Costing Report",
        "Qty Received",
        "Item Cost",
        "Actual Cost",
        "Quantity Sold",
        "Remaining Qty",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("2.00"), "{text}");
}

/// Capture p-488: the movements behind the quantity on hand.
#[test]
fn the_unit_activity_report_prints_the_captured_columns() {
    let rows = vec![figtree_reports::lists::ActivityRow {
        id: "SYN-ITEM".into(),
        description: "Synthetic Item".into(),
        begin: 0,
        sold: 1_000,
        purchased: 2_000,
        adjust: 0,
        assembly: 0,
        on_hand: 1_000,
    }];
    let report = figtree_reports::lists::inventory_unit_activity(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &rows,
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Inventory Unit Activity Report",
        "Beg Qty",
        "Units Sold",
        "Units Purc",
        "Adjust Qty",
        "Assembly Qty",
        "Qty on Hand",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

/// Capture p-439: sales, cost of sales, gross profit and margin per customer.
#[test]
fn the_customer_sales_history_prints_the_captured_columns_and_totals() {
    let rows = vec![figtree_reports::lists::SalesRow {
        id: "SYN-C1".into(),
        name: "Synthetic Customer".into(),
        amount: amount("1,000.00"),
        cost: Cents::ZERO,
    }];
    let report = figtree_reports::lists::customer_sales_history(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &rows,
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Customer Sales History",
        "Amount",
        "Cost of Sales",
        "Gross Profit",
        "Gross Margin",
        "Report Totals",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("1,000.00"), "{text}");
}

#[test]
fn the_inventory_profitability_report_prints_cost_and_profit() {
    use figtree_core::money::Cents;
    use figtree_reports::lists::{inventory_profitability, ProfitabilityRow};
    let report = inventory_profitability(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[ProfitabilityRow {
            item: "SYN-1".into(),
            description: "Synthetic item".into(),
            units_sold: 4_000,
            sales: Cents::from_cents(50_000),
            cost: Cents::from_cents(30_000),
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Inventory Profitability Report",
        "Units Sold",
        "Sales($)",
        "Cost($)",
        "Gross Profit($)",
        "Gross Profit(%)",
        "% of Total",
        "Report Totals",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("200.00"), "{text}");
    assert!(text.contains("40.00"), "{text}");
}

#[test]
fn the_cost_of_goods_journal_prints_the_cost_side_of_a_sale() {
    use figtree_core::money::Cents;
    use figtree_reports::lists::{cost_of_goods_journal, AdjustmentLine};
    let report = cost_of_goods_journal(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[AdjustmentLine {
            date: "12/7/26".into(),
            account: "5000".into(),
            reference: "INV-1".into(),
            quantity: "4".into(),
            description: "Synthetic line".into(),
            debit: Cents::from_cents(12_000),
            credit: Cents::ZERO,
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Cost of Goods Sold Journal",
        "GL Acct ID",
        "Reference",
        "Debit Amount",
        "Credit Amount",
        "Total",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("120.00"), "{text}");
}
