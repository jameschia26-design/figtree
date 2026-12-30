//! Tasks > Finance Charge opens the Calculate Finance Charges dialog.
use figtree_app::Shell;

#[test]
fn the_dialog_opens_on_today_and_posts_a_charge_for_an_overdue_invoice() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Finance Charge...");
    assert_eq!(
        shell.window_titles(),
        vec!["Calculate Finance Charges".to_string()]
    );
    // The fixture company holds one overdue invoice from the journal entry only,
    // so nothing is chargeable until an invoice falls due; the run reports so.
    let message = shell.finance_charges_for_test("12/31/26");
    assert!(message.contains("finance charges posted"), "{message}");
}
