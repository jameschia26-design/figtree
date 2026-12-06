//! Budgets: period amounts, comparison and the share of budget used.
use figtree_core::budget::{Budget, BudgetError};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use uuid::Uuid;

fn entry(month: u8, rows: Vec<JournalRow>) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: format!("12/{:02}/26", month),
        period: Period::new(2026, month),
        reference: "B1".into(),
        description: "synthetic".into(),
        reversing: false,
        rows,
        posted: true,
    }
}

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

#[test]
fn set_get_and_year_fill() {
    let mut b = Budget::new();
    b.set("6000", 3, cents(1_000)).unwrap();
    assert_eq!(b.get("6000", 3), cents(1_000));
    assert_eq!(b.get("6000", 4), Cents::ZERO);
    b.set_year("7000", cents(500));
    assert_eq!(b.get("7000", 1), cents(500));
    assert_eq!(b.get("7000", 12), cents(500));
    assert_eq!(b.period_total(3), cents(1_500));
    assert_eq!(b.period_total(12), cents(500));
}

#[test]
fn a_period_outside_the_year_is_refused() {
    let mut b = Budget::new();
    assert_eq!(b.set("6000", 0, cents(1)), Err(BudgetError::BadPeriod(0)));
    assert_eq!(b.set("6000", 13, cents(1)), Err(BudgetError::BadPeriod(13)));
}

#[test]
fn compare_uses_the_signed_net_of_the_period() {
    let mut b = Budget::new();
    b.set("6000", 12, cents(10_000)).unwrap();
    let entries = vec![
        entry(
            12,
            vec![
                JournalRow::debit("6000", "rent", cents(12_000)),
                JournalRow::credit("1010", "rent", cents(12_000)),
            ],
        ),
        entry(
            11,
            vec![
                JournalRow::debit("6000", "rent", cents(99_000)),
                JournalRow::credit("1010", "rent", cents(99_000)),
            ],
        ),
    ];
    let lines = b.compare(&entries, 12);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].actual, cents(12_000));
    assert_eq!(lines[0].variance, cents(2_000));
    assert_eq!(lines[0].used_basis_points, 12_000);
}

#[test]
fn a_zero_budget_reports_no_percentage() {
    let mut b = Budget::new();
    b.set("6000", 12, Cents::ZERO).unwrap();
    let entries = vec![entry(
        12,
        vec![JournalRow::debit("6000", "rent", cents(50))],
    )];
    let lines = b.compare(&entries, 12);
    assert_eq!(lines[0].used_basis_points, 0);
    assert_eq!(lines[0].variance, cents(50));
}

#[test]
fn income_budget_against_credit_activity() {
    let mut b = Budget::new();
    b.set_year("4000", cents(-100_000));
    let entries = vec![entry(
        6,
        vec![
            JournalRow::debit("1100", "sale", cents(80_000)),
            JournalRow::credit("4000", "sale", cents(80_000)),
        ],
    )];
    let lines = b.compare(&entries, 6);
    let line = lines.iter().find(|l| l.account == "4000").unwrap();
    assert_eq!(line.actual, cents(-80_000));
    assert_eq!(line.variance, cents(20_000));
    assert_eq!(line.used_basis_points, 8_000);
}

#[test]
fn unposted_entries_are_ignored() {
    let mut b = Budget::new();
    b.set("6000", 12, cents(1_000)).unwrap();
    let mut e = entry(12, vec![JournalRow::debit("6000", "rent", cents(500))]);
    e.posted = false;
    let lines = b.compare(&[e], 12);
    assert_eq!(lines[0].actual, Cents::ZERO);
}
