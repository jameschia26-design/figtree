//! Change Customer ID: the dialog renames the customer's ID and nothing else.
use figtree_app::Shell;

#[test]
fn the_dialog_refuses_a_blank_customer() {
    let mut shell = Shell::synthetic();
    assert_eq!(
        shell.open_change_id("Customer", ""),
        "You must enter a value in the Customer ID field before continuing."
    );
}

#[test]
fn renaming_a_customer_changes_the_id_the_reports_print() {
    let mut shell = Shell::synthetic();
    assert_eq!(shell.open_change_id("Customer", "SYN-C1"), "");
    assert!(shell
        .window_titles()
        .contains(&"Change Customer ID".to_string()));
    assert_eq!(shell.change_id_for_test("SYN-C9"), "");
    // The customer list prints the ID field, so the new one shows up there.
    assert!(shell.open_menu_item(&crate::item("Customer List")));
    let text = shell.report_text_for_test("Customer List");
    assert!(text.contains("SYN-C9"), "{text}");
}

#[test]
fn renaming_to_the_same_id_is_refused() {
    let mut shell = Shell::synthetic();
    assert_eq!(shell.open_change_id("Customer", "SYN-C1"), "");
    let refusal = shell.change_id_for_test("SYN-C1");
    assert!(refusal.contains("same as the current one"), "{refusal}");
}

pub(crate) fn item(text: &str) -> figtree_app::MenuItem {
    figtree_app::MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    }
}
