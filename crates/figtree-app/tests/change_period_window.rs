//! Change Accounting Period: choosing a period moves the company into it.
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
fn the_window_opens_on_the_current_period() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Change Accounting Period")));
    assert_eq!(
        shell.window_titles(),
        vec!["Change Accounting Period".to_string()]
    );
    assert_eq!(shell.current_period_for_test(), "2026-12");
}

#[test]
fn choosing_next_year_moves_the_company_forward() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Change Accounting Period")));
    assert_eq!(shell.change_period_for_test(2027, 2), "");
    assert_eq!(shell.current_period_for_test(), "2027-02");
}

#[test]
fn a_year_that_is_not_open_is_refused() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Change Accounting Period")));
    let refusal = shell.change_period_for_test(2031, 1);
    assert!(!refusal.is_empty(), "a closed year was accepted");
    assert_eq!(shell.current_period_for_test(), "2026-12");
}
