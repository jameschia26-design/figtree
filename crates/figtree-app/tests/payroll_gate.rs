//! The reference refuses to run payroll before the setup wizard is finished.
use figtree_app::{MenuItem, Shell, PAYROLL_SETUP_REFUSAL};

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
fn pay_employees_refuses_until_the_wizard_is_finished() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Pay Employees...")));
    assert_eq!(shell.status_message(), PAYROLL_SETUP_REFUSAL);
    assert!(shell
        .window_titles()
        .contains(&"Payroll Setup Wizard".to_string()));
    assert!(!shell.window_titles().contains(&"Pay Employees".to_string()));
}
