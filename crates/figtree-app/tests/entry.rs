//! Journal entry logic: running totals, post rules and period derivation.
//! No rendering here; the window is exercised by the shell.
use figtree_app::entry::{self, EntryError, JournalDraft};
use figtree_core::account::{AccountType, Chart};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::CompanyInfo;
use uuid::Uuid;

fn chart() -> Chart {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1000", "Synthetic Cash", AccountType::Cash),
        ("3000", "Synthetic Capital", AccountType::EquityDoesntClose),
        (
            "3100",
            "Synthetic Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .unwrap();
    }
    chart
}

fn company(fiscal_start_month: u8) -> CompanyInfo {
    CompanyInfo {
        id: Uuid::new_v4(),
        name: "SYNTHETIC PARITY FIXTURE".into(),
        fiscal_start_month,
        current_year: 2026,
        current_month: 12,
        accrual: true,
        realtime_posting: true,
    }
}

fn balanced_draft(date: &str) -> JournalDraft {
    let mut draft = JournalDraft::new();
    draft.date = date.into();
    draft.description = "Synthetic entry".into();
    draft.lines[0].account = "1000".into();
    draft.lines[0].description = "Synthetic entry".into();
    draft.lines[0].debit = "1,250.00".into();
    draft.lines[1].account = "3000".into();
    draft.lines[1].description = "Synthetic entry".into();
    draft.lines[1].credit = "1,250.00".into();
    draft
}

fn january_periods() -> PeriodSettings {
    PeriodSettings::new(1, Period::new(2026, 12))
}

#[test]
fn totals_and_out_of_balance_track_each_side() {
    let mut draft = JournalDraft::new();
    draft.lines[0].debit = "1,250.00".into();
    draft.lines[1].credit = "40".into();
    assert_eq!(
        draft.totals(),
        (Cents::from_cents(125_000), Cents::from_cents(4_000))
    );
    assert_eq!(draft.out_of_balance().display(), "1,210.00");
    draft.lines[2].credit = "1,210.00".into();
    assert!(draft.out_of_balance().is_zero());
}

#[test]
fn blank_lines_are_ignored_when_posting() {
    let mut draft = balanced_draft("12/05/26");
    // The ten starting lines are blank; add one more explicit blank row.
    draft.add_line();
    let entry = entry::post(&draft, &chart(), &company(1), &january_periods()).unwrap();
    assert_eq!(entry.rows.len(), 2);
    assert_eq!(entry.rows[0].debit.display(), "1,250.00");
    assert_eq!(entry.rows[1].credit.display(), "1,250.00");
}

#[test]
fn unbalanced_draft_is_refused_with_the_difference() {
    let mut draft = balanced_draft("12/05/26");
    draft.lines[1].credit = "1,200.00".into();
    let err = entry::post(&draft, &chart(), &company(1), &january_periods()).unwrap_err();
    let difference = Cents::from_str_amount("50.00").unwrap();
    assert_eq!(err, EntryError::OutOfBalance(difference));
    assert!(err.to_string().contains("out-of-balance by 50.00"));
}

#[test]
fn a_line_with_both_sides_or_neither_is_refused() {
    let mut both = balanced_draft("12/05/26");
    both.lines[0].credit = "10.00".into();
    assert_eq!(
        both.validate(&chart()).unwrap_err(),
        EntryError::BothSides { line: 1 }
    );

    let mut neither = balanced_draft("12/05/26");
    neither.lines[0].debit.clear();
    assert_eq!(
        neither.validate(&chart()).unwrap_err(),
        EntryError::NoAmount { line: 1 }
    );
}

#[test]
fn invalid_amount_text_is_a_typed_error_not_a_panic() {
    let mut draft = balanced_draft("12/05/26");
    draft.lines[0].debit = "twelve fifty".into();
    assert_eq!(
        draft.validate(&chart()).unwrap_err(),
        EntryError::BadAmount {
            line: 1,
            field: "debit",
            text: "twelve fifty".into(),
        }
    );
    // The running total still renders instead of unwrapping.
    assert_eq!(draft.totals().0, Cents::ZERO);
}

#[test]
fn a_closed_period_is_refused() {
    let draft = balanced_draft("12/05/25");
    let err = entry::post(&draft, &chart(), &company(1), &january_periods()).unwrap_err();
    assert!(matches!(err, EntryError::ClosedPeriod { .. }));
    assert!(err
        .to_string()
        .contains("prior to the Figtree Current Accounting Period"));
}

#[test]
fn the_period_follows_the_fiscal_year_start_on_both_sides() {
    let periods = PeriodSettings::new(7, Period::new(2025, 12));
    let before = entry::post(&balanced_draft("06/30/26"), &chart(), &company(7), &periods).unwrap();
    assert_eq!(before.period, Period::new(2025, 12));
    let after = entry::post(&balanced_draft("07/01/26"), &chart(), &company(7), &periods).unwrap();
    assert_eq!(after.period, Period::new(2026, 1));
}

#[test]
fn posting_twice_creates_two_distinct_entries() {
    let draft = balanced_draft("12/05/26");
    let first = entry::post(&draft, &chart(), &company(1), &january_periods()).unwrap();
    let second = entry::post(&draft, &chart(), &company(1), &january_periods()).unwrap();
    assert_ne!(first.id, second.id);
    assert!(first.id != Uuid::nil() && second.id != Uuid::nil());
}

#[test]
fn refusals_use_the_extracted_wording() {
    // spec/strings.json 8114, 8116 and 8115.
    assert_eq!(
        EntryError::OutOfBalance(Cents::from_cents(1_210)).to_string(),
        "An out-of-balance transaction cannot be posted. The transaction is out-of-balance by 12.10."
    );
    assert_eq!(
        EntryError::NoAccount("9999".into()).to_string(),
        "9999 is an invalid account.  This account may not be used for posting."
    );
    assert_eq!(
        EntryError::InactiveAccount("1000".into()).to_string(),
        "1000 is an invalid account.  This account may not be used for posting."
    );
    let refusal = EntryError::ClosedPeriod {
        date: "12/05/25".into(),
        period: Period::new(2025, 12),
    }
    .to_string();
    assert!(
        refusal.starts_with("A transaction dated prior to the Figtree Current Accounting Period")
    );
    assert!(refusal.ends_with("so that it includes 12/05/25."));
}
