//! File > Open Company lists the company files in the companies folder.
mod common;
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::CompanyDb;
use std::path::{Path, PathBuf};

fn company_file(dir: &Path, file: &str, name: &str) -> PathBuf {
    let path = dir.join(file);
    let mut db = CompanyDb::open(&path).unwrap();
    db.create_company(
        name,
        &PeriodSettings::new(1, Period::new(2026, 7)),
        true,
        true,
    )
    .unwrap();
    path
}

fn harness(shell: Shell) -> Harness<'static, Shell> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    harness
}

#[test]
fn the_open_company_window_opens() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Company...");
    assert_eq!(shell.window_titles(), vec!["Open Company".to_string()]);
    assert_eq!(
        shell.notice_for_test(),
        None,
        "nothing is open to ask about"
    );
    assert!(!shell.company_open);
}

#[test]
fn opening_another_company_asks_whether_to_keep_this_one() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("File", "Open Company...");
    assert_eq!(shell.window_titles(), vec!["Open Company".to_string()]);
    let text = shell.notice_for_test().unwrap_or_default();
    assert!(
        text.starts_with("Do you want to keep ") && text.ends_with(" open?"),
        "{text}"
    );
    shell.answer_notice_no_for_test();
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title == "Open Company"),
        "{:?}",
        shell.window_titles()
    );
}

#[test]
fn startup_picker_can_cancel_then_open_the_selected_company() {
    let dir = common::temp_dir();
    let first = company_file(&dir, "first.figtree", "A Synthetic Company");
    let second = company_file(&dir, "second.figtree", "Z Synthetic Company");
    let bytes = [&first, &second].map(|path| std::fs::read(path).unwrap());

    let mut shell = Shell::synthetic();
    shell.set_companies_dir_for_test(&dir);
    shell.open_screen_for_test("Write Checks");
    shell.set_write_check_for_test("Synthetic Payee", "25.00", "5000");
    shell.open_screen_with_menu("File", "Close Company");
    let mut harness = harness(shell);
    harness.get_by_label("Open an existing company").click();
    harness.run();
    harness.get_by_label("Z Synthetic Company").click();
    harness.run();
    harness.get_by_label("Cancel").click();
    harness.run();
    assert!(!harness.state().company_open);
    assert!(harness.state().window_titles().is_empty());
    assert_eq!(
        [&first, &second].map(|path| std::fs::read(path).unwrap()),
        bytes,
        "showing the picker writes to no company"
    );

    harness.get_by_label("Open an existing company").click();
    harness.run();
    harness.get_by_label("Z Synthetic Company").click();
    harness.run();
    harness.get_by_label("OK").click();
    harness.run();
    harness.run();
    assert!(harness.state().company_open);
    assert_eq!(
        harness.state().company_name_for_test(),
        "Z Synthetic Company"
    );
    assert_eq!(harness.state().status_for_test().0, "Z Synthetic Company");
    assert!(harness.state().window_titles().is_empty());
    let db = CompanyDb::open_read_only(&second).unwrap();
    assert!(db.journals().unwrap().is_empty());
    assert_eq!(
        db.audit_count().unwrap(),
        2,
        "one create and one recent-company entry"
    );
}

#[test]
fn a_fresh_launch_opens_the_chosen_company() {
    let dir = common::temp_dir();
    company_file(&dir, "first.figtree", "A Synthetic Company");
    company_file(&dir, "second.figtree", "Z Synthetic Company");
    let mut shell = Shell::default();
    shell.set_companies_dir_for_test(&dir);
    let mut harness = harness(shell);
    harness.get_by_label("Open an existing company").click();
    harness.run();
    assert!(!harness.state().company_open);
    harness.get_by_label("Z Synthetic Company").click();
    harness.run();
    harness.get_by_label("OK").click();
    harness.run();
    let shell = harness.state();
    assert!(shell.company_open);
    assert!(!shell.read_only_for_test());
    assert_eq!(shell.company_name_for_test(), "Z Synthetic Company");
    assert_eq!(shell.current_period_for_test(), "2026-07");
}

#[test]
fn cancelling_the_picker_keeps_the_open_company() {
    let dir = common::temp_dir();
    company_file(&dir, "other.figtree", "Other Synthetic Company");
    let mut shell = Shell::synthetic();
    shell.set_companies_dir_for_test(&dir);
    let counts = shell.record_counts_for_test();
    let mut harness = harness(shell);
    for button in ["Cancel", "OK"] {
        harness
            .state_mut()
            .open_screen_with_menu("File", "Open Company...");
        harness.run();
        harness.get_by_label("Yes").click();
        harness.run();
        assert!(harness.state().company_open);
        assert_eq!(
            harness.state().company_name_for_test(),
            "SYNTHETIC PARITY FIXTURE"
        );
        assert_eq!(harness.state().record_counts_for_test(), counts);
        harness.get_by_label(button).click();
        harness.run();
        assert!(harness.state().company_open);
        assert!(harness.state().window_titles().is_empty());
    }
    assert_eq!(
        harness.state().company_name_for_test(),
        "Other Synthetic Company"
    );
}
