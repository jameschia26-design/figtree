//! The three remaining Default Information windows.
use figtree_app::Shell;

#[test]
fn employee_defaults_refuses_and_offers_the_payroll_wizard() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Default Information/Employees...");
    assert_eq!(
        shell.notice_for_test(),
        Some(
            "You cannot open the Employee Defaults screen because the Payroll Setup Wizard is not completed. Would you like to open the Payroll Setup Wizard now?".to_string()
        )
    );
    shell.answer_notice_yes_for_test();
    assert!(shell
        .window_titles()
        .iter()
        .any(|title| title.contains("Payroll Setup")));
}

#[test]
fn job_and_statement_defaults_open_and_save() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Default Information/Jobs...");
    shell.open_screen_with_menu("Maintain", "Default Information/Statements/Invoices...");
    assert!(shell.window_titles().contains(&"Job Defaults".to_string()));
    assert!(shell
        .window_titles()
        .contains(&"Statement/Invoices Defaults".to_string()));
    assert_eq!(
        shell.job_defaults_for_test().fields[0].label,
        "Second Contact"
    );
    assert_eq!(shell.statement_defaults_for_test().past_due_days, "15");
    shell.save_defaults_windows_for_test();
    assert_eq!(
        shell.job_defaults_for_test().fields[0].label,
        "First Contact"
    );
    assert_eq!(shell.statement_defaults_for_test().past_due_days, "30");
}
