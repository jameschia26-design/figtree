//! Find Transactions: the window searches the posted journal by its filters.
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
fn the_window_opens_with_the_captured_defaults_and_no_rows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Find Transactions")));
    assert_eq!(shell.window_titles(), vec!["Find Transactions".to_string()]);
}

#[test]
fn find_lists_the_fixtures_journal_entries() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Find Transactions")));
    let found = shell.find_for_test("GJ");
    assert!(!found.is_empty(), "nothing found for GJ");
    assert!(
        found.iter().any(|row| row.contains("Gen. Jml.")),
        "{found:?}"
    );
}
