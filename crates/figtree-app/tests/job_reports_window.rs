//! The job reports print the jobs that were saved.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: "capture".into(),
    }
}

#[test]
fn a_saved_job_shows_on_the_job_list_and_the_master_file_list() {
    let mut shell = Shell::synthetic();
    assert_eq!(
        shell.save_job_for_test("JOB-001", "Synthetic job", "SYN-C1"),
        ""
    );
    // A report carried on a menu with the selector's "<Standard> " prefix must
    // still reach its report window.
    assert!(shell.open_menu_item(&item("<Standard> Job List")));
    let text = shell.report_text_for_test("Job List");
    assert!(text.contains("JOB-001"), "{text}");
    assert!(text.contains("Synthetic job"), "{text}");

    shell.open_report_selector(Some("Job Reports"));
    shell.select_report_for_test("Job Reports", "Job Master File List");
    shell.display_selected_report_for_test();
    let text = shell.report_text_for_test("Job Master File List");
    assert!(text.contains("Address Line 1"), "{text}");
    assert!(text.contains("SYN-C1"), "{text}");
}
