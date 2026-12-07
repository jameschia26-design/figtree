//! Select a Report or Form: the Forms tab lists the forms from the install CD.
use figtree_app::Shell;

#[test]
fn the_forms_tab_lists_the_extracted_forms_by_type() {
    let shell = Shell::default();
    let (types, forms) = shell.forms_for_test();
    assert!(types > 0, "no form types were read");
    assert!(forms > 0, "no forms were read");
}

#[test]
fn report_groups_opens_the_selector_on_its_own_category() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&crate::item("Report Groups...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Report or Form".to_string()]
    );
    assert_eq!(shell.selector_category_for_test(), "Report Groups");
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
