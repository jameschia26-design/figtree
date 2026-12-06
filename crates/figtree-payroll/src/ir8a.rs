//! IR8A year-to-date totals.
//!
//! Wage cells are floored to whole dollars, CPF and donation cells are
//! ceilinged, and the donations column excludes MBMF, which has its own cell.
use crate::round::{ceil_dollar, floor_dollar};
use crate::shg::ShgFund;
use figtree_core::money::Cents;

/// One approved payroll month, already locked. Only the cells IR8A needs.
#[derive(Debug, Clone, Copy)]
pub struct Ir8aMonth {
    pub basic_paid: Cents,
    pub ot_pay: Cents,
    pub ph_in_lieu: Cents,
    pub bonus: Cents,
    pub allowances: Cents,
    /// Non-claim additions; these land in the allowances cell.
    pub additions: Cents,
    pub annual_leave_encashment: Cents,
    pub employee_cpf: Cents,
    pub shg_fund: Option<ShgFund>,
    pub shg_amount: Cents,
    /// Appendix 8A benefits-in-kind.
    pub benefits_in_kind: Cents,
    /// Appendix 8B share-option gains.
    pub share_option_gains: Cents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ir8aTotals {
    pub gross_salary: Cents,
    pub bonus: Cents,
    pub allowances: Cents,
    pub annual_leave_encashment: Cents,
    pub employee_cpf: Cents,
    /// CDAC, SINDA and ECF contributions plus SHG-classified deductions.
    pub donations: Cents,
    pub mbmf: Cents,
    pub appendix_8a_total: Cents,
    pub appendix_8b_total: Cents,
}

impl Ir8aTotals {
    pub fn from_months(months: &[Ir8aMonth]) -> Self {
        let sum = |f: fn(&Ir8aMonth) -> Cents| {
            Cents::from_cents(months.iter().map(|m| f(m).cents()).sum())
        };
        let shg = |wanted: fn(ShgFund) -> bool| {
            Cents::from_cents(
                months
                    .iter()
                    .filter(|m| m.shg_fund.is_some_and(wanted))
                    .map(|m| m.shg_amount.cents())
                    .sum(),
            )
        };

        Ir8aTotals {
            gross_salary: floor_dollar(sum(|m| m.basic_paid + m.ot_pay + m.ph_in_lieu)),
            bonus: floor_dollar(sum(|m| m.bonus)),
            allowances: floor_dollar(sum(|m| m.allowances + m.additions)),
            annual_leave_encashment: floor_dollar(sum(|m| m.annual_leave_encashment)),
            employee_cpf: ceil_dollar(sum(|m| m.employee_cpf)),
            donations: ceil_dollar(shg(|f| f != ShgFund::Mbmf)),
            mbmf: ceil_dollar(shg(|f| f == ShgFund::Mbmf)),
            appendix_8a_total: floor_dollar(sum(|m| m.benefits_in_kind)),
            appendix_8b_total: floor_dollar(sum(|m| m.share_option_gains)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month() -> Ir8aMonth {
        Ir8aMonth {
            basic_paid: Cents::from_cents(260_000),
            ot_pay: Cents::from_cents(3_005),
            ph_in_lieu: Cents::ZERO,
            bonus: Cents::from_cents(120_000),
            allowances: Cents::from_cents(10_000),
            additions: Cents::from_cents(5_000),
            annual_leave_encashment: Cents::ZERO,
            employee_cpf: Cents::from_cents(49_999),
            shg_fund: Some(ShgFund::Cdac),
            shg_amount: Cents::from_cents(150),
            benefits_in_kind: Cents::ZERO,
            share_option_gains: Cents::ZERO,
        }
    }

    #[test]
    fn wage_cells_floor_and_statutory_cells_ceil() {
        let t = Ir8aTotals::from_months(&[month()]);
        assert_eq!(t.gross_salary.cents(), 263_000);
        assert_eq!(t.bonus.cents(), 120_000);
        assert_eq!(t.allowances.cents(), 15_000);
        assert_eq!(t.employee_cpf.cents(), 50_000);
        assert_eq!(t.donations.cents(), 200);
    }
}
