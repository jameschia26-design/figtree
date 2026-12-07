//! Maintain > Payroll > Set Up Formulas Manually.
use figtree_app::Shell;

#[test]
fn the_formula_window_opens_and_refuses_in_the_captured_order() {
    let mut shell = Shell::default();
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
