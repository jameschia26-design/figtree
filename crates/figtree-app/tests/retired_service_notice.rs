//! A retired service answers with the reference's own notice.
use figtree_app::Shell;

#[test]
fn select_for_payroll_entry_says_the_service_is_no_longer_available() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Select for Payroll Entry...");
    let text = shell.notice_for_test().expect("notice");
    assert!(text.starts_with("This service is no longer available with this version of Figtree."));
    assert!(text.contains("Obsolescence Information"));
}

#[test]
fn payroll_entry_asks_for_the_setup_wizard_first() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Payroll Entry...");
    let text = shell.notice_for_test().expect("notice");
    assert!(
        text.ends_with("Click OK to continue setting up payroll."),
        "{text}"
    );
    shell.answer_notice_yes_for_test();
    assert!(shell
        .window_titles()
        .iter()
        .any(|title| title.contains("Payroll Setup")));
}

#[test]
fn shipments_is_retired_without_the_tick() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Shipments/Shipments");
    let text = shell.notice_for_test().expect("notice");
    assert!(text.contains("no longer available"));
    assert!(!shell.notice_has_tick_for_test());
}
