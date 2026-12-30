//! A credit memo takes away from what was sold, on the item reports.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    }
}

fn sold_four_then_returned_one() -> Shell {
    let mut shell = Shell::synthetic();
    shell.set_item_last_cost_for_test("WIDGET", "30.00");
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.fill_invoice_for_test("Synthetic Customer One", "12/7/26", "4", "50.00");
    shell.set_invoice_line_item_for_test("WIDGET", "4", "50.00");
    assert!(shell.save_open_invoice_for_test().contains("Posted"));
    assert!(shell.open_menu_item(&item("Credit Memos")));
    assert_eq!(
        shell.save_credit_memo_for_test("Synthetic Customer One", "CM-1", "1", "50.00"),
        ""
    );
    shell
}

#[test]
fn a_return_reduces_sales_units_and_cost_on_the_profitability_report() {
    let mut shell = sold_four_then_returned_one();
    shell.open_report_selector(Some("Inventory"));
    shell.select_report_for_test("Inventory", "Inventory Profitability Report");
    shell.display_selected_report_for_test();
    let text = shell.report_text_for_test("Inventory Profitability Report");
    // Three sold at 50.00 and costing 30.00 each.
    assert!(text.contains("150.00"), "{text}");
    assert!(text.contains("90.00"), "{text}");
    assert!(text.contains("60.00"), "{text}");
}

#[test]
fn a_return_reduces_cost_of_sales_on_its_journal() {
    let mut shell = sold_four_then_returned_one();
    shell.db_set_item_cost_of_sales_for_test("WIDGET", "5000");
    assert!(shell.open_menu_item(&item("<Standard> Cost of Goods Sold Journal")));
    let text = shell.report_text_for_test("Cost of Goods Sold Journal");
    // Four at 30.00 out, one at 30.00 back.
    assert!(text.contains("120.00"), "{text}");
    assert!(text.contains("30.00"), "{text}");
}
