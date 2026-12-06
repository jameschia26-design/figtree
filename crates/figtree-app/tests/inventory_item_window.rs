//! Maintain Inventory Items: the window saves an item and its accounts.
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
fn the_window_opens_from_the_maintain_menu() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Inventory Items...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Inventory Items".to_string()]
    );
}

#[test]
fn a_saved_item_keeps_its_description_and_sales_account() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Inventory Items...")));
    assert_eq!(
        shell.save_item_for_test("SYN-1", "Synthetic Widget", "4000"),
        ""
    );
    assert_eq!(
        shell.item_for_test("SYN-1"),
        ("Synthetic Widget".to_string(), "4000".to_string())
    );
}
