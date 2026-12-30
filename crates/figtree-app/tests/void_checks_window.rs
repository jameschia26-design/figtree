//! Tasks > Void Checks opens Void Existing Checks.
use figtree_app::Shell;

#[test]
fn the_window_opens_on_the_checking_account() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Void Checks...");
    assert_eq!(
        shell.window_titles(),
        vec!["Void Existing Checks".to_string()]
    );
    let message = shell.void_first_check_for_test();
    assert!(
        message.contains("voided") || message.contains("Choose a check"),
        "{message}"
    );
}
