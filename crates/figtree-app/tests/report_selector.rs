//! The Reports & Forms menu opens the reference's selector and routes reports
//! with a builder to their own window.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: "p-124-reports-forms-menu-company.png".into(),
    }
}

#[test]
fn the_selector_opens_from_the_reports_menu() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    assert_eq!(shell.window_titles(), vec!["Select a Report or Form"]);
}

#[test]
fn selecting_a_report_with_a_builder_opens_that_report() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Aged Payables");
    let message = shell.display_selected_report_for_test();
    assert!(message.contains("Displaying Aged Payables"), "{message}");
    assert!(shell.window_titles().contains(&"Aged Payables".into()));
}

#[test]
fn a_report_with_an_empty_result_opens_with_the_reference_empty_message() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Check Register");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Check Register"
    );
    assert!(shell
        .report_text_for_test("Check Register")
        .contains("This report contains no data."));
}
