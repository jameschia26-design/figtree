//! Change System Date: the chosen date is where every new window starts.
//!
//! The system date is one setting for the whole process, so this file drives it
//! from a single test that runs its steps in order.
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
fn the_window_sets_the_date_every_new_window_starts_on() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Change System Date...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Change System Date".to_string()]
    );
    // A fresh company opens on the machine's own date.
    let machine = shell.today_for_test();
    assert!(!machine.is_empty());

    assert_eq!(shell.set_system_date_for_test("12/20/2026"), "");
    assert_eq!(shell.today_for_test(), "12/20/2026");

    assert!(shell.open_menu_item(&item("Change System Date...")));
    assert_eq!(shell.set_system_date_for_test("nonsense"), "Invalid date");
    assert_eq!(shell.today_for_test(), "12/20/2026");

    // Starting the program opens no company, so it moves no date; opening a
    // company that saved none goes back to the machine's own.
    let mut fresh = Shell::default();
    assert_eq!(fresh.today_for_test(), "12/20/2026");
    fresh.open_sample_company();
    assert_eq!(fresh.today_for_test(), machine);
}
