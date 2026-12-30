//! Tasks > Void Invoice opens the dialog, and a date that will not parse is
//! refused as a code rather than a made-up sentence.

use figtree_app::Shell;

#[test]
fn the_void_invoice_leaf_opens_the_dialog() {
    let mut shell = Shell::synthetic();
    shell.open_screen_for_test("Void Invoice");
    assert!(
        shell.has_window_for_test("Void Existing Invoice"),
        "titles: {:?}",
        shell.window_titles()
    );
}

#[test]
fn with_no_invoice_open_the_dialog_refuses() {
    let mut shell = Shell::synthetic();
    shell.open_screen_for_test("Void Invoice");
    shell.set_void_invoice_date_for_test("not a date");
    shell.press_void_invoice_ok_for_test();
    shell.handle_void_invoice_for_test();
    assert_eq!(
        shell.void_invoice_problem_for_test(),
        Some("NoInvoice"),
        "a void with nothing to void must refuse, not invent an invoice"
    );
}
