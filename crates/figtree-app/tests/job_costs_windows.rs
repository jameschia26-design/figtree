//! Maintain > Job Costs opens Maintain Phases and Maintain Cost Codes.
use figtree_app::Shell;

#[test]
fn the_phase_window_opens_and_saves_a_phase() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Job Costs/Phases...");
    assert_eq!(shell.window_titles(), vec!["Maintain Phases".to_string()]);
    assert_eq!(shell.save_phase_for_test("P1", "Rough-in"), "");
    assert_eq!(shell.phase_ids_for_test(), vec!["P1".to_string()]);
    assert_eq!(
        shell.save_phase_for_test("", "Nothing"),
        "You must enter a value in the Phase ID field before continuing."
    );
}

#[test]
fn the_cost_code_window_opens() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Job Costs/Cost Codes...");
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Cost Codes".to_string()]
    );
}
