//! Explore a sample company, from the startup screen (capture p-361).
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;

#[test]
fn the_sample_company_opens_with_its_chart_and_parties() {
    let mut shell = Shell::default();
    assert!(!shell.company_open);
    shell.open_sample_company();
    assert!(shell.company_open);
    assert!(!shell.read_only_for_test());
    assert_eq!(shell.status_for_test().0, "Figtree Sample Company");
    assert_eq!(shell.chart_size_for_test(), 8);
    assert_eq!(shell.parties_named_for_test("Sample Customer").len(), 1);
    assert_eq!(shell.parties_named_for_test("Sample Vendor").len(), 1);
}

#[test]
fn the_sample_opens_only_when_asked_for_and_closes_again() {
    let shell = Shell::default();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    assert!(!harness.state().company_open);
    harness
        .get_by_label("\u{25b8} Explore a sample company")
        .click();
    harness.run();
    assert!(harness.state().company_open);
    assert_eq!(
        harness.state().company_name_for_test(),
        "Figtree Sample Company"
    );

    harness
        .state_mut()
        .open_screen_with_menu("File", "Close Company");
    harness.run();
    assert!(!harness.state().company_open);
    assert!(harness.query_by_label("Create a new company").is_some());
}
