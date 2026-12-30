//! File > New Company walks the reference's pages and creates a company file.
mod common;
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;

fn harness(shell: Shell) -> Harness<'static, Shell> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    harness
}

/// Takes the open wizard from its first page to Finish.
fn walk_to_finish(shell: &mut Shell, name: &str) {
    shell.new_company_next_for_test().unwrap();
    shell.new_company_next_for_test().unwrap();
    shell.set_new_company_name_for_test(name);
    for _ in 0..7 {
        shell.new_company_next_for_test().unwrap();
    }
}

#[test]
fn the_wizard_opens_on_the_introduction_page() {
    for mut shell in [Shell::default(), Shell::synthetic()] {
        shell.open_screen_with_menu("File", "New Company...");
        assert_eq!(
            shell.window_titles(),
            vec!["Create a New Company - Introduction".to_string()]
        );
    }
}

#[test]
fn finishing_creates_the_named_company_with_its_chart() {
    let dir = common::temp_dir();
    let mut shell = Shell::synthetic();
    shell.set_companies_dir_for_test(&dir);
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
    assert!(dir.join("JAMES TRADING.figtree").is_file());
}

#[test]
fn startup_remains_closed_after_cancel_and_opens_only_after_finish() {
    let dir = common::temp_dir();
    let mut shell = Shell::default();
    shell.set_companies_dir_for_test(&dir);
    let mut harness = harness(shell);
    harness.get_by_label("Create a new company").click();
    harness.run();
    assert!(!harness.state().company_open);
    harness.get_by_label("Cancel").click();
    harness.run();
    assert!(!harness.state().company_open);
    assert!(harness.state().window_titles().is_empty());

    harness.get_by_label("Create a new company").click();
    harness.run();
    walk_to_finish(harness.state_mut(), "Synthetic Finished Company");
    harness.run();
    assert!(!harness.state().company_open);
    assert_eq!(std::fs::read_dir(&*dir).unwrap().count(), 0);
    harness.get_by_label("Finish").click();
    harness.run();
    assert!(harness.state().company_open);
    assert_eq!(
        harness.state().company_name_for_test(),
        "Synthetic Finished Company"
    );
    assert!(harness.state().window_titles().is_empty());
    assert!(dir.join("Synthetic Finished Company.figtree").is_file());
    let status = harness.state().status_for_test();
    assert_eq!(status.0, "Synthetic Finished Company");

    // The new file is one the picker lists and opens again.
    harness
        .state_mut()
        .open_screen_with_menu("File", "Close Company");
    harness.run();
    assert!(!harness.state().company_open);
    harness.get_by_label("Open an existing company").click();
    harness.run();
    harness.get_by_label("Synthetic Finished Company").click();
    harness.run();
    harness.get_by_label("OK").click();
    harness.run();
    let shell = harness.state();
    assert!(shell.company_open);
    assert!(!shell.read_only_for_test());
    assert_eq!(shell.status_for_test(), status);
    assert_eq!(shell.chart_size_for_test(), 8);
}

#[test]
fn finish_refuses_a_taken_or_unusable_name_and_keeps_the_open_company() {
    let dir = common::temp_dir();
    let taken = dir.join("Synthetic Taken.figtree");
    std::fs::write(&taken, "keep this file").unwrap();
    let mut shell = Shell::synthetic();
    shell.set_companies_dir_for_test(&dir);
    let counts = shell.record_counts_for_test();
    shell.open_screen_with_menu("File", "New Company...");
    walk_to_finish(&mut shell, "Synthetic Taken");
    let mut harness = harness(shell);
    for (name, refusal) in [
        (
            "Synthetic Taken",
            "A company file named Synthetic Taken.figtree already exists.",
        ),
        (
            "../Synthetic",
            "The company name cannot be used in a file name.",
        ),
        (
            "Synthetic: Two",
            "The company name cannot be used in a file name.",
        ),
    ] {
        harness.state_mut().set_new_company_name_for_test(name);
        harness.get_by_label("Finish").click();
        harness.run();
        assert!(harness.query_by_label(refusal).is_some(), "{name}");
        let shell = harness.state();
        assert_eq!(
            shell.window_titles(),
            vec!["Create a New Company - Finish".to_string()]
        );
        assert!(shell.company_open);
        assert_eq!(shell.company_name_for_test(), "SYNTHETIC PARITY FIXTURE");
        assert_eq!(shell.record_counts_for_test(), counts);
        assert_eq!(std::fs::read_dir(&*dir).unwrap().count(), 1);
    }

    // The same wizard still works once the name is a free one.
    harness
        .state_mut()
        .set_new_company_name_for_test("Synthetic Free");
    harness.get_by_label("Finish").click();
    harness.run();
    assert_eq!(harness.state().company_name_for_test(), "Synthetic Free");
    assert_eq!(std::fs::read_to_string(&taken).unwrap(), "keep this file");
}

#[test]
fn cancelling_the_wizard_keeps_the_open_company() {
    let dir = common::temp_dir();
    let mut shell = Shell::synthetic();
    shell.set_companies_dir_for_test(&dir);
    let counts = shell.record_counts_for_test();
    shell.open_screen_with_menu("File", "New Company...");
    walk_to_finish(&mut shell, "Synthetic Unwanted");
    let mut harness = harness(shell);
    harness.get_by_label("Cancel").click();
    harness.run();
    let shell = harness.state();
    assert!(shell.company_open);
    assert!(shell.window_titles().is_empty());
    assert_eq!(shell.company_name_for_test(), "SYNTHETIC PARITY FIXTURE");
    assert_eq!(shell.record_counts_for_test(), counts);
    assert_eq!(std::fs::read_dir(&*dir).unwrap().count(), 0);
}

#[test]
fn a_creation_that_fails_partway_leaves_no_file_and_can_be_tried_again() {
    let dir = common::temp_dir();
    let file = dir.join("Synthetic Broken.figtree");
    // A folder where SQLite wants its journal lets the file be started and
    // then fails its first write.
    let blocker = dir.join("Synthetic Broken.figtree-journal");
    std::fs::create_dir(&blocker).unwrap();
    let mut shell = Shell::default();
    shell.set_companies_dir_for_test(&dir);
    shell.open_screen_with_menu("File", "New Company...");
    walk_to_finish(&mut shell, "Synthetic Broken");
    let mut harness = harness(shell);
    harness.get_by_label("Finish").click();
    harness.run();
    assert!(!harness.state().company_open);
    assert!(!file.exists());
    assert_eq!(
        harness.state().window_titles(),
        vec!["Create a New Company - Finish".to_string()]
    );

    std::fs::remove_dir(&blocker).unwrap();
    harness.get_by_label("Finish").click();
    harness.run();
    assert!(harness.state().company_open);
    assert!(file.is_file());
}
