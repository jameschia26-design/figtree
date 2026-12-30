//! Inventory Adjustments: an adjustment moves stock value and posts a journal.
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

fn amount(text: &str) -> figtree_core::money::Cents {
    figtree_core::money::Cents::from_str_amount(text).expect("amount")
}

#[test]
fn the_window_opens_from_the_tasks_menu() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Inventory Adjustments")));
    assert_eq!(
        shell.window_titles(),
        vec!["Inventory Adjustments".to_string()]
    );
}

#[test]
fn a_reduction_moves_value_out_of_stock() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Inventory Adjustments")));
    let before = amount(&shell.account_balance_for_test("1200"));
    assert_eq!(
        shell.adjust_for_test("WIDGET", "5900", "12.50", "10.00", "-2.00"),
        ""
    );
    let after = amount(&shell.account_balance_for_test("1200"));
    assert_eq!(before - after, amount("25.00"));
}

#[test]
fn an_unknown_source_account_is_refused() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Inventory Adjustments")));
    let message = shell.adjust_for_test("WIDGET", "9999", "12.50", "10.00", "1.00");
    assert!(message.contains("9999"), "{message}");
}
