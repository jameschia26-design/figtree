//! The recorded ground truth must stay arithmetically sound before it is used to
//! judge a decoder: a fixture whose own debits and credits disagree would let a
//! wrong decoder look right.
use serde_json::Value;

fn cents(text: &str) -> i64 {
    let text = text.trim();
    let (whole, frac) = text.split_once('.').unwrap_or((text, "0"));
    let frac = format!("{frac:0<2}");
    let sign = if whole.starts_with('-') { -1 } else { 1 };
    let whole: i64 = whole.trim_start_matches('-').parse().expect("whole part");
    let frac: i64 = frac[..2].parse().expect("cents");
    sign * (whole * 100 + frac)
}

#[test]
fn the_recorded_trial_balance_balances() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/compat/expected.json"
    ))
    .expect("expected.json");
    let doc: Value = serde_json::from_str(&raw).expect("json");
    let accounts = doc["accounts"].as_array().expect("accounts");
    assert!(
        accounts.len() >= 7,
        "fixture holds {} accounts",
        accounts.len()
    );

    let mut debit = 0;
    let mut credit = 0;
    for account in accounts {
        let number = account["number"].as_str().expect("number");
        assert!(
            !account["description"].as_str().unwrap_or("").is_empty(),
            "{number} has no description"
        );
        debit += cents(account["debit"].as_str().expect("debit"));
        credit += cents(account["credit"].as_str().expect("credit"));
    }
    assert_eq!(
        debit, credit,
        "debits {debit} do not equal credits {credit}"
    );
    assert_eq!(
        debit,
        cents(doc["totals"]["debit"].as_str().expect("total debit")),
        "recorded total disagrees with the accounts"
    );
    assert_eq!(
        credit,
        cents(doc["totals"]["credit"].as_str().expect("total credit")),
        "recorded total disagrees with the accounts"
    );
}

#[test]
fn the_recorded_journals_balance_and_name_known_accounts() {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/compat/expected.json"
    ))
    .expect("expected.json");
    let doc: Value = serde_json::from_str(&raw).expect("json");
    let known: Vec<String> = doc["accounts"]
        .as_array()
        .expect("accounts")
        .iter()
        .map(|a| a["number"].as_str().unwrap_or_default().to_string())
        .collect();
    let journals = doc["journals"].as_array().expect("journals");
    assert_eq!(
        journals.len(),
        3,
        "the reference's journal report lists three entries"
    );

    let mut debit = 0;
    let mut credit = 0;
    for entry in journals {
        let mut entry_debit = 0;
        let mut entry_credit = 0;
        for line in entry["lines"].as_array().expect("lines") {
            let account = line["account"].as_str().expect("account");
            assert!(
                known.iter().any(|k| k == account),
                "journal names unknown account {account}"
            );
            let d = cents(line["debit"].as_str().expect("debit"));
            let c = cents(line["credit"].as_str().expect("credit"));
            entry_debit += d;
            entry_credit += c;
        }
        assert_eq!(
            entry_debit,
            entry_credit,
            "{} does not balance: {entry_debit} against {entry_credit}",
            entry["reference"].as_str().unwrap_or("?")
        );
        debit += entry_debit;
        credit += entry_credit;
    }
    assert_eq!(
        debit,
        cents(doc["journal_totals"]["debit"].as_str().expect("total"))
    );
    assert_eq!(
        credit,
        cents(doc["journal_totals"]["credit"].as_str().expect("total"))
    );
}

/// The journals the golden report names must come out of the file with the same
/// dates and references. The fixture cache is not in the repo, so a missing
/// file reports that nothing was checked instead of passing quietly.
#[test]
fn the_fixture_journals_match_the_golden_report() {
    let home = std::env::var("HOME").expect("HOME");
    let ptb = std::path::PathBuf::from(&home).join(".cache/figtree-ptb-local/synth-parity.ptb");
    if !ptb.is_file() {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    }
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/compat/expected.json"
    ))
    .expect("expected.json");
    let doc: Value = serde_json::from_str(&raw).expect("json");
    let expected = doc["journals"].as_array().expect("journals");

    let backup = figtree_ptb::Ptb::open(&ptb).expect("fixture opens");
    let journals = backup.journals().expect("journals decode");
    let mut wrong = Vec::new();
    for journal in expected {
        let date = journal["date"].as_str().expect("date");
        let reference = journal["reference"].as_str().expect("reference");
        match journals
            .iter()
            .find(|j| j.reference == reference && j.date == date)
        {
            Some(_) => {}
            None => wrong.push(format!(
                "{reference} on {date} not decoded; the file gave {:?}",
                journals
                    .iter()
                    .map(|j| format!("{} {}", j.reference, j.date))
                    .collect::<Vec<_>>()
            )),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");

    // The rows carry a description but no account and no figure; the golden
    // report's first line for each entry must still be there.
    for journal in expected {
        let reference = journal["reference"].as_str().expect("reference");
        let description = journal["description"].as_str().expect("description");
        let decoded = journals
            .iter()
            .find(|j| j.reference == reference)
            .expect("header decoded");
        // The report joins an entry's row descriptions with a semicolon, so a
        // row is checked against the golden text rather than for equality.
        assert!(
            decoded
                .lines
                .iter()
                .any(|line| description.contains(line.as_str())),
            "{reference} rows are {:?}, expected to explain {description:?}",
            decoded.lines
        );
    }
}

/// The older fixture used to be refused because its money could not be read.
/// It can now, so it is a readable company and its entries must balance.
#[test]
fn the_older_fixture_reads_and_balances() {
    let home = std::env::var("HOME").expect("HOME");
    let ptb = std::path::PathBuf::from(&home).join(".cache/figtree-ptb-local/synth-parity.ptb");
    if !ptb.is_file() {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    }
    let backup = figtree_ptb::Ptb::open(&ptb).expect("fixture opens");
    let company = backup.read_company().expect("every entry carries a figure");
    assert!(!company.journals.is_empty(), "the file holds journals");
    for journal in &company.journals {
        let (debit, credit) = journal.totals();
        if !journal.rows.is_empty() {
            assert_eq!(debit, credit, "{} does not balance", journal.reference);
        }
    }
}

/// A file whose every row lacks an amount entry is refused with nothing read:
/// the money is absent by construction, not a figure this build missed.
#[test]
fn a_file_with_no_figure_anywhere_is_refused() {
    let dir = std::env::temp_dir().join(format!("figtree-ptb-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("NoFigures.ptb");
    let file = std::fs::File::create(&path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::SimpleFileOptions = Default::default();
    // One chart account, so the file is not refused for an empty chart.
    zip.start_file("CHART.DAT", options).unwrap();
    std::io::Write::write_all(
        &mut zip,
        &table(&[(
            vec![b'1', b'0', b'0', b'0'],
            vec![(0x000e, b"Cash".to_vec())],
        )]),
    )
    .unwrap();
    // One header naming a journal and one row with no amount entry at all.
    zip.start_file("JRNLHDR.DAT", options).unwrap();
    let mut header_key = vec![0u8; 36];
    header_key[15..19].copy_from_slice(&[0x05, 0x0c, 0xea, 0x07]);
    header_key[35] = 1;
    std::io::Write::write_all(
        &mut zip,
        &table(&[(header_key, vec![(0x002d, b"\x0fGJ1".to_vec())])]),
    )
    .unwrap();
    zip.start_file("JRNLROW.DAT", options).unwrap();
    std::io::Write::write_all(
        &mut zip,
        &table(&[(
            vec![0x01, 0x00, 0x00, 0x00, 0x01],
            vec![
                (0x0016, vec![0x0f]),
                (0x000b, b"\x0f\x00\x00Capital".to_vec()),
            ],
        )]),
    )
    .unwrap();
    zip.finish().unwrap();

    let backup = figtree_ptb::Ptb::open(&path).expect("opens");
    match backup.read_company() {
        Err(figtree_ptb::PtbError::NoFigures) => {}
        other => panic!("expected a refusal, got {other:?}"),
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// One record as the file frames it: its key and then its entries.
type Built = (Vec<u8>, Vec<(u16, Vec<u8>)>);

/// A one-page `.DAT` holding the given records, written the way the reference
/// frames them: file header page, then a record page with its slot table.
fn table(records: &[Built]) -> Vec<u8> {
    let page_size = 512usize;
    let mut file = vec![0u8; page_size * 2];
    file[0..2].copy_from_slice(b"FC");
    file[42] = (page_size & 0xff) as u8;
    file[43] = (page_size >> 8) as u8;
    let base = page_size;
    file[base + 4..base + 6].copy_from_slice(&0x0056u16.to_le_bytes());
    let table_end = page_size - 2 * records.len();
    let mut at = base + 16;
    for (i, (key, fields)) in records.iter().enumerate() {
        let start = at;
        file[at..at + 2].copy_from_slice(&(i as u16 + 1).to_le_bytes());
        file[at + 2..at + 4].copy_from_slice(&0u16.to_le_bytes());
        file[at + 4..at + 6].copy_from_slice(&0u16.to_le_bytes());
        file[at + 6..at + 8].copy_from_slice(&(key.len() as u16).to_le_bytes());
        at += 8;
        file[at..at + key.len()].copy_from_slice(key);
        at += key.len();
        for (tag, value) in fields {
            file[at..at + 2].copy_from_slice(&tag.to_le_bytes());
            file[at + 2] = 0;
            file[at + 3..at + 5].copy_from_slice(&(value.len() as u16).to_le_bytes());
            at += 5;
            file[at..at + value.len()].copy_from_slice(value);
            at += value.len();
        }
        let slot = base + table_end + 2 * i;
        file[slot..slot + 2].copy_from_slice(&((start - base) as u16).to_le_bytes());
    }
    file[base + 14..base + 16].copy_from_slice(&(records.len() as u16).to_le_bytes());
    let free_word = base + table_end;
    file[free_word - 2..free_word].copy_from_slice(&((at - base) as u16).to_le_bytes());
    file
}
