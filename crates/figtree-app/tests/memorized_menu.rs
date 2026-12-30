//! Maintain > Memorized Transactions lists four leaves (capture p-296); each
//! opens the memorized window for its own transaction kind.
use figtree_app::Shell;

#[test]
fn each_memorized_leaf_opens_its_own_window() {
    for (leaf, title) in [
        ("Quotes...", "Maintain Memorized Quotes"),
        ("Sales Invoices...", "Maintain Memorized Sales Invoices"),
        ("Purchase Orders...", "Maintain Memorized Purchase Orders"),
        ("Payments...", "Maintain Memorized Payments"),
        (
            "General Journal Entries...",
            "Maintain Memorized General Journal Entries",
        ),
    ] {
        let mut shell = Shell::synthetic();
        shell.open_screen_with_menu("Maintain", &format!("Memorized Transactions/{leaf}"));
        assert_eq!(shell.window_titles(), vec![title.to_string()], "{leaf}");
    }
}

#[test]
fn a_memorized_leaf_the_menu_does_not_list_opens_nothing() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu(
        "Maintain",
        "Memorized Transactions/Inventory Transactions...",
    );
    assert!(shell.window_titles().is_empty());
}

#[test]
fn pay_bills_still_asks_for_a_cash_account() {
    // "Payments" is a memorized leaf and also a transaction window; the menu
    // path decides, not the label alone.
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Bills/Pay Bills...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Cash Account".to_string()]
    );
}
