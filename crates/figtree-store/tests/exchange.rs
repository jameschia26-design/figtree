//! The exchange document: a company out, into JSON, and back in unchanged.
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{Party, Terms};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::exchange::{Exchange, ExchangeParty};
use figtree_store::{CompanyDb, PartyKind, PartyRecord, StoreError};
use std::hash::{Hash, Hasher};
use std::process::Command;
use uuid::Uuid;

/// The format's checksum, restated here so a test can edit a document and still
/// hand over a correctly checksummed one.
fn json_checksum(json: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    json.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn seal(document: &mut Exchange) {
    let tables = [
        ("accounts", serde_json::to_string(&document.accounts)),
        ("journals", serde_json::to_string(&document.journals)),
        ("parties", serde_json::to_string(&document.parties)),
    ];
    for (table, json) in tables {
        document
            .checksums
            .insert(table.into(), json_checksum(&json.unwrap()));
    }
}

/// A format-1 file from before `terms_known`. The checksums are literals worked
/// out apart from this crate, so a change to the reader cannot move them.
const FROZEN_V1: &str = r#"{
  "format": 1,
  "company": "Synthetic Frozen Co",
  "accounts": [],
  "journals": [],
  "parties": [
    {"kind":"customer","name":"Synthetic Customer","net_days":30,"discount_days":10,"discount_percent":2,"inactive":false},
    {"kind":"vendor","name":"Synthetic Vendor","net_days":15,"discount_days":0,"discount_percent":0,"inactive":true}
  ],
  "checksums": {
    "accounts": "7904dd65836c8ff4",
    "journals": "7904dd65836c8ff4",
    "parties": "bc5ce5bdc392a9e8"
  }
}"#;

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
    document.journals[0].rows[0].debit = Cents::from_cents(432_110);
    // Checksums are valid, so the balance check is the one under test.
    seal(&mut document);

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
    assert!(!document.accounts.is_empty());
    assert!(!document.journals.is_empty());
    document.parties = vec![ExchangeParty {
        kind: "employee".into(),
        name: "Synthetic".into(),
        net_days: 30,
        discount_days: 0,
        discount_percent: 0,
        inactive: false,
        terms_known: true,
    }];
    seal(&mut document);
    let mut target = company("Synthetic Exchange Co");
    let audit_before = target.audit_count().unwrap();
    let change_before = target.change_count().unwrap();
    let error = document.write(&mut target).unwrap_err();
    assert!(error.to_string().contains("employee"), "{error}");
    assert!(target.chart().unwrap().accounts().is_empty());
    assert!(target.journals().unwrap().is_empty());
    assert!(target.parties().unwrap().is_empty());
    assert_eq!(target.audit_count().unwrap(), audit_before);
    assert_eq!(target.change_count().unwrap(), change_before);
}

#[test]
fn a_duplicate_journal_id_fails_late_and_a_corrected_retry_succeeds() {
    let mut document = Exchange::read(&filled()).unwrap();
    let duplicate = document.journals[0].clone();
    document.journals.push(duplicate);
    seal(&mut document);
    let mut target = company("Synthetic Exchange Co");
    let audit_before = target.audit_count().unwrap();
    let change_before = target.change_count().unwrap();
    let error = document.write(&mut target).unwrap_err();
    assert!(matches!(error, StoreError::Sql(_)), "{error}");
    assert!(target.chart().unwrap().accounts().is_empty());
    assert!(target.journals().unwrap().is_empty());
    assert!(target.parties().unwrap().is_empty());
    assert_eq!(target.audit_count().unwrap(), audit_before);
    assert_eq!(target.change_count().unwrap(), change_before);

    document.journals.pop();
    seal(&mut document);
    document.write(&mut target).unwrap();
    assert_eq!(
        target.chart().unwrap().accounts().len(),
        document.accounts.len()
    );
    assert_eq!(target.journals().unwrap().len(), 1);
    assert_eq!(target.parties().unwrap().len(), 1);
}

#[test]
fn a_frozen_pre_terms_known_v1_fixture_opens_and_writes_as_known() {
    let opened = Exchange::from_json(FROZEN_V1).unwrap();
    assert_eq!(opened.parties.len(), 2);
    assert!(opened.parties.iter().all(|party| party.terms_known));

    let mut target = company("Synthetic Frozen Co");
    opened.write(&mut target).unwrap();
    let stored = target.parties().unwrap();
    assert_eq!(stored.len(), 2);
    assert!(stored.iter().all(|record| record.terms_known));
    let customer = stored
        .iter()
        .find(|record| record.party.name == "Synthetic Customer")
        .expect("customer");
    assert_eq!(customer.party.terms, Terms::with_discount(10, 2, 30));

    let tampered = FROZEN_V1.replace("\"net_days\":15", "\"net_days\":16");
    let error = Exchange::from_json(&tampered).unwrap_err();
    assert!(error.to_string().contains("checksum"), "{error}");

    // Serializing again uses the current shape and checksum, which reopens.
    let rewritten = opened.to_json().unwrap();
    assert!(rewritten.contains("\"terms_known\": true"));
    let again = Exchange::from_json(&rewritten).unwrap();
    assert_eq!(again, opened);
}

#[test]
fn current_terms_known_true_and_false_round_trip() {
    let mut source = filled();
    source
        .save_party(&PartyRecord {
            party: Party::new("Restored Vendor", Terms::net(0)),
            kind: PartyKind::Vendor,
            inactive: false,
            terms_known: false,
        })
        .unwrap();
    let written = Exchange::read(&source).unwrap();
    assert!(written
        .parties
        .iter()
        .any(|party| !party.terms_known && party.name == "Restored Vendor"));
    let json = written.to_json().unwrap();
    let mut target = company("Synthetic Exchange Co");
    Exchange::from_json(&json)
        .unwrap()
        .write(&mut target)
        .unwrap();
    let back = Exchange::read(&target).unwrap();
    assert_eq!(back.parties, written.parties);
    let stored = target.parties().unwrap();
    let restored = stored
        .iter()
        .find(|record| record.party.name == "Restored Vendor")
        .expect("restored vendor");
    assert!(!restored.terms_known);
    assert!(stored
        .iter()
        .any(|record| record.party.name == "Synthetic Customer" && record.terms_known));
}

#[test]
fn tampering_missing_checksums_unknown_tables_and_mixed_shapes_are_refused() {
    let document = Exchange::read(&filled()).unwrap();

    let mut missing = document.clone();
    missing.checksums.remove("accounts");
    let error = Exchange::from_json(&missing.to_json().unwrap()).unwrap_err();
    assert!(error.to_string().contains("checksum"), "{error}");

    let mut unknown = document.clone();
    unknown
        .checksums
        .insert("warehouses".into(), "0000000000000000".into());
    let error = Exchange::from_json(&unknown.to_json().unwrap()).unwrap_err();
    assert!(error.to_string().contains("unknown table"), "{error}");

    // Flags on every party: the older checksum is not accepted as a fallback.
    let flagged = FROZEN_V1.replace("\"inactive\":", "\"terms_known\":false,\"inactive\":");
    let error = Exchange::from_json(&flagged).unwrap_err();
    assert!(error.to_string().contains("checksum"), "{error}");

    // A flag on only one party is a shape neither writer produced.
    let mixed = FROZEN_V1.replacen("\"inactive\":", "\"terms_known\":true,\"inactive\":", 1);
    let error = Exchange::from_json(&mixed).unwrap_err();
    assert!(error.to_string().contains("mixes"), "{error}");
}

#[test]
fn the_cli_leaves_a_failed_import_retryable_at_the_same_path() {
    let dir = std::env::temp_dir().join(format!("figtree-exchange-cli-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("company.db");
    let bad = dir.join("bad.json");
    let good = dir.join("good.json");

    let mut document = Exchange::read(&filled()).unwrap();
    let duplicate = document.journals[0].clone();
    document.journals.push(duplicate);
    seal(&mut document);
    std::fs::write(&bad, document.to_json().unwrap()).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_exchange"))
        .arg("import")
        .arg(&bad)
        .arg(&db_path)
        .output()
        .expect("run exchange import");
    assert!(!status.status.success());
    assert!(db_path.is_file());
    {
        let db = CompanyDb::open(&db_path).unwrap();
        assert!(db.company_name().is_err(), "no company row survives");
        assert!(db.chart().unwrap().accounts().is_empty());
        assert!(db.journals().unwrap().is_empty());
        assert!(db.parties().unwrap().is_empty());
    }

    document.journals.pop();
    seal(&mut document);
    std::fs::write(&good, document.to_json().unwrap()).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_exchange"))
        .arg("import")
        .arg(&good)
        .arg(&db_path)
        .output()
        .expect("run exchange import");
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let db = CompanyDb::open(&db_path).unwrap();
    assert_eq!(db.company_name().unwrap(), "Synthetic Exchange Co");
    assert_eq!(
        db.chart().unwrap().accounts().len(),
        document.accounts.len()
    );
    assert_eq!(db.journals().unwrap().len(), document.journals.len());
    assert_eq!(db.parties().unwrap().len(), document.parties.len());
    drop(db);

    // Importing again into the same file refuses rather than adding a second company.
    let status = Command::new(env!("CARGO_BIN_EXE_exchange"))
        .arg("import")
        .arg(&good)
        .arg(&db_path)
        .output()
        .expect("run exchange import");
    assert!(!status.status.success());
    std::fs::remove_dir_all(&dir).ok();
}
