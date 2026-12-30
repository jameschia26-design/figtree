//! File > Exit, Window > Close All and the start-up tick.
use figtree_app::Shell;

#[test]
fn exit_sets_the_flag() {
    let mut shell = Shell::synthetic();
    assert!(!shell.exit_requested);
    shell.open_screen_with_menu("File", "Exit");
    assert!(shell.exit_requested);
}

#[test]
fn close_all_closes_the_saved_windows() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Job Costs/Phases...");
    shell.open_screen_with_menu("Help", "About Peachtree Accounting");
    assert_eq!(shell.window_titles().len(), 2);
    shell.open_screen_with_menu("Window", "Close All");
    assert!(shell.window_titles().is_empty());
}

#[test]
fn the_start_up_tick_toggles_and_is_remembered() {
    let mut shell = Shell::synthetic();
    assert_eq!(shell.setting_for_test("start.last_company"), None);
    shell.open_screen_with_menu("Options", "Start with Last Opened Company");
    assert_eq!(
        shell.setting_for_test("start.last_company").as_deref(),
        Some("0")
    );
    shell.open_screen_with_menu("Options", "Start with Last Opened Company");
    assert_eq!(
        shell.setting_for_test("start.last_company").as_deref(),
        Some("1")
    );
}

#[test]
fn set_up_security_opens_user_security() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Users/Set Up Security...");
    assert_eq!(
        shell.window_titles(),
        vec!["User Security - SYNTHETIC PARITY FIXTURE".to_string()]
    );
}
