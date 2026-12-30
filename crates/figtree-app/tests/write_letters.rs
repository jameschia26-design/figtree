//! Tasks > Write Letters opens the Forms tab on the right form type.
use figtree_app::Shell;

#[test]
fn customer_letters_opens_the_forms_tab() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Write Letters/Customer Letters...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Report or Form".to_string()]
    );
    assert_eq!(
        shell.selector_form_type_for_test().as_deref(),
        Some("Customer Labels and Letters")
    );
}
