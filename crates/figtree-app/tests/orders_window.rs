//! Orders and quotes: each window opens on its own kind of document and saves.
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
fn each_of_the_four_opens_its_own_window() {
    for (word, title) in [
        ("Quotes", "Quote"),
        ("Sales Orders", "Sales Order"),
        ("Proposals", "Proposal"),
        ("Purchase Orders", "Purchase Order"),
    ] {
        let mut shell = Shell::default();
        assert!(shell.open_menu_item(&item(word)), "{word}");
        assert!(shell.window_titles().contains(&title.to_string()), "{word}");
    }
}
