//! Cost of sales rides on the invoice line, so the profitability report is real.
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
fn a_sold_item_carries_its_last_unit_cost_into_the_profitability_report() {
    let mut shell = Shell::synthetic();
    shell.set_item_last_cost_for_test("WIDGET", "30.00");
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.fill_invoice_for_test("Synthetic Customer One", "12/7/26", "4", "50.00");
    shell.set_invoice_line_item_for_test("WIDGET", "4", "50.00");
    let message = shell.save_open_invoice_for_test();
    assert!(
        message.contains("Posted"),
        "status reads {message:?}, error {:?}",
        shell.invoice_error_for_test()
    );

    shell.open_report_selector(Some("Inventory"));
    shell.select_report_for_test("Inventory", "Inventory Profitability Report");
    shell.display_selected_report_for_test();
    let text = shell.report_text_for_test("Inventory Profitability Report");
    assert!(text.contains("WIDGET"), "{text}");
    assert!(text.contains("200.00"), "{text}");
    assert!(text.contains("120.00"), "{text}");
    assert!(text.contains("80.00"), "{text}");
}
