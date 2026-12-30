//! Tasks > System > Purge Wizard: welcome, back up, then purge.
mod common;
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::CompanyDb;

#[test]
fn the_wizard_opens_on_welcome_and_refuses_to_purge_without_a_backup() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("Tasks", "System/Purge Wizard");
    assert_eq!(
        shell.window_titles(),
        vec!["Purge Wizard - Welcome".to_string()]
    );
    assert_eq!(
        shell.purge_for_test(),
        "You must back up the company before purging."
    );
}

#[test]
fn the_backup_button_writes_a_company_copy_before_purge() {
    let _cwd = common::cwd_lock();
    let dir = std::env::temp_dir().join(format!("figtree-purge-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("live.figtree");
    {
        let mut db = CompanyDb::open(&path).unwrap();
        db.create_company(
            "Synthetic Purge Company",
            &PeriodSettings::new(1, Period::new(2026, 12)),
            true,
            true,
        )
        .unwrap();
    }
    let mut shell = Shell::default();
    shell.close_company_for_test();
    common::open_company_picker_in_dir(&mut shell, &dir);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    harness.get_by_label("OK").click();
    harness.run();
    harness
        .state_mut()
        .open_screen_with_menu("Tasks", "System/Purge Wizard");
    harness.run();
    harness.get_by_label("Next >").click();
    harness.run();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    harness.get_by_label("Back Up").click();
    harness.run();
    harness.run();
    let copies: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|file| file != &path)
        .collect();
    let [backup] = copies.as_slice() else {
        panic!("expected one backup, got {copies:?}");
    };
    assert_eq!(
        CompanyDb::open_read_only(backup)
            .unwrap()
            .company_name()
            .unwrap(),
        "Synthetic Purge Company"
    );
    harness.get_by_label("Next >").click();
    harness.run();
    harness.get_by_label("Purge").click();
    harness.run();
    assert_eq!(harness.state().status_message(), "Purged 0 old journals.");
    drop(harness);
    std::fs::remove_file(backup).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
