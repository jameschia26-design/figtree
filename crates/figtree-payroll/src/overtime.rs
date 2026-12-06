//! Overtime, rest-day and public-holiday pay.
//!
//! Full-time hourly rate is `12 * basic / (52 * weekly hours)` and the leave
//! daily rate is `12 * basic / (52 * days a week)`. They are not the same
//! divisor and neither is derived from the other. Hours are carried in
//! thousandths so a half hour is exact.
use crate::round::{round_cents_of, round_half_up_div};
use figtree_core::money::Cents;

/// Which bucket an OT line belongs to; the multiplier is the whole rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtKind {
    Normal,
    OffDay,
    RestDay,
    PublicHoliday,
    PublicHolidayExcess,
    PartTimeWeekday,
    PartTimeWeekend,
    PartTimePublicHoliday,
    PartTimePublicHolidayExcess,
}

impl OtKind {
    /// Flat multipliers in basis points. Normal-day OT is 1.5x for everyone;
    /// there is no 72-hour pay cap, only a warning.
    pub fn multiplier_bp(self) -> i32 {
        match self {
            OtKind::RestDay | OtKind::PublicHoliday | OtKind::PartTimePublicHoliday => 20_000,
            OtKind::PublicHolidayExcess => 30_000,
            OtKind::Normal
            | OtKind::OffDay
            | OtKind::PartTimeWeekday
            | OtKind::PartTimeWeekend
            | OtKind::PartTimePublicHolidayExcess => 15_000,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            OtKind::Normal => "OT - 1.5x (Normal)",
            OtKind::OffDay => "OT - 1.5x (Off-day)",
            OtKind::RestDay => "OT - 2.0x (Rest-day)",
            OtKind::PublicHoliday => "OT - 2.0x (PH)",
            OtKind::PublicHolidayExcess => "OT - 3.0x (PH Excess)",
            OtKind::PartTimeWeekday => "OT - 1.5x (Weekday)",
            OtKind::PartTimeWeekend => "OT - 1.5x (Weekend)",
            OtKind::PartTimePublicHoliday => "PH Pay 2.0x",
            OtKind::PartTimePublicHolidayExcess => "PH OT 1.5x",
        }
    }
}

/// Basic pay per hour, to the cent, for display and for part-time conversions.
pub fn hourly_rate(monthly_basic: Cents, weekly_hours_centi: i64) -> Cents {
    if weekly_hours_centi <= 0 {
        return Cents::ZERO;
    }
    round_cents_of(
        i128::from(monthly_basic.cents()) * 12 * 100,
        52 * i128::from(weekly_hours_centi),
    )
}

/// OT pay from the stored monthly basic. One rounding at the end of the line.
pub fn ot_pay(
    monthly_basic: Cents,
    weekly_hours_centi: i64,
    hours_milli: i64,
    kind: OtKind,
) -> Cents {
    if weekly_hours_centi <= 0 || hours_milli <= 0 {
        return Cents::ZERO;
    }
    // 12 * basic * hours * multiplier / (52 * weekly hours)
    round_cents_of(
        i128::from(monthly_basic.cents())
            * 12
            * i128::from(hours_milli)
            * i128::from(kind.multiplier_bp()),
        52 * i128::from(weekly_hours_centi) * 100_000,
    )
}

/// OT pay for part-time staff, whose stored basic is already an hourly rate.
pub fn part_time_ot_pay(hourly_rate: Cents, hours_milli: i64, kind: OtKind) -> Cents {
    if hours_milli <= 0 {
        return Cents::ZERO;
    }
    round_cents_of(
        i128::from(hourly_rate.cents())
            * i128::from(hours_milli)
            * i128::from(kind.multiplier_bp()),
        10_000_000,
    )
}

/// Days a week, from weekly hours over the standard day, clamped to 1..=6.
pub fn days_per_week(weekly_hours_centi: i64, std_hours_centi: i64) -> i64 {
    if std_hours_centi <= 0 {
        return 1;
    }
    round_half_up_div(i128::from(weekly_hours_centi), i128::from(std_hours_centi)).clamp(1, 6)
        as i64
}

/// Gross daily rate for leave and PH-in-lieu: `basic / 26` at 44h and 8h a day.
pub fn daily_rate(monthly_basic: Cents, weekly_hours_centi: i64, std_hours_centi: i64) -> Cents {
    round_cents_of(
        i128::from(monthly_basic.cents()) * 12,
        52 * i128::from(days_per_week(weekly_hours_centi, std_hours_centi)),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PhPay {
    /// Hours up to the standard day at 2.0x.
    pub base: Cents,
    /// Hours beyond it, at 3.0x full-time or 1.5x part-time.
    pub excess: Cents,
}

impl PhPay {
    pub fn total(&self) -> Cents {
        self.base + self.excess
    }
}

/// A full-time public holiday: 2.0x to the standard day, 3.0x beyond it.
pub fn ph_pay_full_time(
    monthly_basic: Cents,
    weekly_hours_centi: i64,
    std_hours_milli: i64,
    worked_hours_milli: i64,
) -> PhPay {
    let worked = worked_hours_milli.max(0);
    let std = std_hours_milli.max(0);
    PhPay {
        base: ot_pay(
            monthly_basic,
            weekly_hours_centi,
            worked.min(std),
            OtKind::PublicHoliday,
        ),
        excess: ot_pay(
            monthly_basic,
            weekly_hours_centi,
            (worked - std).max(0),
            OtKind::PublicHolidayExcess,
        ),
    }
}

/// A part-time public holiday: 2.0x to the standard day, 1.5x beyond it.
pub fn ph_pay_part_time(
    hourly_rate: Cents,
    std_hours_milli: i64,
    worked_hours_milli: i64,
) -> PhPay {
    let worked = worked_hours_milli.max(0);
    let std = std_hours_milli.max(0);
    PhPay {
        base: part_time_ot_pay(hourly_rate, worked.min(std), OtKind::PartTimePublicHoliday),
        excess: part_time_ot_pay(
            hourly_rate,
            (worked - std).max(0),
            OtKind::PartTimePublicHolidayExcess,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_clamp_like_the_reference() {
        assert_eq!(days_per_week(4_400, 800), 6);
        assert_eq!(days_per_week(2_000, 800), 3);
        assert_eq!(days_per_week(0, 800), 1);
    }

    #[test]
    fn worked_ph_splits_at_the_standard_day() {
        let pay = ph_pay_full_time(Cents::from_cents(260_000), 4_400, 8_000, 10_000);
        assert_eq!(pay.base.cents(), 21_818);
        assert_eq!(pay.excess.cents(), 8_182);
        assert_eq!(pay.total().cents(), 30_000);
    }
}
