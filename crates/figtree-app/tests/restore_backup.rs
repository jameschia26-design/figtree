//! Opening a `.ptb` backup from the Restore Wizard, read-only.
use figtree_app::restore::{read_backup, WizardError};

/// A synthetic `.DAT`: file header page, then one page holding one record.
/// The bytes are invented; no real backup is used in tests.
fn synthetic_dat(page_size: usize) -> Vec<u8> {
    let mut file = vec![0u8; page_size * 2];
    file[0..2].copy_from_slice(b"FC");
    file[42] = (page_size & 0xff) as u8;
    file[43] = (page_size >> 8) as u8;
    let base = page_size;
    // A record data page: the kind word at offset 4 is what marks one.
    file[base + 4..base + 6].copy_from_slice(&0x0056u16.to_le_bytes());
    let table_at = base + page_size - 2;
    file[table_at] = 16;
    file[table_at + 1] = 0;
    let at = base + 16;
    file[at..at + 2].copy_from_slice(&1u16.to_le_bytes()); // record number
    file[at + 2..at + 4].copy_from_slice(&0u16.to_le_bytes()); // flags
    file[at + 4..at + 6].copy_from_slice(&0u16.to_le_bytes()); // key id
    file[at + 6..at + 8].copy_from_slice(&0u16.to_le_bytes()); // key length
    file[at + 8..at + 10].copy_from_slice(&2u16.to_le_bytes()); // tag
    file[at + 10] = 0; // flags
    file[at + 11..at + 13].copy_from_slice(&4u16.to_le_bytes()); // length
    file[at + 13..at + 17].copy_from_slice(b"1000");
    // A name entry, so the record reads as a chart account rather than a
    // nameless one the decoder rightly leaves alone.
    let name = at + 17;
    file[name..name + 2].copy_from_slice(&0x000e_u16.to_le_bytes());
    file[name + 2] = 0;
    file[name + 3..name + 5].copy_from_slice(&4u16.to_le_bytes());
    file[name + 5..name + 9].copy_from_slice(b"Cash");
    file[base + 14..base + 16].copy_from_slice(&1u16.to_le_bytes());
    file
}

fn write_backup(path: &std::path::Path, with_table: bool) {
    let file = std::fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::SimpleFileOptions = Default::default();
    if with_table {
        zip.start_file("CHART.DAT", options).unwrap();
        std::io::Write::write_all(&mut zip, &synthetic_dat(512)).unwrap();
    }
    zip.start_file("ATTRIB.DDF", options).unwrap();
    std::io::Write::write_all(&mut zip, b"synthetic").unwrap();
    zip.finish().unwrap();
}

#[test]
fn a_backup_opens_read_only_and_reports_its_tables() {
    let dir = std::env::temp_dir().join(format!("figtree-ptb-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Synthetic Company.ptb");
    write_backup(&path, true);
    let before = std::fs::read(&path).unwrap();

    let companies = read_backup(&path).unwrap();
    assert_eq!(companies.len(), 1);
    assert_eq!(companies[0].tables, 1, "CHART.DAT must be counted");
    assert!(companies[0].period.contains("tables"));

    let after = std::fs::read(&path).unwrap();
    assert_eq!(before, after, "opening a backup must not change it");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_company_is_named_after_the_file_until_the_decoder_proves_the_real_name() {
    let dir = std::env::temp_dir().join(format!("figtree-ptb-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Archive.ptb");
    write_backup(&path, false);
    let companies = read_backup(&path).unwrap();
    assert_eq!(companies[0].name, "Archive");
    assert_eq!(companies[0].tables, 0, "no data table decodes here");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_file_that_is_not_a_backup_is_refused_with_a_reason() {
    let dir = std::env::temp_dir().join(format!("figtree-ptb-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("not-a-backup.ptb");
    std::fs::write(&path, b"this is not a zip").unwrap();
    match read_backup(&path) {
        Err(WizardError::Unreadable(why)) => assert!(!why.is_empty()),
        other => panic!("expected an unreadable-backup error, got {other:?}"),
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_file_menu_offers_restore_and_it_opens_a_window() {
    let mut shell = figtree_app::Shell::default();
    let item = figtree_app::MenuItem {
        text: "Restore...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: false,
        source: String::new(),
    };
    let before = shell.window_count();
    assert!(shell.open_menu_item(&item), "Restore must open");
    assert!(shell.window_count() > before);
}

#[test]
fn a_backup_becomes_a_company_only_when_its_chart_reads() {
    let dir = std::env::temp_dir().join(format!("figtree-ptb-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let periods =
        figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12));

    let good = dir.join("Good.ptb");
    write_backup(&good, true);
    let (db, written) = figtree_app::restore::company_from_backup(&good, "Restored", &periods)
        .expect("a readable chart restores");
    assert_eq!(written, 1);
    let chart = db.chart().unwrap();
    assert_eq!(chart.accounts().len(), 1, "the account was written");
    assert_eq!(chart.accounts()[0].number, "1000");

    let empty = dir.join("Empty.ptb");
    write_backup(&empty, false);
    let refusal = match figtree_app::restore::company_from_backup(&empty, "Restored", &periods) {
        Ok(_) => panic!("an empty chart must not become a company"),
        Err(e) => e,
    };
    assert!(
        matches!(&refusal, WizardError::Unreadable(why) if why.contains("chart")),
        "the refusal says what is missing: {refusal}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

fn cached(name: &str) -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let path = std::path::PathBuf::from(home)
        .join(".cache/figtree-ptb-local")
        .join(name);
    path.is_file().then_some(path)
}

#[test]
fn the_fixture_restore_stops_at_the_document_with_no_ledger_rows() {
    let Some(path) = cached("SYNTH8.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let periods =
        figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12));
    // Fourteen of the fixture's fifteen journals pair with their rows and
    // balance; the receipt RCPT-1 states "1000.00" and has no row at all, so
    // its money is nowhere in the file. Restoring it as nothing would be a
    // wrong company rather than a smaller one, so the whole file is refused
    // and the refusal names the document.
    let refusal = match figtree_app::restore::company_from_backup(&path, "Restored", &periods) {
        Ok(_) => panic!("a document with no ledger rows must not be imported"),
        Err(e) => e.to_string(),
    };
    assert!(refusal.contains("RCPT-1"), "{refusal}");
}
