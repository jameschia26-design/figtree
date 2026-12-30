//! Maintain Budgets: the window lists accounts and keeps a monthly figure.
use egui_kittest::{kittest::Queryable, Harness};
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
    let mut shell = Shell::synthetic();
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
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Budgets...")));
    shell.fill_budget_for_test("Synthetic Budget", "4000", 1, "1,250.00");
    assert_eq!(shell.save_budget_for_test(), "");
    assert_eq!(shell.budget_total_for_test(), "1,250.00");
}

#[test]
fn save_button_persists_the_budget_for_other_windows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Budgets...")));
    shell.fill_budget_for_test("Button Budget", "4000", 1, "125.50");
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    assert!(harness
        .state()
        .setting_for_test("budget.Button Budget")
        .is_none());
    harness.get_by_label("Save").click();
    harness.run();
    let stored = harness
        .state()
        .setting_for_test("budget.Button Budget")
        .expect("Save stores the budget in the company");
    let saved: figtree_app::budgets::BudgetWindow = serde_json::from_str(&stored).unwrap();
    assert_eq!(saved.total().cents(), 12_550);
}

/// Saves one budget with a February figure for account 4000, then closes it.
fn keep_budget(shell: &mut Shell, name: &str, amount: &str) {
    shell.open_screen_with_menu("Maintain", "Budgets...");
    shell.fill_budget_for_test(name, "4000", 2, amount);
    assert_eq!(shell.save_budget_for_test(), "");
    shell.close_window_for_test(shell.window_count() - 1);
}

/// The open window's budget name and its February figure for account 4000.
fn shown(shell: &Shell) -> (String, String) {
    let budget = shell.budget_for_test().expect("open window");
    let row = budget
        .rows
        .iter()
        .find(|row| row.account == "4000")
        .expect("row");
    (budget.name.clone(), row.months[1].clone())
}

fn stored(shell: &Shell, name: &str) -> figtree_app::budgets::BudgetWindow {
    let text = shell
        .setting_for_test(&format!("budget.{name}"))
        .expect("stored budget");
    serde_json::from_str(&text).unwrap()
}

fn harness(shell: Shell) -> Harness<'static, Shell> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    harness
}

fn pair(name: &str, amount: &str) -> (String, String) {
    (name.to_string(), amount.to_string())
}

#[test]
fn both_menu_labels_open_one_blank_window() {
    let mut shell = Shell::synthetic();
    keep_budget(&mut shell, "Budget", "1.00");
    let closed = shell.window_count();
    for label in ["Budgets", "Budgets...", "Maintain Budgets"] {
        shell.open_screen_for_test(label);
        assert_eq!(shell.window_count(), closed + 1, "{label}");
        assert_eq!(shown(&shell), pair("", ""), "{label}");
    }
}

#[test]
fn a_saved_budget_is_chosen_changed_and_found_again() {
    let mut shell = Shell::synthetic();
    keep_budget(&mut shell, "Alpha Budget", "100.00");
    keep_budget(&mut shell, "Second Budget", "1,250.55");
    shell.open_screen_with_menu("Maintain", "Budgets...");
    let mut harness = harness(shell);
    assert_eq!(shown(harness.state()), pair("", ""));

    harness.get_by_label("..").click();
    harness.run();
    harness.get_by_label("Second Budget").click();
    harness.run();
    assert_eq!(shown(harness.state()), pair("Second Budget", "1,250.55"));
    assert_eq!(harness.state().budget_total_for_test(), "1,250.55");

    harness
        .state_mut()
        .fill_budget_for_test("Second Budget", "4000", 2, "2,000.10");
    harness.get_by_label("Save").click();
    harness.run();
    harness.get_by_label("Close window").click();
    harness.run();
    assert!(harness.state().window_titles().is_empty());
    harness
        .state_mut()
        .open_screen_with_menu("Maintain", "Budgets...");
    harness.run();
    assert_eq!(shown(harness.state()), pair("", ""));

    // The arrows walk the saved budgets in name order and stop at either end.
    for (arrow, expected) in [
        ("<", pair("Second Budget", "2,000.10")),
        ("<", pair("Alpha Budget", "100.00")),
        ("<", pair("Alpha Budget", "100.00")),
        (">", pair("Second Budget", "2,000.10")),
        (">", pair("Second Budget", "2,000.10")),
    ] {
        harness.get_by_label(arrow).click();
        harness.run();
        assert_eq!(shown(harness.state()), expected);
    }
    let shell = harness.state();
    assert_eq!(stored(shell, "Alpha Budget").total().cents(), 10_000);
    assert_eq!(stored(shell, "Second Budget").total().cents(), 200_010);
}

#[test]
fn a_new_draft_never_overwrites_a_saved_budget() {
    let mut shell = Shell::synthetic();
    keep_budget(&mut shell, "Kept Budget", "1,250.55");
    let before = shell.setting_for_test("budget.Kept Budget");
    shell.open_screen_with_menu("Maintain", "Budgets...");
    let mut harness = harness(shell);
    for (name, refusal) in [
        (
            "",
            "You must enter a value in the Budget Name field before continuing.",
        ),
        (
            "Kept Budget",
            "This Budget Name already exists in the company database.",
        ),
        (
            " Kept Budget ",
            "This Budget Name already exists in the company database.",
        ),
    ] {
        harness
            .state_mut()
            .fill_budget_for_test(name, "4000", 2, "9.00");
        harness.get_by_label("Save").click();
        harness.run();
        assert!(harness.query_by_label(refusal).is_some(), "{name:?}");
        assert_eq!(
            harness.state().setting_for_test("budget.Kept Budget"),
            before
        );
    }
}

#[test]
fn moving_off_unsaved_figures_asks_first() {
    let mut shell = Shell::synthetic();
    keep_budget(&mut shell, "Alpha Budget", "100.00");
    keep_budget(&mut shell, "Second Budget", "200.00");
    shell.open_screen_with_menu("Maintain", "Budgets...");
    let mut harness = harness(shell);
    for (answer, kept) in [("No", 10_000), ("Yes", 30_000)] {
        harness.get_by_label("<").click();
        harness.run();
        if answer == "No" {
            harness.get_by_label("<").click();
            harness.run();
        }
        assert_eq!(shown(harness.state()), pair("Alpha Budget", "100.00"));
        harness
            .state_mut()
            .fill_budget_for_test("Alpha Budget", "4000", 2, "300.00");
        harness.get_by_label(">").click();
        harness.run();
        assert_eq!(shown(harness.state()), pair("Alpha Budget", "300.00"));
        assert!(harness.state().notice_for_test().is_some());
        harness.get_by_label(answer).click();
        harness.run();
        assert_eq!(shown(harness.state()), pair("Second Budget", "200.00"));
        let alpha = stored(harness.state(), "Alpha Budget");
        assert_eq!(alpha.total().cents(), kept);
    }
}

#[test]
fn a_nameless_budget_is_refused() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Budgets...")));
    shell.fill_budget_for_test("", "4000", 1, "10.00");
    assert_eq!(
        shell.save_budget_for_test(),
        "You must enter a value in the Budget Name field before continuing."
    );
}
