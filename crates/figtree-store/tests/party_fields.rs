//! Every field typed in a maintain window survives a save and reload.
use figtree_core::arap::{Party, Terms};
use figtree_store::subledger::{PartyKind, PartyRecord};
use figtree_store::CompanyDb;
use std::collections::BTreeMap;

#[test]
fn typed_fields_come_back_after_a_reload() {
    let dir = std::env::temp_dir().join(format!("figtree-fields-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("company.db");
    let mut db = CompanyDb::open(&path).unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    let record = PartyRecord {
        party: Party::new("Synthetic Buyer", Terms::net(30)),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: true,
    };
    let id = record.party.id;
    db.save_party(&record).unwrap();
    let mut fields = BTreeMap::new();
    fields.insert(
        "Bill to contact:".to_string(),
        "Synthetic Buyer".to_string(),
    );
    fields.insert("Telephone 1:".to_string(), "555-0100".to_string());
    fields.insert("Customer type:".to_string(), String::new());
    db.save_party_fields(id, &fields).unwrap();
    drop(db);

    let db = CompanyDb::open(&path).unwrap();
    let stored = db.party_fields(id).unwrap();
    assert_eq!(stored.len(), 2, "blank fields are not stored");
    assert_eq!(stored["Telephone 1:"], "555-0100");
    drop(db);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn saving_again_replaces_the_previous_fields() {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    let record = PartyRecord {
        party: Party::new("Synthetic Vendor", Terms::net(30)),
        kind: PartyKind::Vendor,
        inactive: false,
        terms_known: true,
    };
    let id = record.party.id;
    db.save_party(&record).unwrap();
    let mut first = BTreeMap::new();
    first.insert("Contact:".to_string(), "First".to_string());
    db.save_party_fields(id, &first).unwrap();
    let mut second = BTreeMap::new();
    second.insert("Contact:".to_string(), "Second".to_string());
    db.save_party_fields(id, &second).unwrap();
    let stored = db.party_fields(id).unwrap();
    assert_eq!(stored["Contact:"], "Second");
    assert_eq!(stored.len(), 1);
}

/// A company file whose database refuses the write `trigger` names.
fn company_refusing(trigger: &str) -> (std::path::PathBuf, CompanyDb) {
    let dir = std::env::temp_dir().join(format!("figtree-refuse-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("company.db");
    let mut db = CompanyDb::open(&path).unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(trigger)
        .unwrap();
    (dir, db)
}

fn customer(name: &str) -> PartyRecord {
    PartyRecord {
        party: Party::new(name, Terms::net(30)),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: true,
    }
}

#[test]
fn a_failed_field_leaves_neither_the_party_nor_its_fields_changed() {
    let (dir, mut db) = company_refusing(
        "CREATE TRIGGER refuse_field BEFORE INSERT ON party_field WHEN NEW.value = 'REFUSED'
         BEGIN SELECT RAISE(ABORT, 'forced field failure'); END;",
    );
    let stored = customer("Synthetic Buyer");
    let id = stored.party.id;
    let good = BTreeMap::from([("Customer ID".to_string(), "SYN-1".to_string())]);
    db.save_party_with_fields(&stored, &good).unwrap();
    assert_eq!(db.party(id).unwrap(), stored);
    assert_eq!(db.party_fields(id).unwrap(), good);

    let before = (db.audit_count().unwrap(), db.change_count().unwrap());
    let mut renamed = stored.clone();
    renamed.party.name = "Renamed".into();
    renamed.inactive = true;
    // The ID sorts first, so one field is written before the refusal.
    let bad = BTreeMap::from([
        ("Customer ID".to_string(), "SYN-2".to_string()),
        ("Telephone 1:".to_string(), "REFUSED".to_string()),
    ]);
    for record in [&renamed, &customer("Brand New")] {
        let error = db.save_party_with_fields(record, &bad).unwrap_err();
        assert!(error.to_string().contains("forced field failure"));
        assert_eq!(db.parties().unwrap(), std::slice::from_ref(&stored));
        assert_eq!(db.party_fields(id).unwrap(), good);
        assert_eq!(
            (db.audit_count().unwrap(), db.change_count().unwrap()),
            before
        );
    }
    drop(db);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_failed_party_leaves_none_of_the_batch() {
    let (dir, mut db) = company_refusing(
        "CREATE TRIGGER refuse_party BEFORE INSERT ON party WHEN NEW.name = 'REFUSED'
         BEGIN SELECT RAISE(ABORT, 'forced party failure'); END;",
    );
    let before = (db.audit_count().unwrap(), db.change_count().unwrap());
    let error = db
        .save_parties(&[customer("Synthetic Buyer"), customer("REFUSED")])
        .unwrap_err();
    assert!(error.to_string().contains("forced party failure"));
    assert!(db.parties().unwrap().is_empty());
    assert_eq!(
        (db.audit_count().unwrap(), db.change_count().unwrap()),
        before
    );
    drop(db);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn terms_this_build_has_not_read_survive_a_round_trip_as_unknown() {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    let record = PartyRecord {
        party: Party::new("Restored Buyer", Terms::net(0)),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: false,
    };
    db.save_party(&record).unwrap();
    let read_back = db.parties().unwrap();
    assert_eq!(read_back.len(), 1);
    assert!(
        !read_back[0].terms_known,
        "a party whose terms came from nowhere must not claim terms"
    );
    assert_eq!(read_back[0].party.terms.net_days, 0);

    // A party written by the app itself does know its terms.
    let known = PartyRecord {
        party: Party::new("Typed Buyer", Terms::net(30)),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: true,
    };
    db.save_party(&known).unwrap();
    let read_back = db.parties().unwrap();
    let typed = read_back
        .iter()
        .find(|p| p.party.name == "Typed Buyer")
        .expect("the typed party");
    assert!(typed.terms_known);
    assert_eq!(typed.party.terms.net_days, 30);
}
