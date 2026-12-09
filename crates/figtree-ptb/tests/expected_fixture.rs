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
