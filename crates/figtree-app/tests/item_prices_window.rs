//! Item Prices: the window refuses while the company holds no items.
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
fn an_empty_company_is_refused_in_the_reference_words() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Item Prices")));
    assert_eq!(shell.window_titles(), vec!["Item Prices".to_string()]);
    assert_eq!(
        shell.item_prices_message_for_test(),
        "No items exist for this company."
    );
}
