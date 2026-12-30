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

    // The journals are not fully decoded in this file, and that must show up as
    // a refusal rather than as a company with money missing.
    use figtree_ptb::PtbError;
    assert!(
        matches!(
            backup.read_company(),
            Err(PtbError::MalformedJournal(_)
                | PtbError::MissingJournal(_)
                | PtbError::InvalidHeaderKey
                | PtbError::AmbiguousHeader
                | PtbError::OrphanJournalRows
                | PtbError::MissingAmounts(_)
                | PtbError::NoFigures)
        ),
        "the legacy journals must be refused rather than restored with money missing"
    );

    assert_eq!(
        fingerprint(&path),
        before,
        "reading a backup must not touch a byte of it"
    );
}
