//! Reports & Forms > Forms opens the chooser on the chosen Form Type.
use figtree_app::Shell;

#[test]
fn the_forms_submenu_lands_on_its_form_type() {
    let mut shell = Shell::synthetic();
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
fn the_report_designer_does_not_open_the_chooser_in_its_place() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Reports & Forms", "Forms/Crystal Report Designer...");
    assert!(shell.window_titles().is_empty());
}

#[test]
fn the_order_forms_entry_opens_the_chooser_unfiltered() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu(
        "Reports & Forms",
        "Forms/Sales Orders, Proposals, and Quotes...",
    );
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Report or Form".to_string()]
    );
}
