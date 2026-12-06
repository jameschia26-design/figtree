//! CPF: OW/AW split, ceilings and the graduation rounding.
//!
//! Three roundings, in this order, and they are not interchangeable:
//! employee CPF is floored to whole dollars, the total CPF is rounded to the
//! cent (ties toward +Inf), and employer CPF is the residual `total - employee`.
use crate::rates::{AgeBand, CpfRate, CpfTable, Residency};
use crate::round::{floor_div, round_half_up_div};
use figtree_core::money::Cents;

/// Wages below or at this subject amount are exempt from CPF entirely.
const CPF_EXEMPT_SUBJECT: Cents = Cents::from_cents(5_000);
/// Graduation step: up to 500 the employee pays nothing, the employer pays full.
const GRADUATION_LOW: i128 = 50_000;
const GRADUATION_HIGH: i128 = 75_000;

#[derive(Debug, Clone)]
pub struct CpfRequest {
    pub residency: Residency,
    /// A PR who opted into full rates is charged on the standard set.
    pub pr_full_cpf_opt_in: bool,
    pub birth_year: i32,
    pub period_year: i32,
    pub period_month: u32,
    /// Basic + OT + allowances, net of allowed unpaid leave.
    pub ow_wages: Cents,
    /// Bonus + non-claim adjustments. Claims are never AW.
    pub aw_wages: Cents,
    /// Earlier months of the same year for this employee.
    pub ytd_ow_subject: Cents,
    pub ytd_aw_paid: Cents,
}

/// One wage stream's CPF.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CpfAmount {
    pub subject: Cents,
    pub employee: Cents,
    pub employer: Cents,
    pub total: Cents,
}

#[derive(Debug, Clone)]
pub struct CpfBreakdown {
    pub ow: CpfAmount,
    pub aw: CpfAmount,
    /// Bonus spread over the remaining months of the year, to the cent.
    pub aw_allocated: Cents,
    /// The part of that spread actually chargeable after the annual ceiling.
    pub aw_paid: Cents,
    pub age_band: AgeBand,
    pub rates: CpfRate,
    pub table_effective_from: (i32, u32),
    /// EP, S Pass, Work Permit and unknown statuses pay nothing.
    pub exempt: bool,
}

impl CpfBreakdown {
    pub fn employee_total(&self) -> Cents {
        self.ow.employee + self.aw.employee
    }

    pub fn employer_total(&self) -> Cents {
        self.ow.employer + self.aw.employer
    }

    pub fn total(&self) -> Cents {
        self.ow.total + self.aw.total
    }
}

/// Months left in the year including this one, never below one.
fn aw_months_remaining(month: u32) -> i64 {
    (13 - i64::from(month)).max(1)
}

/// Employee floor, total round, employer residual — per amount.
fn cpf_for_amount(subject: Cents, rate: CpfRate) -> CpfAmount {
    let w = i128::from(subject.cents().max(0));
    if w <= CPF_EXEMPT_SUBJECT.cents() as i128 {
        return CpfAmount {
            subject,
            ..CpfAmount::default()
        };
    }

    let er = i128::from(rate.employer_bp);
    let ee = i128::from(rate.employee_bp);
    // Numerators are in cents with an implicit denominator of 10,000.
    let (employee_num, total_num) = if w <= GRADUATION_LOW {
        // Employee pays nothing; the employer still pays the full rate.
        (0, er * w)
    } else if w <= GRADUATION_HIGH {
        let employee_num = 3 * ee * (w - GRADUATION_LOW);
        (employee_num, er * w + employee_num)
    } else {
        (ee * w, (er + ee) * w)
    };

    let employee = Cents::from_cents((floor_div(employee_num, 10_000 * 100) * 100) as i64);
    let total = Cents::from_cents(round_half_up_div(total_num, 10_000) as i64);
    let employer = Cents::from_cents((total.cents() - employee.cents()).max(0));
    CpfAmount {
        subject,
        employee,
        employer,
        total,
    }
}

/// Full monthly CPF: OW first, then the AW share of the annual ceiling.
pub fn calculate_cpf(req: &CpfRequest) -> CpfBreakdown {
    let table = CpfTable::for_period(req.period_year, req.period_month);
    let band = AgeBand::from_years(req.period_year - req.birth_year);
    let exempt = req.residency.cpf_exempt() || !req.residency.is_citizen_or_pr();
    let rates = if req.residency.is_citizen_or_pr() && !req.pr_full_cpf_opt_in {
        // PR years have their own graduated sets; citizens use standard.
        table.rates(req.residency, band)
    } else {
        table.rates(Residency::Citizen, band)
    };

    let mut breakdown = CpfBreakdown {
        ow: CpfAmount::default(),
        aw: CpfAmount::default(),
        aw_allocated: Cents::ZERO,
        aw_paid: Cents::ZERO,
        age_band: band,
        rates,
        table_effective_from: table.effective_from,
        exempt,
    };
    if exempt {
        return breakdown;
    }

    let ow_subject = Cents::from_cents(req.ow_wages.cents().clamp(0, table.ow_ceiling.cents()));
    breakdown.ow = cpf_for_amount(ow_subject, rates);

    // AW room: the annual ceiling less OW already paid this year, this month's
    // OW, and AW already paid this year.
    let months = aw_months_remaining(req.period_month);
    let allocated = Cents::from_cents(round_half_up_div(
        i128::from(req.aw_wages.cents().max(0)),
        i128::from(months),
    ) as i64);
    let room = (table.aw_annual_ceiling - req.ytd_ow_subject - ow_subject - req.ytd_aw_paid)
        .cents()
        .max(0);
    let aw_subject = Cents::from_cents(allocated.cents().min(room));

    breakdown.aw_allocated = allocated;
    breakdown.aw_paid = aw_subject;
    breakdown.aw = cpf_for_amount(aw_subject, rates);
    breakdown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rates::AW_ANNUAL_CEILING;

    fn req(ow: Cents, aw: Cents) -> CpfRequest {
        CpfRequest {
            residency: Residency::Citizen,
            pr_full_cpf_opt_in: false,
            birth_year: 1990,
            period_year: 2026,
            period_month: 1,
            ow_wages: ow,
            aw_wages: aw,
            ytd_ow_subject: Cents::ZERO,
            ytd_aw_paid: Cents::ZERO,
        }
    }

    #[test]
    fn aw_ceiling_is_annual() {
        assert_eq!(AW_ANNUAL_CEILING.cents(), 10_200_000);
    }

    #[test]
    fn standard_month_matches_the_worked_example() {
        let out = calculate_cpf(&req(Cents::from_cents(550_000), Cents::ZERO));
        assert_eq!(out.ow.employee.cents(), 110_000);
        assert_eq!(out.ow.employer.cents(), 93_500);
        assert_eq!(out.ow.total.cents(), 203_500);
    }
}
