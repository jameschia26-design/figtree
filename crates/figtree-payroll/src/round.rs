//! Money roundings, all rational and integer: no floats.
//!
//! The reference app computes in JavaScript numbers, so "round to the cent"
//! means `Math.round`: ties go toward positive infinity, and `round(-2.5)` is
//! `-2`. Every helper here reproduces that exactly.
use figtree_core::money::Cents;

/// Floor division for a positive denominator (Rust `div_euclid` == floor).
pub(crate) fn floor_div(num: i128, den: i128) -> i128 {
    debug_assert!(den > 0);
    num.div_euclid(den)
}

/// `Math.round(num / den)`, ties toward positive infinity.
pub(crate) fn round_half_up_div(num: i128, den: i128) -> i128 {
    debug_assert!(den > 0);
    (2 * num + den).div_euclid(2 * den)
}

/// An amount in cents times a rate in basis points, to the cent.
pub fn round_bp(amount: Cents, basis_points: i32) -> Cents {
    Cents::from_cents(round_half_up_div(
        i128::from(amount.cents()) * i128::from(basis_points),
        10_000,
    ) as i64)
}

/// Whole dollars, down (`floorDollar`). Callers pass values already to the
/// cent, so no second rounding is needed.
pub fn floor_dollar(amount: Cents) -> Cents {
    Cents::from_cents(amount.cents().div_euclid(100) * 100)
}

/// Whole dollars, up (`ceilDollar`).
pub fn ceil_dollar(amount: Cents) -> Cents {
    Cents::from_cents(-(-amount.cents()).div_euclid(100) * 100)
}

/// Round a rational amount in cents to the nearest cent, ties toward +Inf.
pub(crate) fn round_cents_of(num: i128, den: i128) -> Cents {
    Cents::from_cents(round_half_up_div(num, den) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ties_go_toward_positive_infinity() {
        assert_eq!(round_half_up_div(5, 2), 3); // 2.5 -> 3
        assert_eq!(round_half_up_div(-5, 2), -2); // -2.5 -> -2
        assert_eq!(round_half_up_div(-1, 2), 0); // -0.5 -> 0
        assert_eq!(round_half_up_div(1, 2), 1);
    }

    #[test]
    fn dollars_round_the_stated_way() {
        assert_eq!(floor_dollar(Cents::from_cents(12_399)).cents(), 12_300);
        assert_eq!(ceil_dollar(Cents::from_cents(12_301)).cents(), 12_400);
        assert_eq!(ceil_dollar(Cents::from_cents(12_300)).cents(), 12_300);
        assert_eq!(floor_dollar(Cents::from_cents(0)).cents(), 0);
    }

    #[test]
    fn basis_points_round_like_the_reference() {
        // 1234.56 at 7% = 86.4192
        assert_eq!(round_bp(Cents::from_cents(123_456), 700).cents(), 8_642);
        // 3.00 at 0.25% = 0.75 cents -> 1 cent
        assert_eq!(round_bp(Cents::from_cents(300), 25).cents(), 1);
    }
}
