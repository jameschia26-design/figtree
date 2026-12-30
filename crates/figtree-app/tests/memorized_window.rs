//! Maintain > Memorized Transactions opens one window per kind.
use figtree_app::Shell;

#[test]
fn the_memorized_sales_invoice_window_opens() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Memorized Transactions/Sales Invoices...");
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Memorized Sales Invoices".to_string()]
    );
    assert_eq!(shell.memorized_for_test()[0].1, 0);
    assert_eq!(
        shell.save_memorized_for_test("M1", "WIDGET", 1250),
        "saved 1"
    );
    assert_eq!(shell.memorized_for_test()[0].1, 1);
}

#[test]
fn a_memorized_transaction_without_an_id_is_refused() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Memorized Transactions/Payments...");
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Memorized Payments".to_string()]
    );
    assert_eq!(
        shell.save_memorized_for_test("", "WIDGET", 100),
        "You must enter a transaction ID."
    );
}
