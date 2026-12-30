//! Options > Global: four tabs of company-wide settings.
use figtree_app::{global_options::HideKind, Shell};

#[test]
fn the_window_opens_on_the_accounting_tab_and_saves() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Options", "Global...");
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Global Options".to_string()]
    );
    assert!(!shell
        .global_options_for_test()
        .hides_accounts(HideKind::Payable));
    shell.show_payable_accounts_for_test();
    assert!(shell
        .global_options_for_test()
        .hides_accounts(HideKind::Payable));
}
