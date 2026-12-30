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
    let mut shell = Shell::synthetic();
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

#[test]
fn a_row_typed_into_the_register_posts_and_shows_in_the_grid() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Account Register")));
    let before = shell.register_text_for_test();
    assert_eq!(
        shell.register_row_for_test("CHK-900", "6300", "75.00", true),
        "",
        "the row was refused"
    );
    let after = shell.register_text_for_test();
    assert!(after.len() > before.len(), "the row did not appear");
    assert!(after.contains("CHK-900"), "{after}");
    assert!(after.contains("75.00"), "{after}");
}

#[test]
fn a_row_naming_an_account_the_chart_lacks_is_refused() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Account Register")));
    let message = shell.register_row_for_test("CHK-901", "9999", "10.00", true);
    assert!(message.contains("9999"), "{message}");
}
