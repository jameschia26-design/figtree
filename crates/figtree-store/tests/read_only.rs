//! An archived company opens read-only: reads work, every write is refused.
use figtree_store::CompanyDb;

#[test]
fn an_archived_company_refuses_every_write() {
    let dir = std::env::temp_dir().join(format!("figtree-ro-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let live = dir.join("live.figtree");
    {
        let db = CompanyDb::open(&live).expect("open");
        db.set_setting("probe", "yes").expect("write");
        db.save_copy(dir.join("Archive-121026.figtree"))
            .expect("copy");
    }
    let archive =
        CompanyDb::open_read_only(dir.join("Archive-121026.figtree")).expect("open archive");
    assert_eq!(
        archive.setting("probe").expect("read").as_deref(),
        Some("yes")
    );
    assert!(
        archive.set_setting("probe", "no").is_err(),
        "a read-only archive must refuse the write"
    );
    assert_eq!(
        archive.setting("probe").expect("read").as_deref(),
        Some("yes")
    );
    let _ = std::fs::remove_dir_all(&dir);
}
