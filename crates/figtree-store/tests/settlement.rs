//! Receipts and payments: one journal, one payment, the open documents applied.
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{Date, Party, Terms};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::subledger::{DocumentKind, DocumentRecord, PartyKind, PartyRecord, Settlement};
use figtree_store::CompanyDb;

fn company() -> (CompanyDb, figtree_core::posting::PostingAccounts) {
    let mut db = CompanyDb::open_memory().expect("company");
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
    )
    .expect("invoice");

    db.post_settlement(
        Settlement::Receipt,
        customer.id,
        date("2026-12-20"),
        "RCPT-1",
        Cents::from_cents(100_000),
        &accounts,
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
    )
    .expect("bill");
    db.post_settlement(
        Settlement::Payment,
        vendor.id,
        date("2026-12-20"),
        "CHK-1",
        Cents::from_cents(50_000),
        &accounts,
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
