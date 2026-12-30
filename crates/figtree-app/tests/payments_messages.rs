//! Payments asks for the vendor before anything else, in the reference's own
//! words (capture p-560).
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
fn payments_asks_for_the_vendor_name_before_the_amount() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    let message = shell.save_settlement_for_test();
    assert_eq!(message, "You must enter a Vendor Name.");
}
