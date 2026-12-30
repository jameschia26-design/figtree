//! Posting a fixture invoice end to end: the invoice window's totals become a
//! document and a journal, and the trial balance shows both sides.
use figtree_app::invoice::{self, InvoiceForm, Kind, Line};
use figtree_core::arap::{Party, Terms};
use figtree_core::money::Cents;
use figtree_store::subledger::{PartyKind, PartyRecord};
use figtree_store::CompanyDb;

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

#[test]
fn a_posted_invoice_reaches_the_trial_balance() {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    use figtree_core::account::{AccountType, Chart};
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        (
            "2310",
            "Sales Tax Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "3910",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("1200", "Inventory", AccountType::Inventory),
        ("4000", "Professional Fees", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
    ] {
        db.add_account(&Chart::new_account(number, description, kind))
            .unwrap();
    }
    let party = Party::new("Synthetic Buyer", Terms::net(30));
    db.save_party(&PartyRecord {
        party: party.clone(),
        kind: PartyKind::Customer,
        inactive: false,
        terms_known: true,
    })
    .unwrap();

    let mut form = InvoiceForm::new(Kind::Sales);
    form.party = "SYNTHETIC BUYER".into();
    form.date = "12/10/26".into();
    form.lines[0] = Line {
        quantity: "2".into(),
        item: "SYN-1".into(),
        description: "Synthetic service".into(),
        unit_price: "625.00".into(),
        third: String::new(),
    };
    assert_eq!(form.invoice_total(), cents(125_000));

    let chart = db.chart().unwrap();
    let accounts = invoice::posting_accounts(&chart).expect("chart is complete");
    let record = form.to_document(party.id, &Terms::net(30)).unwrap();
    db.post_sales_invoice(
        &record,
        &accounts,
        form.net_for_posting(),
        &form.tax_breakdown(),
        &[],
    )
    .unwrap();

    let report = figtree_reports::trial_balance_report(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &db.chart().unwrap(),
        &db.journals().unwrap(),
    )
    .expect("balanced");
    let page = report.render_text();
    let receivables = page
        .lines
        .iter()
        .find(|l| l.trim_start().starts_with("1100"))
        .expect("accounts receivable row");
    assert!(receivables.contains("1,250.00"), "{receivables}");
    let sales = page
        .lines
        .iter()
        .find(|l| l.trim_start().starts_with("4000"))
        .expect("sales row");
    assert!(sales.contains("1,250.00"), "{sales}");
    let total = page
        .lines
        .iter()
        .find(|l| l.contains("Total:"))
        .expect("total");
    assert_eq!(total.matches("1,250.00").count(), 2, "{total}");
}

#[test]
fn the_window_refuses_a_customer_it_does_not_know() {
    let mut shell = figtree_app::Shell::synthetic();
    let item = figtree_app::MenuItem {
        text: "Sales/Invoicing...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    let _ = shell.save_open_invoice_for_test();
    let message = shell.invoice_error_for_test().expect("a refusal");
    assert!(message.contains("Customer ID"), "refusal reads {message:?}");
}

#[test]
fn posting_through_the_window_moves_the_ledger() {
    let mut shell = figtree_app::Shell::synthetic();
    let before = shell.trial_balance_totals_for_test();
    let item = figtree_app::MenuItem {
        text: "Sales/Invoicing...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    shell.fill_invoice_for_test("Synthetic Customer One", "12/10/26", "2", "625.00");
    let message = shell.save_open_invoice_for_test();
    assert!(
        message.contains("Posted") || shell.invoice_error_for_test().is_none(),
        "status reads {message:?}, error {:?}",
        shell.invoice_error_for_test()
    );
    let after = shell.trial_balance_totals_for_test();
    assert_eq!(after.0 - before.0, Cents::from_cents(125_000));
    assert_eq!(after.1 - before.1, Cents::from_cents(125_000));
}

#[test]
fn a_posted_bill_credits_payables_and_debits_purchases() {
    use figtree_core::account::{AccountType, Chart};
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, figtree_core::period::Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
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
        ("4000", "Professional Fees", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
    ] {
        db.add_account(&Chart::new_account(number, description, kind))
            .unwrap();
    }
    let vendor = Party::new("Synthetic Vendor", Terms::net(15));
    db.save_party(&PartyRecord {
        party: vendor.clone(),
        kind: PartyKind::Vendor,
        inactive: false,
        terms_known: true,
    })
    .unwrap();

    let mut form = InvoiceForm::new(Kind::Purchase);
    form.party = "SYNTHETIC VENDOR".into();
    form.date = "12/12/26".into();
    form.lines[0] = Line {
        quantity: "4".into(),
        item: "SYN-2".into(),
        description: "Synthetic supplies".into(),
        unit_price: "125.00".into(),
        third: "5000".into(),
    };
    assert_eq!(form.invoice_total(), cents(50_000));
    let accounts = invoice::posting_accounts(&db.chart().unwrap()).unwrap();
    let record = form.to_document(vendor.id, &Terms::net(15)).unwrap();
    db.post_vendor_bill(
        &record,
        &accounts,
        form.net_for_posting(),
        &form.tax_breakdown(),
        false,
        &[],
    )
    .unwrap();

    let page = figtree_reports::trial_balance_report(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &db.chart().unwrap(),
        &db.journals().unwrap(),
    )
    .unwrap()
    .render_text();
    let payables = page
        .lines
        .iter()
        .find(|l| l.trim_start().starts_with("2000"))
        .expect("payables row");
    assert!(payables.contains("500.00"), "{payables}");
    let purchases = page
        .lines
        .iter()
        .find(|l| l.trim_start().starts_with("5000"))
        .expect("purchases row");
    assert!(purchases.contains("500.00"), "{purchases}");
}

#[test]
fn the_whole_fixture_reproduces_the_captured_trial_balance() {
    // spec/goldens/trial-balance.json: three journal entries then one bill.
    use figtree_core::account::{AccountType, Chart};
    use figtree_core::arap::{Date, Document};
    use figtree_core::journal::{JournalEntry, JournalRow};
    use figtree_core::period::Period;
    use figtree_store::subledger::DocumentRecord;

    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("1200", "Inventory", AccountType::Inventory),
        ("1500", "Property and Equipment", AccountType::FixedAssets),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        (
            "2310",
            "Sales Tax Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "3910",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("3920", "Paid-In Capital", AccountType::EquityDoesntClose),
        ("4000", "Professional Fees", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
    ] {
        db.add_account(&Chart::new_account(number, description, kind))
            .unwrap();
    }
    let entry = |date: &str, rows: Vec<JournalRow>| JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: date.into(),
        period: Period::new(2026, 12),
        reference: String::new(),
        description: String::new(),
        reversing: false,
        rows,
        posted: true,
    };
    for posting in [
        entry(
            "12/05/26",
            vec![
                JournalRow::debit("1010", "", cents(500_000)),
                JournalRow::credit("3920", "", cents(500_000)),
            ],
        ),
        entry(
            "12/10/26",
            vec![
                JournalRow::debit("1100", "", cents(125_000)),
                JournalRow::credit("4000", "", cents(125_000)),
            ],
        ),
        entry(
            "12/15/26",
            vec![
                JournalRow::debit("1500", "", cents(200_000)),
                JournalRow::credit("1010", "", cents(200_000)),
            ],
        ),
    ] {
        db.save_journal(&posting).unwrap();
    }
    let vendor = Party::new("Synthetic Vendor One", Terms::net(30));
    db.save_party(&PartyRecord {
        party: vendor.clone(),
        kind: PartyKind::Vendor,
        inactive: false,
        terms_known: true,
    })
    .unwrap();
    let accounts = invoice::posting_accounts(&db.chart().unwrap()).unwrap();
    db.post_vendor_bill(
        &DocumentRecord {
            document: Document::new(
                vendor.id,
                Date::parse("2026-12-12").unwrap(),
                &Terms::net(30),
                cents(50_000),
            ),
            kind: figtree_store::subledger::DocumentKind::Bill,
            terms: Terms::net(30),
            number: "B-1".into(),
        },
        &accounts,
        cents(50_000),
        &figtree_core::sales_tax::TaxBreakdown {
            taxable: Cents::ZERO,
            exempt: cents(50_000),
            by_jurisdiction: Vec::new(),
            total: Cents::ZERO,
        },
        false,
        &[],
    )
    .unwrap();

    let page = figtree_reports::trial_balance_report(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &db.chart().unwrap(),
        &db.journals().unwrap(),
    )
    .unwrap()
    .render_text();
    for (account, figure) in [
        ("1010", "3,000.00"),
        ("1100", "1,250.00"),
        ("1500", "2,000.00"),
        ("2000", "500.00"),
        ("3920", "5,000.00"),
        ("4000", "1,250.00"),
        ("5000", "500.00"),
    ] {
        let line = page
            .lines
            .iter()
            .find(|l| l.trim_start().starts_with(account))
            .unwrap_or_else(|| panic!("no row {account}"));
        assert!(line.contains(figure), "{account} reads {line:?}");
    }
    let total = page
        .lines
        .iter()
        .find(|l| l.contains("Total:"))
        .expect("total");
    assert_eq!(total.matches("6,750.00").count(), 2, "{total}");
}

fn entry_item(vendor: bool) -> figtree_app::MenuItem {
    figtree_app::MenuItem {
        text: if vendor {
            "Purchases/Receive Inventory..."
        } else {
            "Sales/Invoicing..."
        }
        .into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    }
}

#[test]
fn unknown_terms_block_the_draft_until_they_are_typed_on_the_record() {
    for vendor in [false, true] {
        let mut shell = figtree_app::Shell::synthetic();
        shell.add_party_for_test("Restored Party", vendor, false, 0, 0, 0);
        assert!(shell.open_menu_item(&entry_item(vendor)));
        shell.fill_invoice_for_test("Restored Party", "12/10/26", "2", "625.00");
        shell.set_invoice_number_for_test("DRAFT-1");

        let before = shell.record_counts_for_test();
        shell.save_open_invoice_for_test();
        let message = shell.invoice_error_for_test().expect("a refusal");
        assert!(message.contains("payment terms"), "{message}");
        assert_eq!(shell.record_counts_for_test(), before);

        // Reopening and saving the record untouched confirms nothing.
        assert!(shell.open_party_form_by_name_for_test("Restored Party", vendor));
        shell.save_party_form_for_test();
        let parties = shell.parties_named_for_test("Restored Party");
        assert_eq!(parties.len(), 1, "saving made a duplicate");
        assert!(!parties[0].terms_known);
        let id = parties[0].party.id;
        let before = shell.record_counts_for_test();
        shell.save_open_invoice_for_test();
        assert!(shell.invoice_error_for_test().is_some());
        assert_eq!(shell.record_counts_for_test(), before);

        // Typing the terms updates that same record, and the draft then posts.
        assert!(shell.open_party_form_by_name_for_test("Restored Party", vendor));
        shell.set_party_form_field_for_test("Net days:", "45");
        shell.set_party_form_field_for_test("Discount days:", "10");
        shell.set_party_form_field_for_test("Discount percent:", "2");
        shell.save_party_form_for_test();
        let parties = shell.parties_named_for_test("Restored Party");
        assert_eq!(parties.len(), 1, "saving made a duplicate");
        assert_eq!(parties[0].party.id, id);
        assert!(parties[0].terms_known);
        shell.save_open_invoice_for_test();
        let posted = shell.document_for_test("DRAFT-1").expect("posted draft");
        assert_eq!(
            posted.document.due_date,
            figtree_core::arap::Date::parse("2027-01-24").unwrap()
        );
        assert_eq!(posted.terms, Terms::with_discount(10, 2, 45));
        assert_eq!(shell.document_lines_for_test(posted.document.id).len(), 1);
    }
}

#[test]
fn known_zero_day_terms_still_post_due_the_same_day() {
    for vendor in [false, true] {
        let mut shell = figtree_app::Shell::synthetic();
        shell.add_party_for_test("Cash Party", vendor, true, 0, 0, 0);
        assert!(shell.open_menu_item(&entry_item(vendor)));
        shell.fill_invoice_for_test("Cash Party", "12/10/26", "1", "10.00");
        shell.set_invoice_number_for_test("CASH-1");
        shell.save_open_invoice_for_test();
        let posted = shell.document_for_test("CASH-1").expect("posted");
        assert_eq!(posted.document.due_date, posted.document.date);
    }
}

#[test]
fn a_failed_write_keeps_the_draft_open_and_as_typed() {
    let dir = std::env::temp_dir().join(format!("figtree-draft-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut db = CompanyDb::open(dir.join("live.figtree")).unwrap();
        db.create_company(
            "Synthetic Archive",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
            true,
            true,
        )
        .unwrap();
        use figtree_core::account::{AccountType, Chart};
        for (number, kind) in [
            ("1010", AccountType::Cash),
            ("1100", AccountType::AccountsReceivable),
            ("1200", AccountType::Inventory),
            ("2000", AccountType::AccountsPayable),
            ("2310", AccountType::OtherCurrentLiabilities),
            ("4000", AccountType::Income),
            ("5000", AccountType::CostOfSales),
        ] {
            db.add_account(&Chart::new_account(number, number, kind))
                .unwrap();
        }
        for (name, kind) in [
            ("Synthetic Buyer", PartyKind::Customer),
            ("Synthetic Seller", PartyKind::Vendor),
        ] {
            db.save_party(&PartyRecord {
                party: Party::new(name, Terms::net(30)),
                kind,
                inactive: false,
                terms_known: true,
            })
            .unwrap();
        }
        db.save_copy(dir.join("Archive-121026.figtree")).unwrap();
    }
    // An archive refuses every write, so posting fails inside the store.
    for (vendor, party) in [(false, "Synthetic Buyer"), (true, "Synthetic Seller")] {
        let mut shell = figtree_app::Shell::synthetic();
        shell.open_archive_file_for_test(&dir, "Archive-121026");
        assert!(shell.read_only_for_test());
        assert!(shell.open_menu_item(&entry_item(vendor)));
        shell.fill_invoice_for_test(party, "12/10/26", "2", "625.00");
        let typed = shell.invoice_draft_for_test().expect("draft");
        let before = shell.record_counts_for_test();
        shell.save_open_invoice_for_test();
        let kept = shell
            .invoice_draft_for_test()
            .expect("the window stays open");
        assert!(kept.error.is_some());
        assert_eq!(
            (kept.party, kept.date, kept.lines),
            (typed.party, typed.date, typed.lines)
        );
        assert_eq!(shell.record_counts_for_test(), before);
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_purchase_window_refuses_an_account_the_chart_does_not_hold() {
    let mut shell = figtree_app::Shell::synthetic();
    let item = figtree_app::MenuItem {
        text: "Purchases/Receive Inventory...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    shell.fill_invoice_for_test("Synthetic Vendor One", "12/12/26", "4", "125.00");
    shell.set_invoice_account_for_test("9999");
    let _ = shell.save_open_invoice_for_test();
    let message = shell.invoice_error_for_test().expect("a refusal");
    assert!(message.contains("GL Account ID [9999]"), "{message}");
}
