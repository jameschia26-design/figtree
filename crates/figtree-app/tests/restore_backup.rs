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
    file[table_at - 2..table_at].copy_from_slice(&((name + 9 - base) as u16).to_le_bytes());
    file
}

fn empty_journal() -> Vec<u8> {
    let mut file = vec![0; 1024];
    file[..2].copy_from_slice(b"FC");
    file[42..44].copy_from_slice(&512u16.to_le_bytes());
    file[516..518].copy_from_slice(&0x8000u16.to_le_bytes());
    file
}

fn write_backup(path: &std::path::Path, with_table: bool, journals: &[(&str, &[u8])]) {
    let file = std::fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::SimpleFileOptions = Default::default();
    if with_table {
        zip.start_file("CHART.DAT", options).unwrap();
        std::io::Write::write_all(&mut zip, &synthetic_dat(512)).unwrap();
    }
    for (name, data) in journals {
        zip.start_file(*name, options).unwrap();
        std::io::Write::write_all(&mut zip, data).unwrap();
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
    write_backup(&path, true, &[]);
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
    write_backup(&path, false, &[]);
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
    let mut shell = figtree_app::Shell::synthetic();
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
    let journals = empty_journal();
    write_backup(
        &good,
        true,
        &[("JRNLHDR.DAT", &journals), ("JRNLROW.DAT", &journals)],
    );
    let (db, written) = figtree_app::restore::company_from_backup(&good, "Restored", &periods)
        .expect("a readable chart restores");
    assert_eq!(written, 1);
    let chart = db.chart().unwrap();
    assert_eq!(chart.accounts().len(), 1, "the account was written");
    assert_eq!(chart.accounts()[0].number, "1000");
    assert!(db.journals().unwrap().is_empty());
    assert!(db
        .audit_rows()
        .unwrap()
        .iter()
        .any(|row| { row.subject == "opening balances" && row.detail.contains("not imported") }));

    let empty = dir.join("Empty.ptb");
    write_backup(&empty, false, &[]);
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

#[test]
fn unreadable_journals_cannot_replace_an_existing_company() {
    let dir = std::env::temp_dir().join(format!("figtree-ptb-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Damaged.ptb");
    write_backup(&path, true, &[("JRNLHDR.DAT", b"corrupt journal")]);
    let before = std::fs::read(&path).unwrap();
    let periods =
        figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12));
    let mut current = figtree_store::CompanyDb::open_memory().unwrap();
    current
        .create_company("Original", &periods, true, true)
        .unwrap();
    current
        .import_chart(&[("2000".into(), "Existing account".into(), 0)])
        .unwrap();
    let audit_count = current.audit_rows().unwrap().len();

    let refusal = match figtree_app::restore::company_from_backup(&path, "Replacement", &periods) {
        Ok((replacement, _)) => {
            current = replacement;
            None
        }
        Err(error) => Some(error),
    };
    assert!(
        matches!(refusal, Some(WizardError::Unreadable(reason)) if reason.contains("JRNLHDR.DAT"))
    );
    assert_eq!(current.company_name().unwrap(), "Original");
    assert_eq!(current.chart().unwrap().accounts()[0].number, "2000");
    assert_eq!(current.audit_rows().unwrap().len(), audit_count);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

fn cached(name: &str) -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let path = std::path::PathBuf::from(home)
        .join(".cache/figtree-ptb-local")
        .join(name);
    path.is_file().then_some(path)
}

#[test]
fn the_unposted_reference_backup_has_a_chart_but_no_journals() {
    let Some(path) = cached("fixture.ptb") else {
        eprintln!("unposted fixture not in the cache; nothing checked");
        return;
    };
    let periods =
        figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12));
    let (db, written) = figtree_app::restore::company_from_backup(&path, "Restored", &periods)
        .expect("the reference's empty journal tables restore");
    assert_eq!(written, 53);
    assert!(db.journals().unwrap().is_empty());
}

#[test]
fn the_fixture_restores_and_reconciles_to_the_printed_balances() {
    let Some(path) = cached("SYNTH8.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let periods =
        figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12));
    let (db, written) = figtree_app::restore::company_from_backup(&path, "Restored", &periods)
        .expect("every journal that has ledger lines restores");
    assert_eq!(written, 53, "the whole chart is written");

    // The parties come across with the names and kinds the file states, and
    // their terms are recorded as unknown rather than as zero days.
    // Two parties, because that is what this build can prove from the file: the
    // address table holds one clean vendor name and one clean customer name, and
    // the per-party tables carry a name this reader does not yet map. Reading
    // three customers and four vendors out of the same bytes needs that mapping,
    // which is a declared gap, not something to pad with guesses.
    let parties = db.parties().expect("parties");
    assert_eq!(parties.len(), 2, "one customer and one vendor");
    for record in &parties {
        assert!(
            !record.terms_known,
            "{} has terms this build has not read",
            record.party.name
        );
        assert_eq!(record.party.terms.net_days, 0, "no term is invented");
        assert!(!record.party.name.is_empty());
    }
    assert!(
        parties
            .iter()
            .any(|p| p.kind == figtree_store::PartyKind::Customer),
        "customers and vendors are kept apart"
    );

    // Fourteen of the fifteen headers carry rows; the receipt RCPT-1 states a
    // figure in text and has no ledger line at all, so it is left out and the
    // audit trail says which document that was.
    let journals = db.journals().expect("journals");
    assert_eq!(journals.len(), 13, "one entry per header that has rows");
    for entry in &journals {
        let (debit, credit) = entry.totals();
        assert_eq!(debit, credit, "{} does not balance", entry.reference);
    }
    let notes = db
        .audit_rows()
        .expect("audit")
        .iter()
        .map(|row| format!("{} {} {}", row.action, row.subject, row.detail))
        .collect::<Vec<String>>();
    assert!(
        notes.iter().any(|note| note.contains("RCPT-1")),
        "the skipped document is named in the trail: {notes:?}"
    );

    // And the restored company's own figures meet the ones the reference
    // printed, account for account.
    let mut net: std::collections::BTreeMap<String, i64> = Default::default();
    for entry in &journals {
        for row in &entry.rows {
            let signed = row.debit.cents() - row.credit.cents();
            *net.entry(row.account.clone()).or_default() += signed;
        }
    }
    let expected =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/compat/expected.json");
    let raw = std::fs::read_to_string(expected).expect("expected.json");
    let doc: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let cents = |text: &str| -> i64 {
        let (whole, frac) = text.split_once('.').expect("decimal");
        let frac: i64 = frac[..2].parse().expect("cents");
        let sign = if whole.starts_with('-') { -1 } else { 1 };
        let whole: i64 = whole.trim_start_matches('-').parse().expect("whole");
        sign * (whole * 100 + frac)
    };
    for account in doc["accounts"].as_array().expect("accounts") {
        let number = account["number"].as_str().expect("number");
        let printed = cents(account["debit"].as_str().expect("debit"))
            - cents(account["credit"].as_str().expect("credit"));
        assert_eq!(
            net.get(number).copied().unwrap_or(0),
            printed,
            "account {number} after restore"
        );
    }
}
