//! Write Checks: the window posts one balanced cheque.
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
fn the_window_opens_from_the_tasks_menu() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(shell.window_titles(), vec!["Write Checks".to_string()]);
}

#[test]
fn a_saved_cheque_moves_cash_out_of_the_bank_account() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(
        shell.save_check_for_test("1001", "Synthetic Vendor One", "5000", "500.00"),
        ""
    );
    // Cash started at 3,000.00 and the cheque takes 500.00 out of it.
    assert!(shell.open_menu_item(&item("Account Register...")));
    let register = shell.register_text_for_test();
    assert!(register.contains("1001"), "{register}");
    assert!(register.contains("500.00"), "{register}");
    assert!(register.contains("2,500.00"), "{register}");
}

#[test]
fn a_cheque_to_a_missing_expense_account_is_refused() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(
        shell.save_check_for_test("1002", "Synthetic Vendor One", "", "10.00"),
        "You must enter a value in the Expense Account field before continuing."
    );
}
