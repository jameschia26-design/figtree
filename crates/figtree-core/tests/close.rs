//! Year-end close behaviour, all figures synthetic.
use figtree_core::account::{Account, AccountType, Chart};
use figtree_core::close::{close_year, CloseError};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{FiscalYear, Period};
use uuid::Uuid;

fn account(number: &str, kind: AccountType) -> Account {
    Account {
        id: Uuid::new_v4(),
        number: number.to_string(),
        description: number.to_string(),
        kind,
        inactive: false,
    }
}

fn chart() -> Chart {
    let mut chart = Chart::default();
    for (number, kind) in [
        ("1000", AccountType::Cash),
        ("1100", AccountType::AccountsReceivable),
        ("4000", AccountType::Income),
        ("5000", AccountType::CostOfSales),
        ("6000", AccountType::Expenses),
        ("8000", AccountType::EquityGetsClosed),
        ("8100", AccountType::EquityRetainedEarnings),
        ("8200", AccountType::EquityDoesntClose),
    ] {
        chart.add(account(number, kind)).unwrap();
    }
    chart
}

fn entry(year: i32, rows: Vec<JournalRow>) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: format!("{year}-06-30"),
        period: Period::new(year, 6),
        reference: "T1".to_string(),
        description: "synthetic".to_string(),
        reversing: false,
        rows,
        posted: true,
    }
}

fn book() -> Vec<JournalEntry> {
    vec![
        // Sale of 1,250.00, cost 500.00, expense 200.00, owner draw in a
        // closing equity account 50.00.
        entry(
            2026,
            vec![
                JournalRow::debit("1100", "sale", Cents::from_cents(125_000)),
                JournalRow::credit("4000", "sale", Cents::from_cents(125_000)),
                JournalRow::debit("5000", "cost", Cents::from_cents(50_000)),
                JournalRow::credit("1000", "cost", Cents::from_cents(50_000)),
                JournalRow::debit("6000", "rent", Cents::from_cents(20_000)),
                JournalRow::credit("1000", "rent", Cents::from_cents(20_000)),
                JournalRow::debit("8000", "draw", Cents::from_cents(5_000)),
                JournalRow::credit("1000", "draw", Cents::from_cents(5_000)),
            ],
        ),
    ]
}

#[test]
fn closes_income_cost_and_expense_into_retained_earnings() {
    let chart = chart();
    let close = close_year(&chart, &book(), FiscalYear(2026)).unwrap();
    // 1,250 income - 500 cost - 200 expense - 50 closing equity = 500 credit.
    assert_eq!(close.retained_delta, Cents::from_cents(50_000));
    let entry = close.entry.expect("closing entry");
    let (debit, credit) = entry.totals();
    assert_eq!(debit, credit);
    assert_eq!(debit, Cents::from_cents(125_000));
    assert!(entry.rows.iter().any(|r| r.account == "8100"));
    assert_eq!(close.closed.len(), 4);
}

#[test]
fn closing_entry_zeroes_every_closing_account() {
    let chart = chart();
    let mut posted = book();
    let close = close_year(&chart, &posted, FiscalYear(2026)).unwrap();
    posted.push(close.entry.clone().unwrap());
    for number in ["4000", "5000", "6000", "8000"] {
        let total: i64 = posted
            .iter()
            .flat_map(|e| e.rows.iter())
            .filter(|r| r.account == number)
            .map(|r| r.debit.cents() - r.credit.cents())
            .sum();
        assert_eq!(total, 0, "account {number} should be zero after close");
    }
    let retained: i64 = posted
        .iter()
        .flat_map(|e| e.rows.iter())
        .filter(|r| r.account == "8100")
        .map(|r| r.credit.cents() - r.debit.cents())
        .sum();
    assert_eq!(retained, 50_000);
}

#[test]
fn non_closing_equity_and_balance_sheet_accounts_are_untouched() {
    let chart = chart();
    let close = close_year(&chart, &book(), FiscalYear(2026)).unwrap();
    let numbers: Vec<&str> = close.closed.iter().map(|(n, _)| n.as_str()).collect();
    assert!(!numbers.contains(&"8200"));
    assert!(!numbers.contains(&"1100"));
}

#[test]
fn a_year_with_no_activity_posts_nothing() {
    let chart = chart();
    let close = close_year(&chart, &book(), FiscalYear(2027)).unwrap();
    assert!(close.entry.is_none());
    assert_eq!(close.retained_delta, Cents::ZERO);
}

#[test]
fn closing_without_retained_earnings_is_refused() {
    let mut chart = Chart::default();
    chart.add(account("4000", AccountType::Income)).unwrap();
    let err = close_year(&chart, &book(), FiscalYear(2026)).unwrap_err();
    assert_eq!(err, CloseError::MissingAccount("Equity-Retained Earnings"));
}

#[test]
fn a_lossing_year_debits_retained_earnings() {
    let chart = chart();
    let loss = vec![entry(
        2026,
        vec![
            JournalRow::debit("6000", "rent", Cents::from_cents(30_000)),
            JournalRow::credit("1000", "rent", Cents::from_cents(30_000)),
        ],
    )];
    let close = close_year(&chart, &loss, FiscalYear(2026)).unwrap();
    assert_eq!(close.retained_delta, Cents::from_cents(-30_000));
    let entry = close.entry.unwrap();
    let retained = entry.rows.iter().find(|r| r.account == "8100").unwrap();
    assert_eq!(retained.debit, Cents::from_cents(30_000));
    assert_eq!(retained.credit, Cents::ZERO);
}
