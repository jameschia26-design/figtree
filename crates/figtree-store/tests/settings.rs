//! Settings that are not part of the company row survive a reload.
use figtree_store::CompanyDb;

fn company(path: Option<&std::path::Path>) -> CompanyDb {
    let mut db = match path {
        Some(path) => CompanyDb::open(path).unwrap(),
        None => CompanyDb::open_memory().unwrap(),
    };
    if path.is_none() {
        db.create_company(
            "SYNTHETIC PARITY FIXTURE",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
            true,
            true,
        )
        .unwrap();
    }
    db
}

#[test]
fn a_setting_comes_back_after_a_reload() {
    let dir = std::env::temp_dir().join(format!("figtree-settings-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("company.db");
    let db = company(Some(&path));
    db.set_setting("payroll.uen", "202612345A").unwrap();
    db.set_setting("payroll.sdl_percent", "0.25").unwrap();
    drop(db);

    let db = CompanyDb::open(&path).unwrap();
    assert_eq!(
        db.setting("payroll.uen").unwrap().as_deref(),
        Some("202612345A")
    );
    assert_eq!(db.setting("payroll.missing").unwrap(), None);
    drop(db);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn saving_a_setting_twice_keeps_the_last_value() {
    let db = company(None);
    db.set_setting("payroll.uen", "OLD").unwrap();
    db.set_setting("payroll.uen", "202612345A").unwrap();
    assert_eq!(
        db.setting("payroll.uen").unwrap().as_deref(),
        Some("202612345A")
    );
}
