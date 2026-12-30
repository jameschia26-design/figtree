//! Maintain Employees & Sales Reps: the window saves an employee.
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
    assert!(shell.open_menu_item(&item("Employees/Sales Reps...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Employees & Sales Reps".to_string()]
    );
}

#[test]
fn a_saved_employee_keeps_the_name_the_register_prints_and_the_wage() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Employees/Sales Reps...")));
    assert_eq!(
        shell.save_employee_for_test("E010", "Synthetic", "Worker", "3,000.00"),
        ""
    );
    assert_eq!(
        shell.employee_for_test("E010"),
        ("Synthetic Worker".to_string(), "3,000.00".to_string())
    );
}
