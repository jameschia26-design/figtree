//! Maintain > Default Information > General Ledger: two tabs, one rounding account.
use figtree_app::Shell;

#[test]
fn the_window_saves_a_rounding_account_and_its_structure() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Default Information/General Ledger...");
    assert_eq!(
        shell.window_titles(),
        vec!["General Ledger Defaults".to_string()]
    );
    assert_eq!(shell.save_gl_defaults_for_test("3910"), "saved 9");
    assert_eq!(shell.rounding_account_for_test(), "3910");
}
