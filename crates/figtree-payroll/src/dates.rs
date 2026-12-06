//! Civil dates without a date dependency.
//!
//! Payroll only needs day arithmetic, day of week, and "is this a Monday to
//! Friday working day"; a civil-date conversion is enough for that.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CivilDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl CivilDate {
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        CivilDate { year, month, day }
    }

    /// Strict `YYYY-MM-DD`, the only shape the reference app stores.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split('-');
        let year = parts.next()?.parse().ok()?;
        let month: u32 = parts.next()?.parse().ok()?;
        let day: u32 = parts.next()?.parse().ok()?;
        if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        Some(CivilDate { year, month, day })
    }

    /// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
    pub fn to_days(self) -> i64 {
        let y = i64::from(if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        });
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        CivilDate {
            year: (y + i64::from(month <= 2)) as i32,
            month,
            day,
        }
    }

    /// 0 = Sunday .. 6 = Saturday.
    pub fn weekday(self) -> u32 {
        (self.to_days() + 4).rem_euclid(7) as u32
    }

    pub fn is_weekend(self) -> bool {
        matches!(self.weekday(), 0 | 6)
    }

    pub fn next(self) -> Self {
        CivilDate::from_days(self.to_days() + 1)
    }
}

/// Mon-Fri days in `start..=end`, minus the holidays that fall in the range.
pub fn working_days(start: CivilDate, end: CivilDate, holidays: &[CivilDate]) -> u32 {
    if end < start {
        return 0;
    }
    let mut count = 0;
    let mut day = start;
    while day <= end {
        if !day.is_weekend() && !holidays.contains(&day) {
            count += 1;
        }
        day = day.next();
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_orders() {
        let d = CivilDate::parse("2026-03-16").unwrap();
        assert_eq!(d, CivilDate::new(2026, 3, 16));
        assert!(CivilDate::parse("2026-13-01").is_none());
        assert!(CivilDate::parse("16-03-2026").is_none());
        assert!(CivilDate::parse("2026-03-16x").is_none());
    }

    #[test]
    fn weekdays_and_round_trip_hold() {
        // 2026-03-16 is a Monday; 2026-03-01 a Sunday.
        assert_eq!(CivilDate::new(2026, 3, 16).weekday(), 1);
        assert_eq!(CivilDate::new(2026, 3, 1).weekday(), 0);
        assert!(CivilDate::new(2026, 3, 1).is_weekend());
        for d in [
            CivilDate::new(1970, 1, 1),
            CivilDate::new(2026, 3, 16),
            CivilDate::new(1999, 12, 31),
        ] {
            assert_eq!(CivilDate::from_days(d.to_days()), d);
        }
    }

    #[test]
    fn march_2026_has_22_working_days() {
        let start = CivilDate::new(2026, 3, 1);
        let end = CivilDate::new(2026, 3, 31);
        assert_eq!(working_days(start, end, &[]), 22);
        assert_eq!(working_days(start, end, &[CivilDate::new(2026, 3, 17)]), 21);
    }
}
