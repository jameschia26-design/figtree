//! Item lines of an invoice or bill are part of the stored record.
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{Date, Document, Party, Terms};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_core::posting::PostingAccounts;
use figtree_core::sales_tax::TaxBreakdown;
use figtree_store::subledger::{
    DocumentKind, DocumentLineRecord, DocumentRecord, PartyKind, PartyRecord,
};
use figtree_store::{CompanyDb, StoreError};
use uuid::Uuid;

#[test]
fn the_lines_of_a_document_are_stored_and_read_back_in_order() {
    let mut db = CompanyDb::open_memory().expect("db");
    let document_id = Uuid::new_v4();
    let line = |line_no: i64, item: &str, amount: &str| DocumentLineRecord {
        document_id,
        line_no,
        item: item.into(),
        description: "Synthetic item".into(),
        quantity: "4".into(),
        unit_price: "125.00".into(),
        amount: Cents::from_str_amount(amount).expect("amount"),
        cost: Cents::from_cents(0),
        account: "5000".into(),
    };
    db.save_document_lines(
        document_id,
        &[line(1, "SYN-1", "500.00"), line(2, "SYN-2", "250.00")],
    )
    .expect("save");
    let stored = db.document_lines().expect("read");
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].item, "SYN-1");
    assert_eq!(stored[1].line_no, 2);
    assert_eq!(stored[1].amount.cents(), 25_000);
    assert_eq!(stored[0].cost.cents(), 0);

    // Re-saving replaces the set rather than appending to it.
    db.save_document_lines(document_id, &[line(1, "SYN-3", "10.00")])
        .expect("save again");
    let stored = db.document_lines().expect("read");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].item, "SYN-3");
    assert!(db.audit_count().expect("audit") >= 2);
}

#[derive(Clone, Copy)]
enum Posting {
    SalesInvoice,
    PurchaseBill,
    CreditMemo,
    VendorCreditMemo,
}

fn posting_company() -> (CompanyDb, PostingAccounts, Party, Party) {
    let mut db = CompanyDb::open_memory().expect("company");
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .expect("create");
    for (number, description, kind) in [
        ("1010", "Cash", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("1200", "Inventory", AccountType::Inventory),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        (
            "2310",
            "Sales Tax Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        ("4000", "Sales", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
    ] {
        db.add_account(&Chart::new_account(number, description, kind))
            .expect("account");
    }
    let accounts = PostingAccounts {
        accounts_receivable: "1100".into(),
        accounts_payable: "2000".into(),
        sales: "4000".into(),
        sales_tax: "2310".into(),
        purchases: "5000".into(),
        inventory: "1200".into(),
        cost_of_sales: "5000".into(),
        bank: "1010".into(),
        discounts: "4000".into(),
        inventory_adjustment: "5000".into(),
    };
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    db.save_party(&PartyRecord {
        party: customer.clone(),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: true,
    })
    .expect("customer");
    let vendor = Party::new("Synthetic Vendor", Terms::net(30));
    db.save_party(&PartyRecord {
        party: vendor.clone(),
        kind: PartyKind::Vendor,
        inactive: false,
        terms_known: true,
    })
    .expect("vendor");
    (db, accounts, customer, vendor)
}

#[test]
fn a_failed_line_write_rolls_back_every_posting_and_retry_posts_once() {
    for posting in [
        Posting::SalesInvoice,
        Posting::PurchaseBill,
        Posting::CreditMemo,
        Posting::VendorCreditMemo,
    ] {
        let (mut db, accounts, customer, vendor) = posting_company();
        let credit = matches!(posting, Posting::CreditMemo | Posting::VendorCreditMemo);
        let purchase = matches!(posting, Posting::PurchaseBill | Posting::VendorCreditMemo);
        let party = if purchase { vendor.id } else { customer.id };
        let record = DocumentRecord {
            document: Document::new(
                party,
                Date::parse("2026-12-15").expect("date"),
                &Terms::net(30),
                Cents::from_cents(100_000),
            ),
            kind: if purchase {
                DocumentKind::Bill
            } else {
                DocumentKind::Invoice
            },
            terms: Terms::net(30),
            number: "DOC-1".into(),
        };
        let sign = if credit { -1 } else { 1 };
        let line = |line_no: i64, item: &str, amount: i64, cost: i64| DocumentLineRecord {
            document_id: record.document.id,
            line_no,
            item: item.into(),
            description: "Synthetic item".into(),
            quantity: "4".into(),
            unit_price: "150.00".into(),
            amount: Cents::from_cents(sign * amount),
            cost: Cents::from_cents(sign * cost),
            account: "5000".into(),
        };
        let valid = vec![
            line(1, "SYN-1", 60_000, 20_000),
            line(2, "SYN-2", 40_000, 5_000),
        ];
        // A duplicate line number fails on the second line INSERT after the
        // first line and the document have already been written.
        let duplicate = vec![
            line(1, "SYN-1", 60_000, 20_000),
            line(1, "SYN-2", 40_000, 5_000),
        ];
        let tax = TaxBreakdown {
            taxable: Cents::from_cents(100_000),
            exempt: Cents::ZERO,
            by_jurisdiction: Vec::new(),
            total: Cents::ZERO,
        };
        let post = |db: &mut CompanyDb, lines: &[DocumentLineRecord]| match posting {
            Posting::SalesInvoice => {
                db.post_sales_invoice(&record, &accounts, Cents::from_cents(100_000), &tax, lines)
            }
            Posting::PurchaseBill => db.post_vendor_bill(
                &record,
                &accounts,
                Cents::from_cents(100_000),
                &tax,
                false,
                lines,
            ),
            Posting::CreditMemo => {
                db.post_credit_memo(&record, &accounts, Cents::from_cents(100_000), &tax, lines)
            }
            Posting::VendorCreditMemo => db.post_vendor_credit_memo(
                &record,
                &accounts,
                Cents::from_cents(100_000),
                &tax,
                lines,
            ),
        };

        let audit_before = db.audit_count().expect("audit");
        let change_before = db.change_count().expect("change");
        let error = post(&mut db, &duplicate).expect_err("duplicate line number");
        assert!(
            matches!(error, StoreError::Sql(_)),
            "expected a SQL failure, got {error:?}"
        );
        assert!(db.documents().expect("documents").is_empty());
        assert!(db.journals().expect("journals").is_empty());
        assert!(db.document_lines().expect("lines").is_empty());
        assert_eq!(db.audit_count().expect("audit"), audit_before);
        assert_eq!(db.change_count().expect("change"), change_before);

        post(&mut db, &valid).expect("retry");
        let documents = db.documents().expect("documents");
        assert_eq!(documents.len(), 1);
        assert_eq!(
            documents[0].document.amount,
            Cents::from_cents(sign * 100_000)
        );
        assert_eq!(db.journals().expect("journals").len(), 1);
        let stored = db.document_lines().expect("lines");
        assert_eq!(stored.len(), 2);
        for (index, row) in stored.iter().enumerate() {
            assert_eq!(row.document_id, record.document.id);
            assert_eq!(row.line_no, index as i64 + 1);
        }
        assert_eq!(stored[0].amount, Cents::from_cents(sign * 60_000));
        assert_eq!(stored[0].cost, Cents::from_cents(sign * 20_000));
        assert_eq!(stored[1].amount, Cents::from_cents(sign * 40_000));
        assert_eq!(stored[1].cost, Cents::from_cents(sign * 5_000));
    }
}
