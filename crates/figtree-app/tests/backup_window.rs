//! File > Back Up opens the reference's backup window.
mod common;
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::CompanyDb;

#[test]
fn the_backup_window_opens_with_the_captured_defaults() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Back Up...");
    assert_eq!(shell.window_titles(), vec!["Back Up Company".to_string()]);
}

#[test]
fn backup_and_csv_export_write_only_when_requested_and_refuse_overwrites() {
    let _cwd = common::cwd_lock();
    let dir = std::env::temp_dir().join(format!("figtree-files-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("live.figtree");
    {
        let mut db = CompanyDb::open(&path).unwrap();
        db.create_company(
            "Synthetic File Actions",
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
        .open_screen_with_menu("File", "Back Up...");
    harness.run();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    harness.get_by_label("Back Up").click();
    harness.run();
    harness.run();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    assert!(harness
        .state()
        .status_message()
        .starts_with("Backed up to "));

    harness.state_mut().close_window_for_test(0);
    harness
        .state_mut()
        .open_screen_with_menu("File", "Select Import/Export...");
    harness.run();
    harness.get_by_label("General Ledger").click();
    harness.run();
    harness.get_by_label("Chart of Accounts").click();
    harness.run();
    let csv = dir.join("Chart-of-Accounts.csv");
    assert!(!csv.exists());
    harness.get_all_by_label("Export").last().unwrap().click();
    harness.run();
    assert!(std::fs::read_to_string(&csv)
        .unwrap()
        .starts_with("Account ID,"));
    std::fs::write(&csv, "keep this file").unwrap();
    harness.run();
    harness.get_all_by_label("Export").last().unwrap().click();
    harness.run();
    assert_eq!(std::fs::read_to_string(&csv).unwrap(), "keep this file");
    assert!(harness
        .state()
        .status_message()
        .starts_with("The file could not be written:"));

    drop(harness);
    for entry in std::fs::read_dir(&dir).unwrap() {
        std::fs::remove_file(entry.unwrap().path()).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
