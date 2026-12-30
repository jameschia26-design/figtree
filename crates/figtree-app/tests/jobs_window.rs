//! Maintain Jobs: the window opens and lists the jobs the company keeps.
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
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Job Costs")));
    assert_eq!(shell.window_titles(), vec!["Maintain Jobs".to_string()]);
}
