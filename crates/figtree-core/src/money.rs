//! Exact money: signed integer cents. No floats anywhere near an amount.
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct Cents(i64);

impl Cents {
    pub const ZERO: Cents = Cents(0);

    pub const fn from_cents(c: i64) -> Self {
        Cents(c)
    }

    pub fn from_str_amount(s: &str) -> Result<Self, MoneyError> {
        let s = s.trim().replace([',', ' '], "");
        if s.is_empty() {
            return Err(MoneyError::Empty);
        }
        let (neg, digits) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s.as_str()),
        };
        let (whole, frac) = match digits.split_once('.') {
            Some((w, f)) => (w, f),
            None => (digits, ""),
        };
        if frac.len() > 2 {
            return Err(MoneyError::TooManyDecimals);
        }
        let whole: i64 = if whole.is_empty() {
            0
        } else {
            whole.parse().map_err(|_| MoneyError::Invalid)?
        };
        let mut cents = whole * 100;
        if !frac.is_empty() {
            let mut f: i64 = frac.parse().map_err(|_| MoneyError::Invalid)?;
            if frac.len() == 1 {
                f *= 10;
            }
            cents += f;
        }
        Ok(Cents(if neg { -cents } else { cents }))
    }

    pub const fn cents(self) -> i64 {
        self.0
    }

    /// Whole units of something priced at this amount, e.g. two of a $100 item.
    pub fn times(self, count: i64) -> Self {
        Cents(self.0.saturating_mul(count))
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Peachtree shows amounts as `1,250.00` with brackets never used; negatives
    /// carry a leading minus.
    pub fn display(self) -> String {
        let n = self.0;
        let sign = if n < 0 { "-" } else { "" };
        let a = n.unsigned_abs();
        let whole = a / 100;
        let frac = a % 100;
        let mut out = String::new();
        let digits = whole.to_string();
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(ch);
        }
        format!("{sign}{out}.{frac:02}")
    }
}

impl Add for Cents {
    type Output = Cents;
    fn add(self, o: Cents) -> Cents {
        Cents(self.0 + o.0)
    }
}
impl Sub for Cents {
    type Output = Cents;
    fn sub(self, o: Cents) -> Cents {
        Cents(self.0 - o.0)
    }
}
impl Neg for Cents {
    type Output = Cents;
    fn neg(self) -> Cents {
        Cents(-self.0)
    }
}
impl AddAssign for Cents {
    fn add_assign(&mut self, o: Cents) {
        self.0 += o.0;
    }
}
impl SubAssign for Cents {
    fn sub_assign(&mut self, o: Cents) {
        self.0 -= o.0;
    }
}
impl fmt::Display for Cents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MoneyError {
    #[error("amount is empty")]
    Empty,
    #[error("amount is not a number")]
    Invalid,
    #[error("more than two decimal places")]
    TooManyDecimals,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_like_peachtree() {
        assert_eq!(
            Cents::from_str_amount("1250").unwrap().display(),
            "1,250.00"
        );
        assert_eq!(
            Cents::from_str_amount("1250.5").unwrap().display(),
            "1,250.50"
        );
        assert_eq!(Cents::from_str_amount("0.07").unwrap().display(), "0.07");
        assert_eq!(
            Cents::from_str_amount("-1,234.56").unwrap().display(),
            "-1,234.56"
        );
        assert_eq!(Cents::from_str_amount(".5").unwrap().display(), "0.50");
        assert_eq!(
            Cents::from_str_amount("1000000").unwrap().display(),
            "1,000,000.00"
        );
    }

    #[test]
    fn rejects_bad_amounts() {
        assert_eq!(
            Cents::from_str_amount("1.234"),
            Err(MoneyError::TooManyDecimals)
        );
        assert_eq!(Cents::from_str_amount("abc"), Err(MoneyError::Invalid));
        assert_eq!(Cents::from_str_amount(""), Err(MoneyError::Empty));
    }

    #[test]
    fn arithmetic_is_exact() {
        let a = Cents::from_str_amount("0.10").unwrap();
        let b = Cents::from_str_amount("0.20").unwrap();
        assert_eq!((a + b).display(), "0.30");
        assert_eq!((b - a).display(), "0.10");
        assert_eq!((-a).display(), "-0.10");
    }
}
