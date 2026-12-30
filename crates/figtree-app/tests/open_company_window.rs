//! File > Open Company lists the company files in the working folder.
mod common;
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::CompanyDb;

#[test]
fn the_open_company_window_opens() {
    let _cwd = common::cwd_lock();
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Company...");
    assert_eq!(shell.window_titles(), vec!["Open Company".to_string()]);
}

#[test]
fn opening_another_company_asks_whether_to_keep_this_one() {
    let _cwd = common::cwd_lock();
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Company...");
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
    let _cwd = common::cwd_lock();
    let dir = std::env::temp_dir().join(format!("figtree-picker-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let first = dir.join("first.figtree");
    let second = dir.join("second.figtree");
    for (path, name) in [
        (&first, "A Synthetic Company"),
        (&second, "Z Synthetic Company"),
    ] {
        let mut db = CompanyDb::open(path).unwrap();
        db.create_company(
            name,
            &PeriodSettings::new(1, Period::new(2026, 7)),
            true,
            true,
        )
        .unwrap();
    }

    let mut shell = Shell::default();
    shell.open_screen_for_test("Write Checks");
    shell.set_write_check_for_test("Synthetic Payee", "25.00", "5000");
    shell.open_screen_with_menu("File", "Close Company");
    common::open_company_picker_in_dir(&mut shell, &dir);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    harness.get_by_label("Z Synthetic Company").click();
    harness.run();
    harness.get_by_label("Cancel").click();
    harness.run();
    assert!(!harness.state().company_open);
    assert!(harness.state().window_titles().is_empty());

    common::open_company_picker_in_dir(harness.state_mut(), &dir);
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
    drop(db);
    drop(harness);
    std::fs::remove_file(first).unwrap();
    std::fs::remove_file(second).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
