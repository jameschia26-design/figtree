//! Skills Development Levy: flat rate, floor and cap, employer cost only.
use crate::rates::sdl_table;
use crate::round::round_cents_of;
use figtree_core::money::Cents;

/// SDL on gross wages. Every employee is charged, whatever the citizenship;
/// the levy is never deducted from the employee.
pub fn calculate_sdl(gross: Cents, period_year: i32, period_month: u32) -> Cents {
    let table = sdl_table(period_year, period_month);
    if gross.cents() <= 0 {
        return Cents::ZERO;
    }
    // Exact levy in cents, scaled by 10,000 so the clamp can be compared
    // without rounding first.
    let scaled = i128::from(gross.cents()) * i128::from(table.rate_bp);
    let min = i128::from(table.min_levy.cents()) * 10_000;
    let max = i128::from(table.max_levy.cents()) * 10_000;
    round_cents_of(scaled.clamp(min, max), 10_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_and_cap_bite() {
        let month = (2026, 1);
        assert_eq!(
            calculate_sdl(Cents::from_cents(50_000), month.0, month.1).cents(),
            200
        );
        assert_eq!(
            calculate_sdl(Cents::from_cents(450_000), month.0, month.1).cents(),
            1_125
        );
        assert_eq!(
            calculate_sdl(Cents::from_cents(0), month.0, month.1).cents(),
            0
        );
    }
}
