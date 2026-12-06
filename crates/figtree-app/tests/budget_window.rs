//! Maintain Budgets: the window lists accounts and keeps a monthly figure.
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
fn the_window_lists_income_statement_accounts_from_the_chart() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Budgets...")));
    assert_eq!(shell.window_titles(), vec!["Maintain Budgets".to_string()]);
    let text = shell.budget_text_for_test();
    assert!(text.contains("4000 Professional Fees"), "{text}");
    assert!(text.contains("6000 Wages Expense"), "{text}");
    assert!(
        !text.contains("1010"),
        "cash is a balance sheet account: {text}"
    );
}

#[test]
fn a_monthly_figure_is_saved_under_the_budget_name() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Budgets...")));
    shell.fill_budget_for_test("Synthetic Budget", "4000", 1, "1,250.00");
    assert_eq!(shell.save_budget_for_test(), "");
    assert_eq!(shell.budget_total_for_test(), "1,250.00");
}

#[test]
fn a_nameless_budget_is_refused() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Budgets...")));
    shell.fill_budget_for_test("", "4000", 1, "10.00");
    assert_eq!(
        shell.save_budget_for_test(),
        "You must enter a value in the Budget Name field before continuing."
    );
}
