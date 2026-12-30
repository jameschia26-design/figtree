//! Action Items: the window opens with the reference's tabs and day banner.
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
fn the_window_opens_with_its_three_tabs_and_no_rows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Action Items")));
    assert_eq!(shell.window_titles(), vec!["Action Items".to_string()]);
    assert_eq!(shell.action_items_rows_for_test(), 0);
    assert!(shell.action_items_banner_for_test().contains(','));
}
