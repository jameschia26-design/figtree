//! Part-month proration for joiners and leavers.
//!
//! The basis is Mon-Fri working days in the pay period, minus public holidays.
//! The leave daily rate uses `/26` instead; the two are deliberately different
//! (see the spec, question 9).
use crate::dates::{working_days, CivilDate};
use crate::round::round_cents_of;
use figtree_core::money::Cents;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proration {
    pub total_days: u32,
    pub worked_days: u32,
    /// True only when the employee worked fewer days than the period has.
    pub applied: bool,
    pub details: String,
}

impl Proration {
    /// Prorated monthly basic, to the cent.
    pub fn basic(&self, monthly_basic: Cents) -> Cents {
        self.apply(monthly_basic)
    }

    /// Prorates one allowance row, rounded to the cent like a display row.
    pub fn apply(&self, amount: Cents) -> Cents {
        if !self.applied || self.total_days == 0 {
            return amount;
        }
        round_cents_of(
            i128::from(amount.cents()) * i128::from(self.worked_days),
            i128::from(self.total_days),
        )
    }
}

/// Prorates a month. The period is the calendar month or a custom run range;
/// `joined` and `left` clamp the days actually worked. A full month keeps the
/// stored basic untouched.
pub fn prorate(
    period: (CivilDate, CivilDate),
    joined: Option<CivilDate>,
    left: Option<CivilDate>,
    holidays: &[CivilDate],
) -> Proration {
    let (start, end) = period;
    let total_days = working_days(start, end, holidays);
    let from = joined.unwrap_or(start).max(start);
    let to = left.unwrap_or(end).min(end);
    let worked_days = if to < from {
        0
    } else {
        working_days(from, to, holidays)
    };
    let applied = worked_days < total_days;
    let details = if applied {
        format!("Prorated: {worked_days}/{total_days} working days worked.")
    } else {
        String::new()
    };
    Proration {
        total_days,
        worked_days,
        applied,
        details,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn march() -> (CivilDate, CivilDate) {
        (CivilDate::new(2026, 3, 1), CivilDate::new(2026, 3, 31))
    }

    #[test]
    fn half_month_joiner_is_prorated() {
        let p = prorate(march(), Some(CivilDate::new(2026, 3, 16)), None, &[]);
        assert_eq!(p.worked_days, 12);
        assert_eq!(p.total_days, 22);
        assert_eq!(p.basic(Cents::from_cents(260_000)).cents(), 141_818);
    }

    #[test]
    fn a_full_month_is_not_prorated() {
        let p = prorate(march(), None, None, &[]);
        assert!(!p.applied);
        assert_eq!(p.basic(Cents::from_cents(260_000)).cents(), 260_000);
        assert!(p.details.is_empty());
    }
}
