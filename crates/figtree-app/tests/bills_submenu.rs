//! Tasks > Bills reaches the purchases and payments windows.
use figtree_app::Shell;

#[test]
fn enter_bills_opens_the_purchases_window() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Bills/Enter Bills...");
    assert_eq!(
        shell.window_titles(),
        vec!["Purchases/Receive Inventory".to_string()]
    );
}

#[test]
fn pay_bills_asks_for_a_cash_account_first() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Bills/Pay Bills...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Cash Account".to_string()]
    );
}
