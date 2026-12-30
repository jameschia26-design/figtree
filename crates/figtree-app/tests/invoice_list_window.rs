//! Sales/Invoicing > List opens the Sales Invoice List (capture p-573).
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
fn the_list_button_opens_the_sales_invoice_list_with_its_rows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.fill_invoice_for_test("Synthetic Customer One", "12/7/26", "4", "250.00");
    shell.save_open_invoice_for_test();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_list_for_test();
    let titles = shell.window_titles();
    assert!(
        titles.iter().any(|t| t == "Sales Invoice List"),
        "{titles:?}"
    );
    let text = shell.list_window_text_for_test("Sales Invoice List");
    assert!(text.contains("Invoices Listed: 2"), "{text}");
    assert!(text.contains("INV-1"), "{text}");
    assert!(text.contains("Invoice No."), "{text}");
    assert!(text.contains("Unpaid"), "{text}");
    assert!(text.contains("12/7/26"), "{text}");
}
