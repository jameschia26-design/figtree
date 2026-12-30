//! File > Data Verification opens and runs both tests.
use figtree_app::Shell;

#[test]
fn the_window_opens_and_reports_a_successful_check() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("File", "Data Verification...");
    assert_eq!(shell.window_titles(), vec!["Data Verification".to_string()]);
    let result = shell.run_data_verification_for_test();
    assert_eq!(result, "Data access was successfully verified.");
}
