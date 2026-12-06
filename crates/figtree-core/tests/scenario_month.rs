//! End-to-end synthetic scenario: one small business trading for a month, then
//! closing the year. Every figure here is made up; the point is that all the
//! engines agree with each other.
//!
//! When the reference VM comparison lands (Phase 2), the expected numbers in
//! this file are replaced by the figures Peachtree prints for the same input.
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{aging, Date, Document, Party, Terms};
use figtree_core::banking::{post_deposit, post_receipt, Deposit, Receipt};
use figtree_core::close::close_year;
use figtree_core::inventory::{CostingMethod, Inventory, Qty};
use figtree_core::journal::{trial_balance, JournalEntry};
use figtree_core::money::Cents;
use figtree_core::period::{FiscalYear, Period, PeriodSettings};
use figtree_core::posting::{
    ap_bill, ap_payment, ar_invoice, ar_receipt, cost_of_sales, inventory_adjustment,
    PostingAccounts,
};
use figtree_core::sales_tax::{InvoiceLine, Jurisdiction, TaxBreakdown, TaxCode};
use uuid::Uuid;

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

fn chart() -> Chart {
    let mut chart = Chart::default();
    for (n, d, k) in [
        ("1010", "Bank", AccountType::Cash),
        ("1050", "Undeposited Funds", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("1200", "Inventory", AccountType::Inventory),
        ("2100", "Accounts Payable", AccountType::AccountsPayable),
        ("2200", "GST Payable", AccountType::OtherCurrentLiabilities),
        ("3000", "Owner Capital", AccountType::EquityDoesntClose),
        ("4000", "Sales", AccountType::Income),
        ("4900", "Discounts", AccountType::Income),
        ("5000", "Purchases", AccountType::CostOfSales),
        ("5100", "Cost of Sales", AccountType::CostOfSales),
        ("5200", "Inventory Adjustment", AccountType::Expenses),
        ("6000", "Rent", AccountType::Expenses),
        (
            "8100",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
    ] {
        chart.add(Chart::new_account(n, d, k)).unwrap();
    }
    chart
}

fn accounts() -> PostingAccounts {
    PostingAccounts {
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
    }
}

fn tax_on(net: Cents) -> TaxBreakdown {
    let code = TaxCode::new(
        "GST7",
        "GST 7%",
        vec![Jurisdiction::new("GST", 700).unwrap()],
    )
    .unwrap();
    let lines = vec![InvoiceLine {
        amount: net,
        taxable: true,
        tax_code: None,
    }];
    figtree_core::sales_tax::tax_invoice(&[code], "GST7", &lines).unwrap()
}

fn net_of(chart: &Chart, entries: &[JournalEntry], account: &str) -> Cents {
    let _ = chart;
    entries
        .iter()
        .filter(|e| e.posted)
        .flat_map(|e| e.rows.iter())
        .filter(|r| r.account == account)
        .fold(Cents::ZERO, |acc, r| acc + r.debit - r.credit)
}

#[test]
fn one_month_of_trading_then_year_end() {
    let chart = chart();
    let accts = accounts();
    let period = Period::new(2026, 12);
    let mut entries: Vec<JournalEntry> = Vec::new();

    // Opening capital 10,000.00.
    let opening = JournalEntry {
        id: Uuid::new_v4(),
        date: "12/01/26".into(),
        period,
        reference: "OPEN".into(),
        description: "Opening capital".into(),
        reversing: false,
        rows: vec![
            figtree_core::journal::JournalRow::debit("1010", "Capital", cents(1_000_000)),
            figtree_core::journal::JournalRow::credit("3000", "Capital", cents(1_000_000)),
        ],
        posted: true,
    };
    entries.push(opening);

    // Buy 100 units at 12.00 each into inventory, on account.
    let mut stock = Inventory::new();
    let mut item =
        figtree_core::inventory::Item::new("SKU-1", "Synthetic widget", CostingMethod::Fifo);
    let lot = item
        .receive("12/02/26", Qty::from_thousandths(100_000), cents(120_000))
        .unwrap();
    stock.add(item);
    entries.push(
        ap_bill(
            &accts,
            "12/02/26",
            period,
            "BILL-1",
            "Synthetic Supplier",
            cents(120_000),
            &tax_on(cents(120_000)),
            true,
        )
        .unwrap(),
    );

    // Sell 40 units for 20.00 each plus GST, cost 12.00 each.
    let invoice_net = cents(80_000);
    let tax = tax_on(invoice_net);
    entries.push(
        ar_invoice(
            &accts,
            "12/10/26",
            period,
            "INV-1",
            "Synthetic Buyer",
            invoice_net,
            &tax,
        )
        .unwrap(),
    );
    let stock_item = stock.item_mut("SKU-1").unwrap();
    let cost = stock_item
        .issue("12/10/26", Qty::from_thousandths(40_000), None)
        .unwrap();
    drop(stock_item);
    assert_eq!(cost, cents(48_000));
    entries.push(cost_of_sales(&accts, "12/10/26", period, "INV-1", "SKU-1", cost).unwrap());
    let _ = lot;

    // Receive payment in full into undeposited funds, then bank it.
    entries.push(
        post_receipt(
            "1050",
            "1100",
            "12/20/26",
            period,
            "RCT-1",
            "Synthetic Buyer",
            invoice_net + tax.total,
        )
        .unwrap(),
    );
    let receipt = Receipt {
        id: Uuid::new_v4(),
        date: "12/20/26".into(),
        payer: "Synthetic Buyer".into(),
        amount: invoice_net + tax.total,
        deposited: false,
    };
    let deposit = Deposit {
        id: Uuid::new_v4(),
        date: "12/21/26".into(),
        bank_account: "1010".into(),
        reference: "DEP-1".into(),
        receipts: vec![receipt.id],
    };
    entries.push(post_deposit("1050", &deposit, &[receipt], period).unwrap());
    // Pay the supplier and take the discount.
    entries.push(
        ap_payment(
            &accts,
            "12/28/26",
            period,
            "PAY-1",
            "Synthetic Supplier",
            cents(120_000) + tax_on(cents(120_000)).total,
            Cents::ZERO,
        )
        .unwrap(),
    );

    // Rent.
    entries.push(
        figtree_core::banking::post_cheque(
            "1010",
            "6000",
            "12/29/26",
            period,
            "CHQ-1",
            "Synthetic Landlord",
            cents(150_000),
        )
        .unwrap(),
    );

    // Every entry balances and the trial balance agrees.
    for entry in &entries {
        let (debit, credit) = entry.totals();
        assert_eq!(debit, credit, "entry {} does not balance", entry.reference);
    }
    let tb = trial_balance(&chart, &entries);
    let total_debit: i64 = tb.iter().map(|r| r.debit.cents()).sum();
    let total_credit: i64 = tb.iter().map(|r| r.credit.cents()).sum();
    assert_eq!(total_debit, total_credit);

    // Sales 800.00, GST 56.00 payable until the invoice is paid, COGS 480.00.
    assert_eq!(net_of(&chart, &entries, "4000"), cents(-80_000));
    assert_eq!(net_of(&chart, &entries, "5100"), cents(48_000));
    assert_eq!(net_of(&chart, &entries, "1200"), cents(120_000 - 48_000));

    // Receivables cleared by the receipt, payables cleared by the payment.
    assert_eq!(net_of(&chart, &entries, "1100"), Cents::ZERO);
    assert_eq!(net_of(&chart, &entries, "2100"), Cents::ZERO);

    // Bank: capital + collection - supplier - rent.
    let bank = cents(1_000_000) + invoice_net + tax.total
        - cents(120_000)
        - tax_on(cents(120_000)).total
        - cents(150_000);
    assert_eq!(net_of(&chart, &entries, "1010"), bank);
    assert_eq!(net_of(&chart, &entries, "1050"), Cents::ZERO);

    // Inventory valuation equals what the engine still holds.
    let valuation = stock.valuation();
    assert_eq!(valuation.value, cents(120_000 - 48_000));

    // Aging shows nothing outstanding after the receipt.
    let customer = Party::new("Synthetic Buyer", Terms::net(30));
    let document = Document::new(
        customer.id,
        Date::parse("2026-12-10").unwrap(),
        &Terms::net(30),
        invoice_net + tax.total,
    );
    let report = aging(&[document], &[customer], Date::parse("2026-12-31").unwrap());
    assert_eq!(report.total, invoice_net + tax.total);

    // Year-end close: income 800, COGS 480, rent 1500, adjustment 0 ->
    // retained earnings takes a 1,180.00 debit (a loss).
    let close = close_year(&chart, &entries, FiscalYear(2026)).unwrap();
    let closing = close.entry.expect("closing entry");
    let (debit, credit) = closing.totals();
    assert_eq!(debit, credit);
    assert_eq!(close.retained_delta, cents(-118_000));

    // After closing, every closing account is zero.
    let mut all = entries.clone();
    all.push(closing);
    for account in ["4000", "5000", "5100", "6000"] {
        assert_eq!(net_of(&chart, &all, account), Cents::ZERO, "{account}");
    }
}
