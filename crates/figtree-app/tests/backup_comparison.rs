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
    // 5000 1100.00, 4000 2250.00 of income and 3920 5000.00 of capital.
    assert_eq!(find("1010")["debit"], "5000.00");
    assert_eq!(find("1010")["credit"], "2000.00");
    assert_eq!(find("1500")["debit"], "2000.00");
    assert_eq!(find("5000")["debit"], "1100.00");
    assert_eq!(find("4000")["credit"], "2250.00");
    assert_eq!(find("4000")["normal_balance"], "credit");
    assert_eq!(find("3920")["credit"], "5000.00");

    // The two sides do not meet yet, and by exactly the money that sits on
    // invoice, bill and receipt rows: 1100.00 of one-sided debits against
    // 1000.00 of one-sided credits. The gap is reported, never filled in.
    assert_eq!(sheet["journal_totals"]["debit"], "9350.00");
    assert_eq!(sheet["journal_totals"]["credit"], "9250.00");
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
