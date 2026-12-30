//! File > New Company walks the reference's pages and creates a company.
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;

#[test]
fn the_wizard_opens_on_the_introduction_page() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "New Company...");
    assert_eq!(
        shell.window_titles(),
        vec!["Create a New Company - Introduction".to_string()]
    );
}

#[test]
fn finishing_creates_the_named_company_with_its_chart() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "New Company...");
    // Introduction, then the product choice, then the page that wants a name.
    shell
        .new_company_next_for_test()
        .expect("to the product page");
    shell
        .new_company_next_for_test()
        .expect("to the information page");
    assert_eq!(
        shell.new_company_next_for_test(),
        Err("You must enter a value in the Company Name field before continuing.".to_string())
    );
    shell.set_new_company_name_for_test("JAMES TRADING");
    for _ in 0..7 {
        shell.new_company_next_for_test().expect("next");
    }
    shell.finish_new_company_for_test();
    assert_eq!(shell.company_name_for_test(), "JAMES TRADING");
    assert!(shell.chart_size_for_test() >= 8);
}

#[test]
fn startup_remains_closed_after_cancel_and_opens_only_after_finish() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Close Company");
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    harness.get_by_label("Create a new company").click();
    harness.run();
    assert!(!harness.state().company_open);
    harness.get_by_label("Cancel").click();
    harness.run();
    assert!(!harness.state().company_open);
    assert!(harness.state().window_titles().is_empty());

    harness.get_by_label("Create a new company").click();
    harness.run();
    let shell = harness.state_mut();
    shell.new_company_next_for_test().unwrap();
    shell.new_company_next_for_test().unwrap();
    shell.set_new_company_name_for_test("Synthetic Finished Company");
    for _ in 0..7 {
        shell.new_company_next_for_test().unwrap();
    }
    harness.run();
    assert!(!harness.state().company_open);
    harness.get_by_label("Finish").click();
    harness.run();
    assert!(harness.state().company_open);
    assert_eq!(
        harness.state().company_name_for_test(),
        "Synthetic Finished Company"
    );
    assert!(harness.state().window_titles().is_empty());
}
