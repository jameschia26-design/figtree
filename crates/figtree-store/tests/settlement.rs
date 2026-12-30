//! Receipts and payments: one journal, one payment, the open documents applied.
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{Date, Party, Terms};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::payroll::{Employee, Payslip};
use figtree_store::subledger::{
    CashSource, CashTransactions, DocumentKind, DocumentRecord, PartyKind, PartyRecord,
    PaymentDetails, Settlement,
};
use figtree_store::CompanyDb;

fn company() -> (CompanyDb, figtree_core::posting::PostingAccounts) {
    set_up(CompanyDb::open_memory().expect("company"))
}

fn set_up(mut db: CompanyDb) -> (CompanyDb, figtree_core::posting::PostingAccounts) {
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .expect("create");
    for (n, d, k) in [
        ("1020", "Checking Account", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        ("4000", "Professional Fees", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
    ] {
        db.add_account(&Chart::new_account(n, d, k))
            .expect("account");
    }
    let accounts = figtree_core::posting::PostingAccounts {
        accounts_receivable: "1100".into(),
        accounts_payable: "2000".into(),
        sales: "4000".into(),
        sales_tax: "2310".into(),
        purchases: "5000".into(),
        inventory: "1200".into(),
        cost_of_sales: "5000".into(),
        bank: "1020".into(),
        discounts: "4000".into(),
        inventory_adjustment: "5000".into(),
    };
    (db, accounts)
}

fn party(db: &mut CompanyDb, kind: PartyKind) -> Party {
    let party = Party::new("Synthetic Party", Terms::net(30));
    db.save_party(&PartyRecord {
        party: party.clone(),
        kind,
        inactive: false,
        terms_known: true,
    })
    .expect("party");
    party
}

fn tax() -> figtree_core::sales_tax::TaxBreakdown {
    figtree_core::sales_tax::TaxBreakdown {
        taxable: Cents::from_cents(100_000),
        exempt: Cents::ZERO,
        by_jurisdiction: Vec::new(),
        total: Cents::ZERO,
    }
}

fn date(s: &str) -> Date {
    Date::parse(s).expect("date")
}

fn details(kind: &str, number: &str, memo: &str) -> PaymentDetails {
    PaymentDetails {
        kind: kind.into(),
        number: number.into(),
        period: 12,
        cash_account: "1020".into(),
        memo: memo.into(),
        payee: String::new(),
    }
}

/// A two-line journal out of the checking account, as Write Checks posts one.
fn written_check(number: &str, day: &str, payee: &str, cents: i64) -> JournalEntry {
    let amount = Cents::from_cents(cents);
    JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: day.into(),
        period: Period::new(2026, 12),
        reference: number.into(),
        description: format!("Check {number}"),
        reversing: false,
        rows: vec![
            JournalRow::debit("5000", payee, amount),
            JournalRow::credit("1020", payee, amount),
        ],
        posted: true,
    }
}

#[test]
fn a_receipt_applies_the_oldest_invoice_and_clears_it() {
    let (mut db, accounts) = company();
    let customer = party(&mut db, PartyKind::Customer);
    let invoice = figtree_core::arap::Document::new(
        customer.id,
        date("2026-12-06"),
        &Terms::net(30),
        Cents::from_cents(100_000),
    );
    db.post_sales_invoice(
        &DocumentRecord {
            document: invoice,
            kind: DocumentKind::Invoice,
            terms: Terms::net(30),
            number: "INV-1".into(),
        },
        &accounts,
        Cents::from_cents(100_000),
        &tax(),
        &[],
    )
    .expect("invoice");

    db.post_settlement(
        Settlement::Receipt,
        customer.id,
        date("2026-12-20"),
        "RCPT-1",
        Cents::from_cents(100_000),
        &accounts,
        &details("receipt", "RCPT-1", "Synthetic receipt"),
    )
    .expect("receipt");

    let documents = db.documents().expect("documents");
    assert_eq!(documents.len(), 1);
    assert_eq!(documents[0].document.outstanding(), Cents::ZERO);
    assert_eq!(documents[0].document.applied.len(), 1);
}

#[test]
fn a_receipt_larger_than_the_invoice_leaves_the_rest_on_account() {
    let (mut db, accounts) = company();
    let customer = party(&mut db, PartyKind::Customer);
    let invoice = figtree_core::arap::Document::new(
        customer.id,
        date("2026-12-06"),
        &Terms::net(30),
        Cents::from_cents(100_000),
    );
    db.post_sales_invoice(
        &DocumentRecord {
            document: invoice,
            kind: DocumentKind::Invoice,
            terms: Terms::net(30),
            number: "INV-1".into(),
        },
        &accounts,
        Cents::from_cents(100_000),
        &tax(),
        &[],
    )
    .expect("invoice");
    let payment = db
        .post_settlement(
            Settlement::Receipt,
            customer.id,
            date("2026-12-20"),
            "RCPT-2",
            Cents::from_cents(120_000),
            &accounts,
            &details("receipt", "RCPT-2", "Synthetic receipt two"),
        )
        .expect("receipt");
    assert_eq!(payment.amount, Cents::from_cents(120_000));
    let applied = payment
        .applications
        .iter()
        .fold(Cents::ZERO, |sum, a| sum + a.amount);
    assert_eq!(applied, Cents::from_cents(100_000));
    assert_eq!(
        db.documents().expect("documents")[0].document.outstanding(),
        Cents::ZERO
    );
}

#[test]
fn a_payment_settles_a_bill_and_posts_a_balanced_journal() {
    let (mut db, accounts) = company();
    let vendor = party(&mut db, PartyKind::Vendor);
    let bill = figtree_core::arap::Document::new(
        vendor.id,
        date("2026-12-12"),
        &Terms::net(30),
        Cents::from_cents(50_000),
    );
    db.post_vendor_bill(
        &DocumentRecord {
            document: bill,
            kind: DocumentKind::Bill,
            terms: Terms::net(30),
            number: "B-1".into(),
        },
        &accounts,
        Cents::from_cents(50_000),
        &tax(),
        false,
        &[],
    )
    .expect("bill");
    db.post_settlement(
        Settlement::Payment,
        vendor.id,
        date("2026-12-20"),
        "CHK-1",
        Cents::from_cents(50_000),
        &accounts,
        &details("payment", "CHK-1", "Synthetic payment"),
    )
    .expect("payment");
    assert_eq!(
        db.documents().expect("documents")[0].document.outstanding(),
        Cents::ZERO
    );
    let journals = db.journals().expect("journals");
    let last = journals.last().expect("journal");
    let debits = last.rows.iter().fold(Cents::ZERO, |sum, r| sum + r.debit);
    let credits = last.rows.iter().fold(Cents::ZERO, |sum, r| sum + r.credit);
    assert_eq!(debits, credits);
    assert!(debits >= Cents::from_cents(50_000));
}

#[test]
fn same_day_equal_payments_keep_their_own_details_and_leave_a_written_check_alone() {
    let (mut db, accounts) = company();
    let vendor = party(&mut db, PartyKind::Vendor);
    let bill = figtree_core::arap::Document::new(
        vendor.id,
        date("2026-12-12"),
        &Terms::net(30),
        Cents::from_cents(100_000),
    );
    db.post_vendor_bill(
        &DocumentRecord {
            document: bill,
            kind: DocumentKind::Bill,
            terms: Terms::net(30),
            number: "B-1".into(),
        },
        &accounts,
        Cents::from_cents(100_000),
        &tax(),
        false,
        &[],
    )
    .expect("bill");
    // A written check on the same party, date and amount stays its own row.
    let check = db
        .post_check(
            &written_check("CHK-77", "12/20/26", "Synthetic Party", 25_000),
            date("2026-12-20"),
            "Synthetic Party",
            Some(vendor.id),
            "Written check",
        )
        .expect("check")
        .expect("payment row");

    let first = db
        .post_settlement(
            Settlement::Payment,
            vendor.id,
            date("2026-12-20"),
            "PAY-1",
            Cents::from_cents(25_000),
            &accounts,
            &details("payment", "1042", "First payment"),
        )
        .expect("first payment");
    let second = db
        .post_settlement(
            Settlement::Payment,
            vendor.id,
            date("2026-12-20"),
            "PAY-2",
            Cents::from_cents(25_000),
            &accounts,
            &details("payment", "1043", "Second payment"),
        )
        .expect("second payment");
    assert_ne!(first.id, second.id);

    let rows = db.payments().expect("payments");
    assert_eq!(rows.len(), 3);
    let by_id = |id| rows.iter().find(|row| row.id == id).expect("row");
    assert_eq!(by_id(first.id).kind, "payment");
    assert_eq!(by_id(first.id).number, "1042");
    assert_eq!(by_id(first.id).memo, "First payment");
    assert_eq!(by_id(first.id).amount, Cents::from_cents(25_000));
    assert_eq!(by_id(second.id).kind, "payment");
    assert_eq!(by_id(second.id).number, "1043");
    assert_eq!(by_id(second.id).memo, "Second payment");
    let check_row = by_id(check);
    assert_eq!(check_row.kind, "check");
    assert_eq!(check_row.number, "CHK-77");
    assert_eq!(check_row.memo, "Written check");
    assert_eq!(
        db.documents().expect("documents")[0].document.paid,
        Cents::from_cents(50_000)
    );
    assert_eq!(
        db.documents().expect("documents")[0].document.outstanding(),
        Cents::from_cents(50_000)
    );
}

#[test]
fn same_day_equal_receipts_keep_their_own_details_and_leave_a_written_check_alone() {
    let (mut db, accounts) = company();
    let customer = party(&mut db, PartyKind::Customer);
    let invoice = figtree_core::arap::Document::new(
        customer.id,
        date("2026-12-06"),
        &Terms::net(30),
        Cents::from_cents(100_000),
    );
    db.post_sales_invoice(
        &DocumentRecord {
            document: invoice,
            kind: DocumentKind::Invoice,
            terms: Terms::net(30),
            number: "INV-1".into(),
        },
        &accounts,
        Cents::from_cents(100_000),
        &tax(),
        &[],
    )
    .expect("invoice");
    let check = db
        .post_check(
            &written_check("CHK-88", "12/20/26", "Synthetic Party", 30_000),
            date("2026-12-20"),
            "Synthetic Party",
            Some(customer.id),
            "Written check",
        )
        .expect("check")
        .expect("payment row");

    let first = db
        .post_settlement(
            Settlement::Receipt,
            customer.id,
            date("2026-12-20"),
            "RCPT-1",
            Cents::from_cents(30_000),
            &accounts,
            &details("receipt", "R-1", "First receipt"),
        )
        .expect("first receipt");
    let second = db
        .post_settlement(
            Settlement::Receipt,
            customer.id,
            date("2026-12-20"),
            "RCPT-2",
            Cents::from_cents(30_000),
            &accounts,
            &details("receipt", "R-2", "Second receipt"),
        )
        .expect("second receipt");
    assert_ne!(first.id, second.id);

    let rows = db.payments().expect("payments");
    assert_eq!(rows.len(), 3);
    let by_id = |id| rows.iter().find(|row| row.id == id).expect("row");
    assert_eq!(by_id(first.id).kind, "receipt");
    assert_eq!(by_id(first.id).number, "R-1");
    assert_eq!(by_id(first.id).memo, "First receipt");
    assert_eq!(by_id(second.id).kind, "receipt");
    assert_eq!(by_id(second.id).number, "R-2");
    assert_eq!(by_id(second.id).memo, "Second receipt");
    let check_row = by_id(check);
    assert_eq!(check_row.kind, "check");
    assert_eq!(check_row.number, "CHK-88");
    assert_eq!(check_row.memo, "Written check");
    assert_eq!(
        db.documents().expect("documents")[0].document.paid,
        Cents::from_cents(60_000)
    );
    assert_eq!(
        db.documents().expect("documents")[0].document.outstanding(),
        Cents::from_cents(40_000)
    );
}

#[test]
fn a_failed_journal_write_leaves_no_part_of_a_settlement() {
    let dir = std::env::temp_dir().join(format!("figtree-settlement-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("company.db");
    let (mut db, accounts) = {
        let mut db = CompanyDb::open(&path).expect("company");
        db.create_company(
            "SYNTHETIC PARITY FIXTURE",
            &PeriodSettings::new(1, Period::new(2026, 12)),
            true,
            true,
        )
        .expect("create");
        for (n, d, k) in [
            ("1020", "Checking Account", AccountType::Cash),
            (
                "1100",
                "Accounts Receivable",
                AccountType::AccountsReceivable,
            ),
            ("2000", "Accounts Payable", AccountType::AccountsPayable),
            ("4000", "Professional Fees", AccountType::Income),
            ("5000", "Cost of Sales", AccountType::CostOfSales),
        ] {
            db.add_account(&Chart::new_account(n, d, k))
                .expect("account");
        }
        let accounts = figtree_core::posting::PostingAccounts {
            accounts_receivable: "1100".into(),
            accounts_payable: "2000".into(),
            sales: "4000".into(),
            sales_tax: "2310".into(),
            purchases: "5000".into(),
            inventory: "1200".into(),
            cost_of_sales: "5000".into(),
            bank: "1020".into(),
            discounts: "4000".into(),
            inventory_adjustment: "5000".into(),
        };
        (db, accounts)
    };
    let customer = party(&mut db, PartyKind::Customer);
    let invoice = figtree_core::arap::Document::new(
        customer.id,
        date("2026-12-06"),
        &Terms::net(30),
        Cents::from_cents(100_000),
    );
    db.post_sales_invoice(
        &DocumentRecord {
            document: invoice,
            kind: DocumentKind::Invoice,
            terms: Terms::net(30),
            number: "INV-1".into(),
        },
        &accounts,
        Cents::from_cents(100_000),
        &tax(),
        &[],
    )
    .expect("invoice");
    let trigger = rusqlite::Connection::open(&path).expect("trigger connection");
    trigger
        .execute_batch(
            "CREATE TRIGGER fail_settlement_journal BEFORE INSERT ON journal
             WHEN NEW.reference = 'FAIL-1'
             BEGIN SELECT RAISE(ABORT, 'forced journal failure'); END;",
        )
        .expect("trigger");
    drop(trigger);

    let audit_before = db.audit_count().expect("audit");
    let change_before = db.change_count().expect("change");
    let journals_before = db.journals().expect("journals").len();
    let error = db
        .post_settlement(
            Settlement::Receipt,
            customer.id,
            date("2026-12-20"),
            "FAIL-1",
            Cents::from_cents(50_000),
            &accounts,
            &details("receipt", "R-1", "Must not survive"),
        )
        .expect_err("journal failure");
    assert!(
        error.to_string().contains("forced journal failure"),
        "{error}"
    );
    assert!(db.payments().expect("payments").is_empty());
    assert_eq!(db.audit_count().expect("audit"), audit_before);
    assert_eq!(db.change_count().expect("change"), change_before);
    assert_eq!(db.journals().expect("journals").len(), journals_before);
    let document = &db.documents().expect("documents")[0].document;
    assert_eq!(document.paid, Cents::ZERO);
    assert_eq!(document.applied.len(), 0);
    assert_eq!(document.outstanding(), Cents::from_cents(100_000));

    // Retrying with a reference the trigger allows posts exactly one receipt.
    db.post_settlement(
        Settlement::Receipt,
        customer.id,
        date("2026-12-20"),
        "RCPT-OK",
        Cents::from_cents(50_000),
        &accounts,
        &details("receipt", "R-1", "Synthetic receipt"),
    )
    .expect("retry");
    assert_eq!(db.payments().expect("payments").len(), 1);
    drop(db);
    std::fs::remove_dir_all(&dir).ok();
}

/// Source, number, date, payee and cents.
type Summary = (String, String, String, String, i64);

/// Everything found, in a fixed order.
fn summary(recorded: &CashTransactions) -> Vec<Summary> {
    let mut rows: Vec<_> = recorded
        .found
        .iter()
        .map(|row| {
            (
                format!("{:?}", row.source),
                row.number.clone(),
                row.date.us_short(),
                row.payee.clone(),
                row.amount.cents(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn expected(rows: &[(&str, &str, &str, &str, i64)]) -> Vec<Summary> {
    rows.iter()
        .map(|(source, number, day, payee, cents)| {
            (
                source.to_string(),
                number.to_string(),
                day.to_string(),
                payee.to_string(),
                *cents,
            )
        })
        .collect()
}

#[test]
fn every_cash_source_is_found_with_the_journal_it_posted() {
    let (mut db, accounts) = company();
    let customer = party(&mut db, PartyKind::Customer);
    let vendor = party(&mut db, PartyKind::Vendor);
    let twentieth = date("2026-12-20");
    db.post_settlement(
        Settlement::Receipt,
        customer.id,
        twentieth,
        "RCPT-1",
        Cents::from_cents(100),
        &accounts,
        &details("receipt", "R-1", ""),
    )
    .expect("receipt");
    let mut paid = details("payment", "2001", "");
    paid.payee = "Typed Payee".into();
    for _ in 0..2 {
        db.post_settlement(
            Settlement::Payment,
            vendor.id,
            twentieth,
            "PAY",
            Cents::from_cents(200),
            &accounts,
            &paid,
        )
        .expect("payment");
    }
    let audit_before = db.audit_count().expect("audit");
    let row = db
        .post_check(
            &written_check("1001", "12/05/26", "Corner Cafe", 300),
            date("2026-12-05"),
            "Corner Cafe",
            None,
            "",
        )
        .expect("check");
    assert_eq!(row, None, "no vendor, so nothing for the list");
    assert_eq!(db.audit_count().expect("audit"), audit_before + 1);

    let employee = Employee {
        id: uuid::Uuid::new_v4(),
        code: "E001".into(),
        name: "Synthetic Employee".into(),
        birth_year: 1990,
        residency: "SC".into(),
        base_wage: Cents::from_cents(400),
        active: true,
        race: String::new(),
        religion: String::new(),
        shg_override: "Auto".into(),
    };
    db.save_employee(&employee).expect("employee");
    let pay = written_check("PR-1", "12/31/26", "Net pay", 400);
    db.save_journal(&pay).expect("pay journal");
    db.save_payslip(&Payslip {
        id: uuid::Uuid::new_v4(),
        employee_id: employee.id,
        run_date: "12/31/26".into(),
        gross: Cents::from_cents(400),
        employee_cpf: Cents::ZERO,
        employer_cpf: Cents::ZERO,
        sdl: Cents::ZERO,
        employee_shg: Cents::ZERO,
        employer_shg: Cents::ZERO,
        other_deductions: Cents::ZERO,
        net_pay: Cents::from_cents(400),
        journal_id: Some(pay.id),
    })
    .expect("payslip");
    // Cash moved by hand in the general journal is none of these.
    db.save_journal(&written_check("GJ-1", "12/20/26", "By hand", 500))
        .expect("general journal");

    let recorded = db.cash_transactions().expect("cash");
    assert!(recorded.unmatched.is_empty(), "{:?}", recorded.unmatched);
    assert_eq!(
        summary(&recorded),
        expected(&[
            ("Check", "1001", "12/5/26", "Corner Cafe", 300),
            ("Payment", "2001", "12/20/26", "Typed Payee", 200),
            ("Payment", "2001", "12/20/26", "Typed Payee", 200),
            ("Payroll", "PR-1", "12/31/26", "Synthetic Employee", 400),
            ("Receipt", "RCPT-1", "12/20/26", "Synthetic Party", 100),
        ])
    );
    let mut journals: Vec<_> = recorded.found.iter().map(|row| row.entry.id).collect();
    journals.sort();
    journals.dedup();
    assert_eq!(journals.len(), 5, "each keeps its own journal");
}

#[test]
fn a_file_from_before_the_link_lists_only_what_its_records_prove() {
    let dir = std::env::temp_dir().join(format!("figtree-legacy-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("company.db");
    let journals = {
        let (mut db, accounts) = set_up(CompanyDb::open(&path).expect("company"));
        let customer = party(&mut db, PartyKind::Customer);
        let vendor = party(&mut db, PartyKind::Vendor);
        let twentieth = date("2026-12-20");
        db.post_settlement(
            Settlement::Receipt,
            customer.id,
            twentieth,
            "RCPT-1",
            Cents::from_cents(100),
            &accounts,
            &details("receipt", "R-1", ""),
        )
        .expect("receipt");
        // Equal payments: 2001 and 2002 are told apart by number; the pair
        // numbered 3001 cannot be.
        for (number, cents) in [("2001", 200), ("2002", 200), ("3001", 250), ("3001", 250)] {
            db.post_settlement(
                Settlement::Payment,
                vendor.id,
                twentieth,
                number,
                Cents::from_cents(cents),
                &accounts,
                &details("payment", number, ""),
            )
            .expect("payment");
        }
        for (number, vendor) in [("1001", Some(vendor.id)), ("1002", None)] {
            db.post_check(
                &written_check(number, "12/05/26", "Synthetic Party", 300),
                date("2026-12-05"),
                "Synthetic Party",
                vendor,
                "",
            )
            .expect("check");
        }
        let mut reversal = written_check("VOID-1001", "12/06/26", "Synthetic Party", 300);
        reversal.reversing = true;
        db.save_journal(&reversal).expect("reversal");
        db.save_journal(&written_check("GJ-1", "12/20/26", "By hand", 200))
            .expect("general journal");
        db.journals().expect("journals")
    };
    // What an older build left: no links, every settlement marked a payment,
    // and the check's row carrying the system date.
    let conn = rusqlite::Connection::open(&path).expect("raw");
    conn.execute_batch(
        "DROP TABLE cash_transaction;
         UPDATE meta SET value='10' WHERE key='schema_version';
         UPDATE payment SET kind='payment' WHERE kind='receipt';
         UPDATE payment SET date='2027-02-03' WHERE kind='check';",
    )
    .expect("age the file");
    drop(conn);

    let proven = expected(&[
        ("Check", "1001", "12/5/26", "Synthetic Party", 300),
        ("Payment", "2001", "12/20/26", "Synthetic Party", 200),
        ("Payment", "2002", "12/20/26", "Synthetic Party", 200),
        ("Receipt", "RCPT-1", "12/20/26", "Synthetic Party", 100),
    ]);
    // An archive is read as it stands; a company file is upgraded first.
    let archive = CompanyDb::open_read_only(&path).expect("archive");
    assert_eq!(summary(&archive.cash_transactions().expect("cash")), proven);
    drop(archive);
    let db = CompanyDb::open(&path).expect("upgrade");
    let recorded = db.cash_transactions().expect("cash");
    assert_eq!(summary(&recorded), proven);
    let unmatched: Vec<_> = recorded
        .unmatched
        .iter()
        .map(|(source, payment)| (*source, payment.number.as_str()))
        .collect();
    assert_eq!(
        unmatched,
        [(CashSource::Payment, "3001"), (CashSource::Payment, "3001")],
        "the pair is reported, not guessed at"
    );
    assert_eq!(db.journals().expect("journals"), journals, "nothing moved");
    drop(db);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn every_setting_write_leaves_an_audit_row() {
    let (db, _accounts) = company();
    let before = db.audit_count().expect("audit count");
    db.set_setting("synthetic.key", "value").expect("setting");
    let after = db.audit_count().expect("audit count");
    assert_eq!(
        after,
        before + 1,
        "a setting write must be in the change log"
    );
}
