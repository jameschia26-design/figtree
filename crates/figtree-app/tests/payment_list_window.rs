//! Payments > Save stores the payment row, Payments > List shows it (p-559).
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
fn a_saved_payment_appears_on_the_payment_list() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-V1");
    shell.set_settlement_amount_for_test("500.00");
    shell.set_settlement_check_number_for_test("1042");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    shell.press_payment_list_for_test();
    let text = shell.list_window_text_for_test("Payment List");
    assert!(text.contains("Payments Listed: 1"), "{text}");
    assert!(text.contains("SYN-V1"), "{text}");
    assert!(text.contains("1042"), "{text}");
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn a_receipt_is_not_a_payment_on_this_list() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Receipts...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-C1");
    shell.set_settlement_amount_for_test("250.00");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    shell.press_payment_list_for_test();
    let text = shell.list_window_text_for_test("Payment List");
    assert!(text.contains("Payments Listed: 0"), "{text}");
}
