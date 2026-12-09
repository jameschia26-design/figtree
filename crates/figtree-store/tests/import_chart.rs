//! A backup's chart is written whole, or not at all.
use figtree_store::CompanyDb;

fn company() -> CompanyDb {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    db
}

fn accounts(db: &CompanyDb) -> Vec<(String, String)> {
    db.chart()
        .unwrap()
        .accounts()
        .iter()
        .map(|a| (a.number.clone(), a.description.clone()))
        .collect()
}

#[test]
fn a_chart_is_written_in_one_go_with_an_audit_row_each() {
    let mut db = company();
    let chart = vec![
        ("1010".to_string(), "Cash on Hand".to_string(), 0u16),
        ("1100".to_string(), "Accounts Receivable".to_string(), 1),
        ("1500".to_string(), "Property and Equipment".to_string(), 5),
    ];
    assert_eq!(db.import_chart(&chart).unwrap(), 3);
    assert_eq!(accounts(&db).len(), 3);
    let audited = db
        .audit_rows()
        .unwrap()
        .iter()
        .filter(|r| r.subject == "account")
        .count();
    assert_eq!(audited, 3, "every account carries its own audit row");
}

#[test]
fn a_type_number_with_no_proven_meaning_writes_nothing() {
    let mut db = company();
    let chart = vec![
        ("1010".to_string(), "Cash on Hand".to_string(), 0u16),
        ("1999".to_string(), "Mystery".to_string(), 9),
    ];
    assert!(db.import_chart(&chart).is_err());
    assert!(
        accounts(&db).is_empty(),
        "a refused import leaves no half chart behind"
    );
}
