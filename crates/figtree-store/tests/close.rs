//! Year-end close through the company file: one transaction, audit trail kept.
use figtree_core::account::{AccountType, Chart};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{FiscalYear, Period, PeriodSettings};
use figtree_store::CompanyDb;
use uuid::Uuid;

fn company() -> CompanyDb {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "Synthetic Close Co",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    for (n, d, k) in [
        ("1000", "Cash", AccountType::Cash),
        ("4000", "Sales", AccountType::Income),
        ("6000", "Rent", AccountType::Expenses),
        (
            "8100",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
    ] {
        db.add_account(&Chart::new_account(n, d, k)).unwrap();
    }
    db
}

fn entry(rows: Vec<JournalRow>) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: "12/20/26".into(),
        period: Period::new(2026, 12),
        reference: "J1".into(),
        description: "synthetic".into(),
        reversing: false,
        rows,
        posted: true,
    }
}

#[test]
fn close_posts_the_closing_entry_and_moves_to_the_new_year() {
    let mut db = company();
    db.save_journal(&entry(vec![
        JournalRow::debit("1000", "sale", Cents::from_cents(50_000)),
        JournalRow::credit("4000", "sale", Cents::from_cents(50_000)),
        JournalRow::debit("6000", "rent", Cents::from_cents(20_000)),
        JournalRow::credit("1000", "rent", Cents::from_cents(20_000)),
    ]))
    .unwrap();
    let audit_before = db.audit_count().unwrap();
    let closing = db.close_year(FiscalYear(2026)).unwrap();
    assert!(closing.is_some());
    assert!(db.audit_count().unwrap() > audit_before);

    let entries = db.journals().unwrap();
    let net = |number: &str| -> i64 {
        entries
            .iter()
            .flat_map(|e| e.rows.iter())
            .filter(|r| r.account == number)
            .map(|r| r.debit.cents() - r.credit.cents())
            .sum()
    };
    assert_eq!(net("4000"), 0);
    assert_eq!(net("6000"), 0);
    // 500 income - 200 expense = 300 credit to retained earnings.
    assert_eq!(net("8100"), -30_000);

    let info = db.info().unwrap();
    assert_eq!((info.current_year, info.current_month), (2027, 1));
}

#[test]
fn a_year_with_nothing_to_close_still_moves_the_period() {
    let mut db = company();
    assert_eq!(db.close_year(FiscalYear(2026)).unwrap(), None);
    let info = db.info().unwrap();
    assert_eq!((info.current_year, info.current_month), (2027, 1));
    assert!(db.journals().unwrap().is_empty());
}

#[test]
fn close_is_refused_without_a_retained_earnings_account() {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "No RE Co",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    db.add_account(&Chart::new_account("4000", "Sales", AccountType::Income))
        .unwrap();
    db.save_journal(&entry(vec![
        JournalRow::debit("1000", "sale", Cents::from_cents(100)),
        JournalRow::credit("4000", "sale", Cents::from_cents(100)),
    ]))
    .unwrap();
    assert!(db.close_year(FiscalYear(2026)).is_err());
    // Nothing was written and the period did not move.
    assert_eq!(db.journals().unwrap().len(), 1);
    assert_eq!(db.info().unwrap().current_year, 2026);
}

#[test]
fn purging_removes_only_the_closed_years() {
    use figtree_core::arap::Date;
    use figtree_core::period::{FiscalYear, Period, PeriodSettings};
    let mut db = figtree_store::CompanyDb::open_memory().expect("company");
    db.create_company(
        "SYNTHETIC",
        &PeriodSettings::new(1, Period::new(2025, 12)),
        true,
        true,
    )
    .expect("create");
    for (date, reference) in [("12/31/25", "PURGE-OLD"), ("1/2/26", "PURGE-NEW")] {
        let day = Date::parse(date).expect("date");
        db.save_journal(&JournalEntry {
            id: Uuid::new_v4(),
            date: date.to_string(),
            period: Period::new(day.year, day.month),
            reference: reference.to_string(),
            description: "purge test".to_string(),
            reversing: false,
            rows: vec![
                JournalRow::debit("1000", "cash", Cents::from_cents(100)),
                JournalRow::credit("4000", "sales", Cents::from_cents(100)),
            ],
            posted: true,
        })
        .expect("journal");
    }
    assert_eq!(db.journals().expect("journals").len(), 2);
    let purged = db.purge_before(FiscalYear(2026)).expect("purge");
    assert_eq!(purged, 1);
    let left = db.journals().expect("journals");
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].reference, "PURGE-NEW");
}
