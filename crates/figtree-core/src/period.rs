//! Accounting periods: 12 monthly periods per fiscal year, two fiscal years
//! open at a time (Peachtree's rule as shown by Change Accounting Period).
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FiscalYear(pub i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Period {
    pub year: FiscalYear,
    /// 1..=12, matching Peachtree's period numbering.
    pub month: u8,
}

impl Period {
    pub fn new(year: i32, month: u8) -> Self {
        Self {
            year: FiscalYear(year),
            month,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodSettings {
    /// Calendar month in which the fiscal year starts (1 = January).
    pub fiscal_start_month: u8,
    pub current: Period,
    /// Peachtree keeps the current year and the following year open.
    pub open_years: Vec<FiscalYear>,
}

impl PeriodSettings {
    pub fn new(fiscal_start_month: u8, current: Period) -> Self {
        Self {
            fiscal_start_month,
            current,
            open_years: vec![current.year, FiscalYear(current.year.0 + 1)],
        }
    }

    pub fn is_open(&self, period: Period) -> bool {
        self.open_years.contains(&period.year)
            && (1..=12).contains(&period.month)
            && (period.year > self.current.year
                || (period.year == self.current.year && period.month <= self.current.month))
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PeriodError {
    #[error("period {period:?} is closed")]
    Closed { period: Period },
    #[error("month must be between 1 and 12")]
    BadMonth,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_and_next_year_are_open_up_to_the_current_period() {
        let s = PeriodSettings::new(1, Period::new(2026, 12));
        assert!(s.is_open(Period::new(2026, 1)));
        assert!(s.is_open(Period::new(2026, 12)));
        assert!(s.is_open(Period::new(2027, 1)));
        assert!(!s.is_open(Period::new(2028, 1)));
        assert!(!s.is_open(Period::new(2025, 12)));
    }

    #[test]
    fn months_before_the_current_one_in_the_current_year_are_open() {
        let s = PeriodSettings::new(1, Period::new(2026, 3));
        assert!(s.is_open(Period::new(2026, 2)));
        assert!(!s.is_open(Period::new(2026, 4)));
    }
}
