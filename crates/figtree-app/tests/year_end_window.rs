//! Tasks > System > Year-End Wizard: welcome, close options, one close.
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;

#[test]
fn the_wizard_lists_the_two_open_years_and_closes_the_oldest() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "System/Year-End Wizard");
    assert_eq!(
        shell.window_titles(),
        vec!["Year-End Wizard - Welcome".to_string()]
    );
    let years = shell.year_end_years_for_test();
    assert_eq!(years.len(), 2);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    assert!(harness.query_by_label("Close Year").is_none());
    harness.get_by_label("Next >").click();
    harness.run();
    assert_eq!(harness.state().year_end_years_for_test(), years);
    harness.get_by_label("Close Year").click();
    harness.run();
    harness.step();
    let after = harness.state().year_end_years_for_test();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0], years[1]);
}
