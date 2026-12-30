use figtree_core::arap::{ArapError, Date, Document, Party, Payment, Terms};
use figtree_core::inventory::{CostingMethod, Inventory, Item, Qty};
use figtree_core::money::Cents;
use figtree_store::subledger::PaymentRecord;
use figtree_store::{
    CompanyDb, DocumentKind, DocumentRecord, ItemMove, MoveKind, PartyKind, PartyRecord,
    StoreError, MIGRATIONS,
};
use rusqlite::Connection;
use std::collections::BTreeMap;
use uuid::Uuid;

fn money(s: &str) -> Cents {
    Cents::from_str_amount(s).unwrap()
}

fn terms() -> Terms {
    Terms::with_discount(10, 2, 30)
}

fn party_record(name: &str, kind: PartyKind) -> PartyRecord {
    let mut party = Party::new(name, terms());
    party.credit_limit = Some(money("5000.00"));
    PartyRecord {
        party,
        kind,
        inactive: false,
        terms_known: true,
    }
}

fn document_record(party: &Party, amount: &str) -> DocumentRecord {
    DocumentRecord {
        document: Document::new(
            party.id,
            Date::parse("2026-12-01").unwrap(),
            &terms(),
            money(amount),
        ),
        kind: DocumentKind::Invoice,
        terms: terms(),
        number: "B-1".into(),
    }
}

fn has_column(conn: &Connection, table: &str, column: &str) -> bool {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)",
        [table, column],
        |row| row.get(0),
    )
    .unwrap()
}

fn stored_version(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT value FROM meta WHERE key='schema_version'",
        [],
        |r| r.get::<_, String>(0),
    )
    .unwrap()
    .parse()
    .unwrap()
}

#[test]
fn v1_to_v2_migration_preserves_a_journal() {
    let path = std::env::temp_dir().join(format!("figtree-v1-{}.db", Uuid::new_v4()));
    let journal = Uuid::new_v4();
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO meta VALUES('schema_version','1');",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO journal(id,date,year,month,reference,description,reversing,posted)
             VALUES(?1,'12/05/26',2026,12,'','Synthetic v1 entry',0,1)",
            rusqlite::params![journal.to_string()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO journal_row(journal_id,line,account,description,debit,credit,job)
             VALUES(?1,0,'1000','Synthetic v1 entry',125000,0,NULL)",
            rusqlite::params![journal.to_string()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO journal_row(journal_id,line,account,description,debit,credit,job)
             VALUES(?1,1,'3000','Synthetic v1 entry',0,125000,NULL)",
            rusqlite::params![journal.to_string()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO audit(action,subject,detail) VALUES('create','journal','v1')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO change_log(entity,entity_id,op) VALUES('journal',?1,'create')",
            rusqlite::params![journal.to_string()],
        )
        .unwrap();
    }

    let mut db = CompanyDb::open(&path).unwrap();
    let journals = db.journals().unwrap();
    assert_eq!(journals.len(), 1);
    assert_eq!(journals[0].id, journal);
    assert_eq!(journals[0].rows.len(), 2);
    assert_eq!(journals[0].rows[0].debit, money("1250.00"));
    assert_eq!(db.audit_count().unwrap(), 1);
    assert_eq!(db.change_count().unwrap(), 1);

    // v2 tables exist and are usable after the in-place upgrade.
    let record = party_record("Synthetic Migrated Customer", PartyKind::Customer);
    db.save_party(&record).unwrap();
    assert_eq!(db.party(record.party.id).unwrap(), record);

    std::fs::remove_file(&path).unwrap();
}

#[test]
fn v9_company_file_upgrades_to_v11_with_payment_and_party_data_intact() {
    let path = std::env::temp_dir().join(format!("figtree-v9-{}.db", Uuid::new_v4()));
    let party_id = Uuid::new_v4();
    let payment_id = Uuid::new_v4();
    {
        let mut conn = Connection::open(&path).unwrap();
        let tx = conn.transaction().unwrap();
        for sql in &MIGRATIONS[..9] {
            tx.execute_batch(sql).unwrap();
        }
        tx.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO meta VALUES('schema_version','9');",
        )
        .unwrap();
        assert_eq!(stored_version(&tx), 9);
        assert!(has_column(&tx, "payment", "kind"));
        assert!(!has_column(&tx, "party", "terms_known"));

        tx.execute(
            "INSERT INTO party(id,name,kind,net_days,discount_days,discount_percent,credit_limit,inactive)
             VALUES(?1,'Synthetic Legacy Customer','customer',30,5,2,250000,1)",
            [party_id.to_string()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO party_field(party_id,label,value)
             VALUES(?1,'Telephone 1:','555-0199'),(?1,'Customer type:','Wholesale')",
            [party_id.to_string()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO payment(id,kind,party_id,number,date,period,amount,cash_account,memo)
             VALUES(?1,'receipt',?2,'1057','2026-12-02',12,123400,'1010','Synthetic legacy receipt')",
            [payment_id.to_string(), party_id.to_string()],
        )
        .unwrap();
        tx.commit().unwrap();
    }

    let expected_party = PartyRecord {
        party: Party {
            id: party_id,
            name: "Synthetic Legacy Customer".into(),
            terms: Terms::with_discount(5, 2, 30),
            credit_limit: Some(money("2500.00")),
            open_balance: Cents::ZERO,
        },
        kind: PartyKind::Customer,
        inactive: true,
        terms_known: true,
    };
    let expected_payments = [PaymentRecord {
        id: payment_id,
        kind: "receipt".into(),
        party: party_id,
        number: "1057".into(),
        date: "2026-12-02".into(),
        period: 12,
        amount: money("1234.00"),
        cash_account: "1010".into(),
        memo: "Synthetic legacy receipt".into(),
    }];
    let expected_fields = BTreeMap::from([
        ("Telephone 1:".into(), "555-0199".into()),
        ("Customer type:".into(), "Wholesale".into()),
    ]);

    // Check both the in-place upgrade and opening the same file again.
    for _ in 0..2 {
        let db = CompanyDb::open(&path).unwrap();
        assert_eq!(db.party(party_id).unwrap(), expected_party);
        assert_eq!(db.payments().unwrap(), expected_payments);
        assert_eq!(db.party_fields(party_id).unwrap(), expected_fields);
        drop(db);
        let conn = Connection::open(&path).unwrap();
        assert_eq!(stored_version(&conn), 11);
    }
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn fresh_company_file_is_v11_and_reopens_idempotently() {
    use figtree_core::period::{Period, PeriodSettings};

    let path = std::env::temp_dir().join(format!("figtree-v11-{}.db", Uuid::new_v4()));
    let record = party_record("Synthetic Fresh Customer", PartyKind::Customer);
    {
        let mut db = CompanyDb::open(&path).unwrap();
        db.create_company(
            "Synthetic Fresh",
            &PeriodSettings::new(1, Period::new(2026, 12)),
            true,
            true,
        )
        .unwrap();
        db.save_party(&record).unwrap();
    }
    {
        let conn = Connection::open(&path).unwrap();
        assert_eq!(stored_version(&conn), 11);
        assert!(has_column(&conn, "party", "terms_known"));
        assert!(has_column(&conn, "cash_transaction", "journal_id"));
    }

    let db = CompanyDb::open(&path).unwrap();
    assert_eq!(db.party(record.party.id).unwrap(), record);
    drop(db);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn party_round_trips_with_kind_inactive_and_terms() {
    let mut db = CompanyDb::open_memory().unwrap();
    let mut record = party_record("Synthetic Vendor", PartyKind::Vendor);
    record.inactive = true;
    db.save_party(&record).unwrap();

    let loaded = db.party(record.party.id).unwrap();
    assert_eq!(loaded, record);
    assert_eq!(loaded.party.terms, terms());
    assert_eq!(loaded.party.credit_limit, Some(money("5000.00")));
    assert_eq!(db.parties().unwrap(), vec![record]);
}

#[test]
fn over_application_leaves_the_database_unchanged() {
    let mut db = CompanyDb::open_memory().unwrap();
    let party = party_record("Synthetic Customer", PartyKind::Customer);
    db.save_party(&party).unwrap();
    let document = document_record(&party.party, "1000.00");
    db.save_document(&document).unwrap();

    let audit_before = db.audit_count().unwrap();
    let change_before = db.change_count().unwrap();

    let mut payment = Payment::new(
        party.party.id,
        Date::parse("2026-12-02").unwrap(),
        money("1000.01"),
    );
    payment.apply_to(document.document.id, money("1000.01"));
    match db.apply_payment(&payment) {
        Err(StoreError::Arap(ArapError::OverApplication { document: id, .. })) => {
            assert_eq!(id, document.document.id)
        }
        other => panic!("expected OverApplication, got {other:?}"),
    }

    assert_eq!(db.documents().unwrap(), vec![document.clone()]);
    assert_eq!(db.audit_count().unwrap(), audit_before);
    assert_eq!(db.change_count().unwrap(), change_before);

    // The rejected payment id is not stored either.
    let mut payment = Payment::new(
        party.party.id,
        Date::parse("2026-12-02").unwrap(),
        money("400.00"),
    );
    payment.apply_to(document.document.id, money("400.00"));
    db.apply_payment(&payment).unwrap();
    let loaded = &db.documents().unwrap()[0].document;
    assert_eq!(loaded.paid, money("400.00"));
}

#[test]
fn item_valuation_after_reload_equals_value_before_closing() {
    let mut db = CompanyDb::open_memory().unwrap();
    let mut item = Item::new("WIDGET", "Synthetic widget", CostingMethod::Fifo);
    item.receive("2026-12-01", Qty::from_thousandths(10_000), money("100.00"))
        .unwrap();
    item.receive("2026-12-02", Qty::from_thousandths(5_000), money("60.00"))
        .unwrap();
    item.issue("2026-12-03", Qty::from_thousandths(12_000), None)
        .unwrap();

    let mut inventory = Inventory::new();
    inventory.add(item.clone());
    let before = inventory.valuation();

    db.save_item(&item).unwrap();
    for receipt in &item.receipts {
        db.save_item_move(&ItemMove {
            item: item.id.clone(),
            date: receipt.date.clone(),
            kind: MoveKind::Receipt,
            qty: receipt.qty,
            cost: receipt.cost,
            lot: Some(receipt.lot),
        })
        .unwrap();
    }
    for issue in &item.issues {
        db.save_item_move(&ItemMove {
            item: item.id.clone(),
            date: issue.date.clone(),
            kind: MoveKind::Issue,
            qty: issue.qty,
            cost: issue.cost,
            lot: issue.lot,
        })
        .unwrap();
    }

    let reloaded = db.inventory().unwrap();
    assert_eq!(reloaded.valuation(), before);
    assert_eq!(db.item("WIDGET").unwrap(), item);
    assert_eq!(db.item_moves("WIDGET").unwrap().len(), 3);
}

#[test]
fn every_write_appends_one_audit_and_one_change_row() {
    fn counts(db: &CompanyDb) -> (i64, i64) {
        (db.audit_count().unwrap(), db.change_count().unwrap())
    }
    fn step(db: &CompanyDb, before: (i64, i64)) {
        let after = counts(db);
        assert_eq!(after.0, before.0 + 1, "audit rows");
        assert_eq!(after.1, before.1 + 1, "change_log rows");
    }

    let mut db = CompanyDb::open_memory().unwrap();
    let mut before = counts(&db);

    let party = party_record("Synthetic Customer", PartyKind::Customer);
    db.save_party(&party).unwrap();
    step(&db, before);
    before = counts(&db);

    let document = document_record(&party.party, "1000.00");
    db.save_document(&document).unwrap();
    step(&db, before);
    before = counts(&db);

    let mut payment = Payment::new(
        party.party.id,
        Date::parse("2026-12-02").unwrap(),
        money("400.00"),
    );
    payment.apply_to(document.document.id, money("400.00"));
    db.apply_payment(&payment).unwrap();
    step(&db, before);
    before = counts(&db);

    let item = Item::new("WIDGET", "Synthetic widget", CostingMethod::Fifo);
    db.save_item(&item).unwrap();
    step(&db, before);
    before = counts(&db);

    db.save_item_move(&ItemMove {
        item: item.id.clone(),
        date: "2026-12-01".into(),
        kind: MoveKind::Receipt,
        qty: Qty::from_thousandths(1_000),
        cost: money("10.00"),
        lot: Some(1),
    })
    .unwrap();
    step(&db, before);
}

#[test]
fn company_info_and_period_settings_come_back_from_the_file() {
    use figtree_core::period::{FiscalYear, Period, PeriodSettings};
    let mut db = figtree_store::CompanyDb::open_memory().unwrap();
    let periods = PeriodSettings::new(4, Period::new(2026, 7));
    db.create_company("Synthetic Trading", &periods, true, true)
        .unwrap();
    let info = db.info().unwrap();
    assert_eq!(info.name, "Synthetic Trading");
    assert_eq!(info.fiscal_start_month, 4);
    assert_eq!(info.current_year, 2026);
    assert_eq!(info.current_month, 7);
    assert!(info.accrual);
    assert!(info.realtime_posting);
    let back = db.period_settings().unwrap();
    assert_eq!(back.fiscal_start_month, 4);
    assert_eq!(back.current, Period::new(2026, 7));
    assert!(back.open_years.contains(&FiscalYear(2027)));
}

#[test]
fn posting_an_invoice_writes_the_document_and_the_journal_together() {
    use figtree_core::account::{AccountType, Chart};
    use figtree_core::arap::{Date, Document, Party, Terms};
    use figtree_core::money::Cents;
    use figtree_core::period::{Period, PeriodSettings};
    use figtree_core::posting::PostingAccounts;
    use figtree_core::sales_tax::TaxBreakdown;
    use figtree_store::subledger::{DocumentKind, DocumentRecord, PartyKind, PartyRecord};

    let mut db = figtree_store::CompanyDb::open_memory().unwrap();
    db.create_company(
        "Synthetic Invoicing",
        &PeriodSettings::new(4, Period::new(2026, 7)),
        true,
        true,
    )
    .unwrap();
    for (n, d, k) in [
        ("1010", "Bank", AccountType::Cash),
        ("1100", "Receivables", AccountType::AccountsReceivable),
        ("2100", "Payables", AccountType::AccountsPayable),
        ("2200", "GST", AccountType::OtherCurrentLiabilities),
        ("4000", "Sales", AccountType::Income),
        ("1200", "Inventory", AccountType::Inventory),
    ] {
        db.add_account(&Chart::new_account(n, d, k)).unwrap();
    }
    let accounts = PostingAccounts {
        accounts_receivable: "1100".into(),
        accounts_payable: "2100".into(),
        sales: "4000".into(),
        sales_tax: "2200".into(),
        purchases: "5000".into(),
        inventory: "1200".into(),
        cost_of_sales: "5100".into(),
        bank: "1010".into(),
        discounts: "4900".into(),
        inventory_adjustment: "5200".into(),
    };

    let customer = Party::new("Synthetic Buyer", Terms::net(30));
    db.save_party(&PartyRecord {
        party: customer.clone(),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: true,
    })
    .unwrap();

    let document = Document::new(
        customer.id,
        Date::parse("2026-08-15").unwrap(),
        &Terms::net(30),
        Cents::from_cents(100_700),
    );
    let record = DocumentRecord {
        document: document.clone(),
        number: "B-1".into(),
        kind: DocumentKind::Invoice,
        terms: Terms::net(30),
    };
    let tax = TaxBreakdown {
        taxable: Cents::from_cents(100_000),
        exempt: Cents::ZERO,
        by_jurisdiction: vec![("GST".into(), Cents::from_cents(700))],
        total: Cents::from_cents(700),
    };
    let journal = db
        .post_sales_invoice(&record, &accounts, Cents::from_cents(100_000), &tax, &[])
        .unwrap();

    // 2026-08-15 with an April fiscal start is period 5 of 2026.
    let entries = db.journals().unwrap();
    let entry = entries.iter().find(|e| e.id == journal).expect("journal");
    assert_eq!(entry.period, Period::new(2026, 5));
    assert_eq!(entry.totals().0, Cents::from_cents(100_700));
    assert_eq!(db.documents().unwrap().len(), 1);
}

#[test]
fn a_failed_posting_writes_nothing() {
    use figtree_core::account::{AccountType, Chart};
    use figtree_core::arap::{Date, Document, Party, Terms};
    use figtree_core::money::Cents;
    use figtree_core::period::{Period, PeriodSettings};
    use figtree_core::posting::PostingAccounts;
    use figtree_core::sales_tax::TaxBreakdown;
    use figtree_store::subledger::{DocumentKind, DocumentRecord};

    let mut db = figtree_store::CompanyDb::open_memory().unwrap();
    db.create_company(
        "Synthetic Failure",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    for (n, d, k) in [
        ("1100", "Receivables", AccountType::AccountsReceivable),
        ("4000", "Sales", AccountType::Income),
    ] {
        db.add_account(&Chart::new_account(n, d, k)).unwrap();
    }
    let accounts = PostingAccounts {
        accounts_receivable: "1100".into(),
        accounts_payable: "2100".into(),
        sales: "4000".into(),
        sales_tax: "2200".into(),
        purchases: "5000".into(),
        inventory: "1200".into(),
        cost_of_sales: "5100".into(),
        bank: "1010".into(),
        discounts: "4900".into(),
        inventory_adjustment: "5200".into(),
    };
    let customer = Party::new("Synthetic Buyer", Terms::net(30));
    let document = Document::new(
        customer.id,
        Date::parse("2026-12-15").unwrap(),
        &Terms::net(30),
        Cents::from_cents(0),
    );
    let record = DocumentRecord {
        document,
        number: "B-1".into(),
        kind: DocumentKind::Invoice,
        terms: Terms::net(30),
    };
    let tax = TaxBreakdown {
        taxable: Cents::ZERO,
        exempt: Cents::ZERO,
        by_jurisdiction: vec![],
        total: Cents::ZERO,
    };
    assert!(db
        .post_sales_invoice(&record, &accounts, Cents::ZERO, &tax, &[])
        .is_err());
    assert!(db.documents().unwrap().is_empty());
    assert!(db.journals().unwrap().is_empty());
}
