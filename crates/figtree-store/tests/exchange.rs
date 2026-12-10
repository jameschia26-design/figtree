//! The exchange document: a company out, into JSON, and back in unchanged.
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{Party, Terms};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::exchange::{Exchange, ExchangeParty};
use figtree_store::{CompanyDb, PartyKind, PartyRecord};
use uuid::Uuid;

fn company(name: &str) -> CompanyDb {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        name,
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    db
}

fn filled() -> CompanyDb {
    let mut db = company("Synthetic Exchange Co");
    for (n, d, k) in [
        ("1000", "Cash", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("4000", "Sales", AccountType::Income),
    ] {
        db.add_account(&Chart::new_account(n, d, k)).unwrap();
    }
    db.save_journal(&JournalEntry {
        id: Uuid::new_v4(),
        date: "2026-12-20".into(),
        period: Period::new(2026, 12),
        reference: "EX1".into(),
        description: "synthetic sale".into(),
        reversing: false,
        rows: vec![
            JournalRow::debit("1100", "sale", Cents::from_cents(432_109)),
            JournalRow::credit("4000", "sale", Cents::from_cents(432_109)),
        ],
        posted: true,
    })
    .unwrap();
    db.save_party(&PartyRecord {
        party: Party::new("Synthetic Customer", Terms::net(30)),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: true,
    })
    .unwrap();
    db
}

#[test]
fn a_company_survives_the_round_trip_unchanged() {
    let source = filled();
    let written = Exchange::read(&source).unwrap();
    let json = written.to_json().unwrap();

    let mut target = company("Synthetic Exchange Co");
    Exchange::from_json(&json)
        .unwrap()
        .write(&mut target)
        .unwrap();

    let back = Exchange::read(&target).unwrap();
    assert_eq!(back.accounts, written.accounts);
    assert_eq!(back.journals, written.journals);
    assert_eq!(back.parties, written.parties);
    assert_eq!(back.checksums, written.checksums);
    // And the document is stable, so a second trip changes nothing on disk.
    assert_eq!(back.to_json().unwrap(), json);
}

#[test]
fn the_comparison_sheet_totals_each_account_to_the_cent() {
    let document = Exchange::read(&filled()).unwrap();
    let sheet = document.comparison();
    let accounts = sheet["accounts"].as_array().expect("accounts");
    let find = |number: &str| {
        accounts
            .iter()
            .find(|a| a["number"] == number)
            .unwrap_or_else(|| panic!("account {number} missing"))
    };
    // The synthetic sale: 4321.09 into receivables, out of sales.
    assert_eq!(find("1100")["debit"], "4321.09");
    assert_eq!(find("1100")["credit"], "0.00");
    assert_eq!(find("1100")["normal_balance"], "debit");
    assert_eq!(find("4000")["credit"], "4321.09");
    assert_eq!(find("4000")["normal_balance"], "credit");
    // An account the journals never touch still appears, at nothing.
    assert_eq!(find("1000")["debit"], "0.00");
    assert_eq!(find("1000")["credit"], "0.00");
    assert_eq!(sheet["journal_totals"]["debit"], "4321.09");
    assert_eq!(sheet["journal_totals"]["credit"], "4321.09");
}

#[test]
fn the_comparison_sheet_is_the_shape_the_harness_reads() {
    let document = Exchange::read(&filled()).unwrap();
    let sheet: serde_json::Value =
        serde_json::from_str(&document.to_comparison_json().unwrap()).unwrap();
    let entry = &sheet["journals"][0];
    assert_eq!(entry["reference"], "EX1");
    let line = &entry["lines"][0];
    for key in ["account", "debit", "credit"] {
        assert!(line.get(key).is_some(), "the harness reads {key}");
    }
}

#[test]
fn a_document_that_does_not_balance_is_refused_before_anything_is_written() {
    let mut document = Exchange::read(&filled()).unwrap();
    // Empty checksums so the balance check is the one under test.
    document.checksums.clear();
    document.journals[0].rows[0].debit = Cents::from_cents(432_110);

    let mut target = company("Synthetic Exchange Co");
    let error = document.write(&mut target).unwrap_err();
    assert!(error.to_string().contains("does not balance"), "{error}");
    assert!(target.chart().unwrap().accounts().is_empty());
    assert!(target.journals().unwrap().is_empty());
}

#[test]
fn a_tampered_table_does_not_match_its_checksum() {
    let mut document = Exchange::read(&filled()).unwrap();
    document.accounts[0].description = "Cash on Hand".into();
    let error = Exchange::from_json(&document.to_json().unwrap()).unwrap_err();
    assert!(error.to_string().contains("checksum"), "{error}");
}

#[test]
fn a_format_this_build_does_not_know_is_refused() {
    let mut document = Exchange::read(&filled()).unwrap();
    document.format = 99;
    let error = Exchange::from_json(&document.to_json().unwrap()).unwrap_err();
    assert!(error.to_string().contains("format"), "{error}");
}

#[test]
fn an_unknown_party_kind_is_named_not_guessed() {
    let mut document = Exchange::read(&filled()).unwrap();
    document.parties = vec![ExchangeParty {
        kind: "employee".into(),
        name: "Synthetic".into(),
        net_days: 30,
        discount_days: 0,
        discount_percent: 0,
        inactive: false,
        terms_known: true,
    }];
    document.checksums.remove("parties");
    let mut target = company("Synthetic Exchange Co");
    let error = document.write(&mut target).unwrap_err();
    assert!(error.to_string().contains("employee"), "{error}");
}
