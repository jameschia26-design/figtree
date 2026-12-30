//! Maintain > Payroll > Set Up Formulas Manually.
use figtree_app::Shell;

#[test]
fn the_formula_window_opens_and_refuses_in_the_captured_order() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Payroll/Set Up Formulas Manually");
    assert_eq!(
        shell.window_titles(),
        vec!["User-Maintained Payroll Formulas".to_string()]
    );
    assert_eq!(
        shell.save_payroll_formula_for_test("", "", ""),
        "Please enter an ID. (* = required field)"
    );
    assert!(shell
        .save_payroll_formula_for_test("CPF26", "", "")
        .starts_with("Please enter a name."));
    assert!(shell
        .save_payroll_formula_for_test("CPF26", "CPF 26", "")
        .starts_with("Please enter a formula."));
    assert_eq!(
        shell.save_payroll_formula_for_test("CPF26", "CPF 26", "ANSWER = 1"),
        ""
    );
}

#[test]
fn closing_a_typed_formula_asks_before_throwing_it_away() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Payroll/Set Up Formulas Manually");
    shell.type_payroll_formula_for_test("CPF26", "CPF 26", "ANSWER = 1");
    assert_eq!(
        shell.close_window_for_test(0),
        "You have modified the current record and have not saved it. Do you want to save this record first?"
    );
    // Yes saves the record and closes the window.
    shell.answer_notice_yes_for_test();
    assert!(shell.window_titles().is_empty());
    assert_eq!(
        shell.payroll_formula_ids_for_test(),
        vec!["CPF26".to_string()]
    );
}
