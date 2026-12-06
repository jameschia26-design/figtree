//! The Account Register window on the fixture cash account.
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
fn the_register_opens_on_the_first_cash_account() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Account Register...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Account Register - Cash on Hand".to_string()]
    );
    let text = shell.register_text_for_test();
    assert!(text.contains("12/5/2026"), "{text}");
    assert!(text.contains("GJ1"), "{text}");
    assert!(text.contains("5,000.00"), "{text}");
    assert!(text.contains("3,000.00"), "{text}");
    assert!(text.contains("3920"), "{text}");
    assert!(text.contains("1500"), "{text}");
}
