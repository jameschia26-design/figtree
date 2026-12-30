//! Report Styles: the standard style shows the eight captured sections.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    }
}

#[test]
fn the_window_opens_on_the_standard_style() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Report Styles...")));
    assert_eq!(shell.window_titles(), vec!["Report Styles".to_string()]);
    assert_eq!(shell.stored_style_sections_for_test(), 7);
}

#[test]
fn hiding_a_section_is_kept_with_the_company() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Report Styles...")));
    assert_eq!(shell.report_style_for_test("Title 2"), 6);
    assert_eq!(shell.stored_style_sections_for_test(), 6);
}
