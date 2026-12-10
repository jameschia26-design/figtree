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

/// This fixture cannot become a company: the journals name three entries whose
/// money is not in the file, so the import must refuse instead of opening a
/// company full of zeroes.
#[test]
fn the_fixture_is_refused_because_its_journals_carry_no_money() {
    let home = std::env::var("HOME").expect("HOME");
    let ptb = std::path::PathBuf::from(&home).join(".cache/figtree-ptb-local/synth-parity.ptb");
    if !ptb.is_file() {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    }
    let backup = figtree_ptb::Ptb::open(&ptb).expect("fixture opens");
    match backup.read_company() {
        Err(figtree_ptb::PtbError::MissingAmounts(_)) => {}
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// The decoder must land on the printed balances, not merely on a set of
/// figures that happen to add up.
#[test]
fn the_decoded_rows_reproduce_each_printed_balance() {
    let path = std::path::PathBuf::from(std::env::var("HOME").expect("HOME"))
        .join(".cache/figtree-ptb-local/SYNTH8.ptb");
    if !path.is_file() {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    }
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/compat/expected.json"
    ))
    .expect("expected.json");
    let doc: Value = serde_json::from_str(&raw).expect("json");

    let backup = figtree_ptb::Ptb::open(&path).expect("opens");
    let mut net: std::collections::BTreeMap<String, i64> = Default::default();
    for row in backup.journal_rows().expect("rows") {
        let account = row.account.expect("every row names its account");
        let signed = if row.credit { -row.cents } else { row.cents };
        *net.entry(account).or_default() += signed;
    }
    for account in doc["accounts"].as_array().expect("accounts") {
        let number = account["number"].as_str().expect("number");
        let printed = cents(account["debit"].as_str().expect("debit"))
            - cents(account["credit"].as_str().expect("credit"));
        let decoded = net.get(number).copied().unwrap_or(0);
        assert_eq!(decoded, printed, "account {number}");
    }
}
