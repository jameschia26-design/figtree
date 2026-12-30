//! The reader against a real company backup: read-only, and honest about what it
//! cannot read.
//!
//! The file is a real company's, so it is never in the repository and this test
//! skips when it is not on the machine. It prints counts, never a name, an
//! account or an amount, and it fails if the file's bytes move by so much as one
//! before and after the read.
use std::path::{Path, PathBuf};

fn cached(name: &str) -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let path = PathBuf::from(home)
        .join(".cache/figtree-ptb-local")
        .join(name);
    path.is_file().then_some(path)
}

/// FNV-1a over the whole file, enough to notice a changed byte without pulling
/// a digest crate in for one test.
fn fingerprint(path: &Path) -> u64 {
    let bytes = std::fs::read(path).expect("read");
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[test]
fn a_real_backup_reads_without_changing_a_byte_and_refuses_to_become_a_company() {
    let Some(path) = cached("backup.ptb") else {
        eprintln!("real backup not on this machine; nothing checked");
        return;
    };
    let before = fingerprint(&path);

    let Ok(backup) = figtree_ptb::Ptb::open(&path) else {
        panic!("the legacy container did not open");
    };
    let members = backup.names().count();
    assert!(members > 0, "a backup has members");

    let summaries = backup.summary();
    assert!(!summaries.is_empty(), "it has tables");
    let records: usize = summaries.iter().map(|s| s.records).sum();
    assert!(records > 0, "it holds records");

    // The chart is the one table this build reads in full; a real company has
    // one, and every account it yields is either a number or nothing.
    let Ok(accounts) = backup.accounts() else {
        panic!("the legacy chart could not be read");
    };
    assert!(!accounts.is_empty(), "a real company has a chart");
    let numbered = accounts
        .iter()
        .filter(|a| a.number.chars().all(|c| c.is_ascii_digit()) && !a.number.is_empty())
        .count();
    assert_eq!(
        numbered,
        accounts.len(),
        "every account the chart yields carries a number"
    );

    assert_eq!(accounts.len(), 142);

    // Both journal tables read whole: as many records as the file counts.
    for (name, count) in [("JRNLHDR.DAT", 4980), ("JRNLROW.DAT", 23_110)] {
        let table = summaries.iter().find(|s| s.name == name).expect("table");
        assert_eq!((table.records, table.bad_records), (count, 0), "{name}");
    }
    let Ok(journals) = backup.journals() else {
        panic!("the legacy journals could not be read");
    };
    assert_eq!(journals.len(), 4980);
    let postings: usize = journals.iter().map(|j| j.rows.len()).sum();
    assert_eq!(postings, 18_951);
    let Ok(rows) = backup.journal_rows() else {
        panic!("the legacy rows could not be read");
    };
    assert_eq!(rows.len(), postings, "every posting has its header");
    let unbalanced = journals
        .iter()
        .map(|j| j.totals())
        .filter(|(debit, credit)| debit != credit)
        .count();
    assert_eq!(unbalanced, 0, "every journal balances to the cent");

    // One header has no row in the file at all. What it moved is not known, so
    // the file must not become a company, and that must be the reason given.
    let without_rows = journals
        .iter()
        .filter(|j| j.rows.is_empty() && !j.figure_absent)
        .count();
    assert_eq!(without_rows, 1);
    assert!(
        matches!(
            backup.read_company(),
            Err(figtree_ptb::PtbError::MissingAmounts(_))
        ),
        "the legacy backup must be refused for the document without rows"
    );

    assert_eq!(
        fingerprint(&path),
        before,
        "reading a backup must not touch a byte of it"
    );
}
