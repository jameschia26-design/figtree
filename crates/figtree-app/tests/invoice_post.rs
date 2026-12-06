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
    let mut shell = figtree_app::Shell::default();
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
    let mut shell = figtree_app::Shell::default();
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
    shell.fill_invoice_for_test("Synthetic Customer", "12/10/26", "2", "625.00");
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
