//! Cost of goods sold and the find transactions report print real records.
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

#[test]
fn a_sold_item_prints_its_cost_on_the_cost_of_goods_journal() {
    let mut shell = Shell::synthetic();
    shell.set_item_last_cost_for_test("WIDGET", "30.00");
    shell.db_set_item_cost_of_sales_for_test("WIDGET", "5000");
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.fill_invoice_for_test("Synthetic Customer One", "12/7/26", "4", "50.00");
    shell.set_invoice_line_item_for_test("WIDGET", "4", "50.00");
    shell.save_open_invoice_for_test();
    assert!(shell.open_menu_item(&item("<Standard> Cost of Goods Sold Journal")));
    let text = shell.report_text_for_test("Cost of Goods Sold Journal");
    assert!(text.contains("120.00"), "{text}");
}

#[test]
fn the_find_transactions_report_prints_the_fixture_journals() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Find Transactions Report")));
    let text = shell.report_text_for_test("Find Transactions Report");
    assert!(text.contains("Date"), "{text}");
    assert!(text.contains("Total"), "{text}");
}
