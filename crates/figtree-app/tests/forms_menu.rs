//! Reports & Forms > Forms opens the chooser on the chosen Form Type.
use figtree_app::Shell;

#[test]
fn the_forms_submenu_lands_on_its_form_type() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("Reports & Forms", "Forms/Customer Statements...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Report or Form".to_string()]
    );
    assert_eq!(
        shell.selector_form_type_for_test().as_deref(),
        Some("Customer Statements")
    );
}

#[test]
fn an_unlisted_form_entry_still_opens_the_chooser() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("Reports & Forms", "Forms/Crystal Report Designer...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Report or Form".to_string()]
    );
}
