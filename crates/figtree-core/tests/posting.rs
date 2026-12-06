//! Document posting: every entry balances, discounts land on the right side.
use figtree_core::money::Cents;
use figtree_core::period::Period;
use figtree_core::posting::{
    ap_bill, ap_payment, ar_invoice, ar_receipt, cost_of_sales, inventory_adjustment,
    PostingAccounts, PostingError,
};
use figtree_core::sales_tax::{InvoiceLine, Jurisdiction, TaxBreakdown, TaxCode};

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

fn tax(total: i64) -> TaxBreakdown {
    TaxBreakdown {
        taxable: Cents::from_cents(total * 100),
        exempt: Cents::ZERO,
        by_jurisdiction: vec![("GST".into(), Cents::from_cents(total))],
        total: Cents::from_cents(total),
    }
}

fn period() -> Period {
    Period::new(2026, 12)
}

#[test]
fn invoice_debits_receivables_for_net_plus_tax() {
    let e = ar_invoice(
        &accounts(),
        "12/20/26",
        period(),
        "INV1",
        "Synthetic Customer",
        Cents::from_cents(100_000),
        &tax(700),
    )
    .unwrap();
    let (debit, credit) = e.totals();
    assert_eq!(debit, Cents::from_cents(100_700));
    assert_eq!(credit, Cents::from_cents(100_700));
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "1100" && r.debit.cents() == 100_700));
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "4000" && r.credit.cents() == 100_000));
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "2200" && r.credit.cents() == 700));
}

#[test]
fn invoice_without_tax_has_no_tax_row() {
    let e = ar_invoice(
        &accounts(),
        "12/20/26",
        period(),
        "INV2",
        "Synthetic Customer",
        Cents::from_cents(5_000),
        &tax(0),
    )
    .unwrap();
    assert_eq!(e.rows.len(), 2);
    assert!(e.rows.iter().all(|r| r.account != "2200"));
}

#[test]
fn a_zero_invoice_is_refused() {
    assert_eq!(
        ar_invoice(
            &accounts(),
            "12/20/26",
            period(),
            "INV3",
            "Synthetic Customer",
            Cents::ZERO,
            &tax(0)
        ),
        Err(PostingError::NotPositive(Cents::ZERO))
    );
}

#[test]
fn receipt_with_discount_clears_the_whole_invoice() {
    let e = ar_receipt(
        &accounts(),
        "12/25/26",
        period(),
        "RCT1",
        "Synthetic Customer",
        Cents::from_cents(98_000),
        Cents::from_cents(2_000),
    )
    .unwrap();
    let (debit, credit) = e.totals();
    assert_eq!(debit, credit);
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "1100" && r.credit.cents() == 100_000));
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "4900" && r.debit.cents() == 2_000));
}

#[test]
fn bill_to_inventory_debits_inventory_instead_of_purchases() {
    let e = ap_bill(
        &accounts(),
        "12/20/26",
        period(),
        "BILL1",
        "Synthetic Vendor",
        Cents::from_cents(20_000),
        &tax(0),
        true,
    )
    .unwrap();
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "1200" && r.debit.cents() == 20_000));
    assert!(e.rows.iter().all(|r| r.account != "5000"));
    let (debit, credit) = e.totals();
    assert_eq!(debit, credit);
}

#[test]
fn vendor_payment_takes_the_discount_from_payables() {
    let e = ap_payment(
        &accounts(),
        "12/28/26",
        period(),
        "PAY1",
        "Synthetic Vendor",
        Cents::from_cents(9_800),
        Cents::from_cents(200),
    )
    .unwrap();
    let (debit, credit) = e.totals();
    assert_eq!(debit, credit);
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "2100" && r.debit.cents() == 10_000));
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "4900" && r.credit.cents() == 200));
}

#[test]
fn inventory_adjustment_and_cost_of_sales_move_inventory() {
    let up = inventory_adjustment(
        &accounts(),
        "12/30/26",
        period(),
        "ADJ1",
        "Synthetic Item",
        Cents::from_cents(1_500),
    )
    .unwrap();
    assert!(up
        .rows
        .iter()
        .any(|r| r.account == "1200" && r.debit.cents() == 1_500));

    let down = inventory_adjustment(
        &accounts(),
        "12/30/26",
        period(),
        "ADJ2",
        "Synthetic Item",
        Cents::from_cents(-700),
    )
    .unwrap();
    assert!(down
        .rows
        .iter()
        .any(|r| r.account == "1200" && r.credit.cents() == 700));

    let cogs = cost_of_sales(
        &accounts(),
        "12/30/26",
        period(),
        "SO1",
        "Synthetic Item",
        Cents::from_cents(2_200),
    )
    .unwrap();
    assert!(cogs
        .rows
        .iter()
        .any(|r| r.account == "5100" && r.debit.cents() == 2_200));
    assert!(cogs
        .rows
        .iter()
        .any(|r| r.account == "1200" && r.credit.cents() == 2_200));
}

#[test]
fn tax_breakdown_from_the_tax_engine_posts_the_same_total() {
    let code = TaxCode::new("GST9", "GST", vec![Jurisdiction::new("GST", 900).unwrap()]).unwrap();
    let lines = vec![InvoiceLine {
        amount: Cents::from_cents(33_333),
        taxable: true,
        tax_code: None,
    }];
    let breakdown = figtree_core::sales_tax::tax_invoice(&[code], "GST9", &lines).unwrap();
    let e = ar_invoice(
        &accounts(),
        "12/20/26",
        period(),
        "INV9",
        "Synthetic Customer",
        Cents::from_cents(33_333),
        &breakdown,
    )
    .unwrap();
    // 33,333 * 9% = 2,999.97 -> 3,000.
    assert_eq!(breakdown.total, Cents::from_cents(3_000));
    let (debit, credit) = e.totals();
    assert_eq!(debit, Cents::from_cents(36_333));
    assert_eq!(credit, debit);
}
