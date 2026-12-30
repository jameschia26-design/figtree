//! The Account Reconciliation window on the fixture cash account.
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
fn the_window_opens_on_the_first_cash_account_and_lists_its_lines() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Account Reconciliation...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Account Reconciliation - Cash on Hand".to_string()]
    );
    let text = shell.reconcile_text_for_test();
    assert!(text.contains("GJ1"), "{text}");
    assert!(text.contains("5,000.00"), "{text}");
    assert!(text.contains("2,000.00"), "{text}");
}
