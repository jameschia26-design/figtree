//! Maintain Users: the window keeps the company's users.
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
fn a_user_added_in_the_window_is_kept() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Users")));
    assert_eq!(
        shell.window_titles(),
        vec!["User Security - SYNTHETIC PARITY FIXTURE".to_string()]
    );
    assert_eq!(shell.add_user_for_test("Synthetic User"), "");
    assert_eq!(shell.users_for_test(), vec!["Synthetic User".to_string()]);
}

#[test]
fn a_repeated_user_is_refused() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Users")));
    assert_eq!(shell.add_user_for_test("Synthetic User"), "");
    let message = shell.add_user_for_test("Synthetic User");
    assert!(message.contains("already exists"), "{message}");
}
