//! What a backup says, in the shape the compatibility harness compares.
//!
//! The fixture lives in the local cache because it is not ours to publish, so
//! the test reports that it checked nothing when the file is absent rather than
//! pretending to pass.
use figtree_app::restore::backup_comparison;

fn cached(name: &str) -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let path = std::path::PathBuf::from(home)
        .join(".cache/figtree-ptb-local")
        .join(name);
    path.is_file().then_some(path)
}

#[test]
fn the_sheet_shows_the_trial_balance_the_reference_prints() {
    let Some(path) = cached("SYNTH4.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let sheet = backup_comparison(&path).expect("reads");
    let accounts = sheet["accounts"].as_array().expect("accounts");
    let find = |number: &str| {
        accounts
            .iter()
            .find(|a| a["number"] == number)
            .unwrap_or_else(|| panic!("account {number} missing"))
    };
    // What the reference prints for this company and what the file says, side
    // by side: 1010 holds 3000.00 (5000.00 in, 2000.00 out), 1500 2000.00,
    // 5000 1100.00 of cost, 4000 2250.00 of income and 3920 5000.00 of capital.
    assert_eq!(find("1010")["debit"], "5000.00");
    assert_eq!(find("1010")["credit"], "2000.00");
    assert_eq!(find("1500")["debit"], "2000.00");
    assert_eq!(find("5000")["debit"], "1100.00");
    assert_eq!(find("4000")["credit"], "2250.00");
    assert_eq!(find("4000")["normal_balance"], "credit");
    assert_eq!(find("3920")["credit"], "5000.00");

    // A bill of 500.00 and the payment that cleared it both name their two
    // accounts, so the payable carries a debit and a credit and no balance.
    assert_eq!(find("2000")["debit"], "500.00");
    assert_eq!(find("2000")["credit"], "500.00");

    // The invoice's receivable sits on a five-byte subledger row whose figure
    // the reference trimmed to one byte, and both sides still meet.
    assert_eq!(find("1100")["debit"], "2250.00");
    assert_eq!(find("1020")["credit"], "1100.00");
    assert_eq!(sheet["journal_totals"]["debit"], "10850.00");
    assert_eq!(
        sheet["journal_totals"]["debit"],
        sheet["journal_totals"]["credit"]
    );
}

#[test]
fn every_row_the_sheet_lists_names_its_account() {
    let Some(path) = cached("SYNTH4.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let sheet = backup_comparison(&path).expect("reads");
    assert_eq!(sheet["rows_without_account"], 0);
    for entry in sheet["journals"].as_array().expect("journals") {
        for line in entry["lines"].as_array().expect("lines") {
            let account = line["account"].as_str().expect("account");
            assert_eq!(account.len(), 4, "{account} is not an account number");
        }
    }
}

#[test]
fn the_sheet_agrees_with_the_trial_balance_the_reference_prints() {
    let Some(path) = cached("SYNTH8.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/compat/expected.json"
    ))
    .expect("expected.json");
    let doc: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let sheet = backup_comparison(&path).expect("reads");
    let cents = |text: &str| -> f64 { text.parse().expect("number") };
    for account in doc["accounts"].as_array().expect("accounts") {
        let number = account["number"].as_str().expect("number");
        let printed = cents(account["debit"].as_str().expect("debit"))
            - cents(account["credit"].as_str().expect("credit"));
        let row = sheet["accounts"]
            .as_array()
            .expect("accounts")
            .iter()
            .find(|a| a["number"] == number)
            .unwrap_or_else(|| panic!("account {number} missing"));
        let net = cents(row["debit"].as_str().expect("debit"))
            - cents(row["credit"].as_str().expect("credit"));
        assert!(
            (net - printed).abs() < 0.005,
            "account {number} reads {net} but the reference prints {printed}"
        );
    }
    // Both sides of the printed table meet, so the sheet must as well.
    assert_eq!(
        sheet["journal_totals"]["debit"],
        sheet["journal_totals"]["credit"]
    );
    assert_eq!(sheet["journal_totals"]["debit"], "17380.95");
}
