//! Memorized transactions: schedule advance, generation and balance checks.
use figtree_core::journal::JournalRow;
use figtree_core::money::Cents;
use figtree_core::period::Period;
use figtree_core::recurring::{Frequency, RecurringError, Template};

fn rows() -> Vec<JournalRow> {
    vec![
        JournalRow::debit("6000", "Rent", Cents::from_cents(120_000)),
        JournalRow::credit("1010", "Rent", Cents::from_cents(120_000)),
    ]
}

fn period_of(_date: &str) -> Period {
    Period::new(2026, 12)
}

#[test]
fn monthly_advance_clamps_to_the_end_of_a_short_month() {
    assert_eq!(
        Frequency::Monthly.advance("01/31/26"),
        Some("02/28/26".into())
    );
    assert_eq!(
        Frequency::Monthly.advance("02/28/24"),
        Some("03/28/24".into())
    );
    assert_eq!(
        Frequency::Monthly.advance("12/15/26"),
        Some("01/15/27".into())
    );
}

#[test]
fn weekly_quarterly_and_yearly_steps() {
    assert_eq!(
        Frequency::Weekly.advance("12/28/26"),
        Some("01/04/27".into())
    );
    assert_eq!(
        Frequency::Quarterly.advance("11/30/26"),
        Some("02/28/27".into())
    );
    assert_eq!(
        Frequency::Yearly.advance("02/29/24"),
        Some("02/28/25".into())
    );
}

#[test]
fn a_template_generates_and_moves_on() {
    let mut t = Template::new("Rent", "MEMO1", Frequency::Monthly, "01/05/26", rows()).unwrap();
    let first = t.generate(period_of).unwrap();
    assert_eq!(first.date, "01/05/26");
    assert_eq!(first.rows.len(), 2);
    assert_eq!(t.next_date, "02/05/26");
    assert_eq!(t.generated, 1);
    let second = t.generate(period_of).unwrap();
    assert_eq!(second.date, "02/05/26");
    assert_eq!(t.generated, 2);
}

#[test]
fn bulk_generation_stops_at_the_cut_off_date() {
    let mut t = Template::new("Rent", "MEMO1", Frequency::Monthly, "01/05/26", rows()).unwrap();
    let made = t.generate_until("03/31/26", period_of).unwrap();
    assert_eq!(made.len(), 3);
    assert_eq!(t.next_date, "04/05/26");
}

#[test]
fn an_unbalanced_template_is_refused() {
    let bad = vec![JournalRow::debit("6000", "Rent", Cents::from_cents(100))];
    assert_eq!(
        Template::new("Bad", "M0", Frequency::Monthly, "01/05/26", bad),
        Err(RecurringError::Unbalanced(Cents::from_cents(100)))
    );
}

#[test]
fn an_empty_template_and_a_bad_date_are_refused() {
    assert_eq!(
        Template::new("Empty", "M0", Frequency::Monthly, "01/05/26", vec![]),
        Err(RecurringError::Empty)
    );
    assert_eq!(
        Template::new("Bad date", "M0", Frequency::Monthly, "31/01/26", rows()),
        Err(RecurringError::BadDate("31/01/26".into()))
    );
}

#[test]
fn due_on_compares_calendar_dates_not_strings() {
    let t = Template::new("Rent", "MEMO1", Frequency::Monthly, "09/10/26", rows()).unwrap();
    assert!(t.due_on("09/10/26"));
    assert!(t.due_on("12/01/26"));
    assert!(!t.due_on("09/09/26"));
}
