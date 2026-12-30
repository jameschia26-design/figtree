//! Payroll Entry's Jobs button opens Labor Distribution to Jobs (capture p-406).
use figtree_app::Shell;

#[test]
fn jobs_opens_labor_distribution() {
    let mut shell = Shell::synthetic();
    // Payroll Entry refuses until the set-up wizard has been through once.
    shell.save_payroll_defaults_for_test();
    shell.open_payroll_entry_past_prompt_for_test();
    shell.press_pay_run_jobs_for_test();
    {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1024.0, 768.0))
            .build_ui(|ui| shell.ui(ui.ctx()));
        harness.run();
    }
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title == "Labor Distribution to Jobs"),
        "titles: {:?}",
        shell.window_titles()
    );
    // A second press does not open a second copy.
    shell.press_pay_run_jobs_for_test();
    {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1024.0, 768.0))
            .build_ui(|ui| shell.ui(ui.ctx()));
        harness.run();
    }
    let count = shell
        .window_titles()
        .iter()
        .filter(|title| *title == "Labor Distribution to Jobs")
        .count();
    assert_eq!(count, 1);
}
