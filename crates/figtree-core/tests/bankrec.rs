//! Bank reconciliation: clearing, adjustments and the balance gate.
use figtree_core::bankrec::{Reconciliation, RegisterLine};
use figtree_core::money::Cents;
use uuid::Uuid;

fn line(date: &str, cents: i64, cleared: bool) -> RegisterLine {
    RegisterLine {
        id: Uuid::new_v4(),
        date: date.to_string(),
        amount: Cents::from_cents(cents),
        cleared,
    }
}

#[test]
fn clears_everything_on_or_before_the_statement_date() {
    let mut rec = Reconciliation::new("1010", "2026-12-31", Cents::from_cents(5_000));
    rec.add_line(line("2026-12-01", 10_000, false));
    rec.add_line(line("2027-01-04", -2_000, false));
    rec.clear_through_statement_date();
    let result = rec.evaluate();
    assert_eq!(result.cleared_total, Cents::from_cents(10_000));
    assert_eq!(result.outstanding.len(), 1);
    assert_eq!(result.difference, Cents::from_cents(-5_000));
    assert!(!result.balanced);
}

#[test]
fn a_balanced_reconciliation_finishes() {
    let mut rec = Reconciliation::new("1010", "2026-12-31", Cents::from_cents(8_000));
    rec.add_line(line("2026-12-20", 8_000, true));
    let done = rec.finish().unwrap();
    assert!(done.balanced);
    assert!(done.outstanding.is_empty());
}

#[test]
fn an_unbalanced_reconciliation_is_refused_with_the_difference() {
    let mut rec = Reconciliation::new("1010", "2026-12-31", Cents::from_cents(8_000));
    rec.add_line(line("2026-12-20", 7_500, true));
    match rec.finish() {
        Err(e) => assert!(e.to_string().contains("5.00")),
        Ok(_) => panic!("unbalanced reconciliation must not finish"),
    }
}

#[test]
fn service_charge_and_interest_adjust_the_difference() {
    let mut rec = Reconciliation::new("1010", "2026-12-31", Cents::from_cents(9_500));
    rec.add_line(line("2026-12-20", 10_000, true));
    rec.add_service_charge("Bank fee", Cents::from_cents(300));
    rec.add_interest("Interest", Cents::from_cents(200));
    let result = rec.evaluate();
    assert_eq!(result.difference, Cents::from_cents(-400));
    assert!(!result.balanced);
}

#[test]
fn unclearing_a_line_puts_it_back_to_outstanding() {
    let mut rec = Reconciliation::new("1010", "2026-12-31", Cents::from_cents(100));
    let l = line("2026-12-20", 100, true);
    let id = l.id;
    rec.add_line(l);
    assert!(rec.evaluate().balanced);
    rec.uncleared(id);
    assert_eq!(rec.evaluate().outstanding, vec![id]);
}

#[test]
fn clear_and_unclear_ignore_unknown_ids() {
    let mut rec = Reconciliation::new("1010", "2026-12-31", Cents::from_cents(0));
    rec.clear(Uuid::new_v4());
    rec.uncleared(Uuid::new_v4());
    assert!(rec.evaluate().balanced);
}
