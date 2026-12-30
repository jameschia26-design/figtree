//! File > Archive Company and File > Sync with Outlook.
use figtree_app::Shell;

#[test]
fn archive_company_opens_with_a_dated_name() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("File", "Archive Company...");
    assert_eq!(shell.window_titles(), vec!["Archive Company".to_string()]);
    assert!(shell.archive_name_for_test().starts_with("Archive-"));
}

#[test]
fn sync_with_outlook_says_it_is_missing() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("File", "Sync with Outlook...");
    assert_eq!(shell.window_titles(), vec!["Outlook Sync".to_string()]);
    assert_eq!(
        shell.notice_for_test().as_deref(),
        Some("Outlook has not been installed or must be reinstalled before you can sync with it.")
    );
}
