//! Effective-dated statutory tables: CPF, SDL and the residency vocabulary.
//!
//! Rates are basis points so no decimal dependency is needed. Tables are
//! newest-first and selected by "newest row whose start is not after the pay
//! period", the reference app's `GetCpfParams` / `GetSdlParams` rule. A period
//! before the oldest row gets the oldest row.
use figtree_core::money::Cents;

/// Annual additional-wage ceiling. Every table row uses 102,000.
pub const AW_ANNUAL_CEILING: Cents = Cents::from_cents(10_200_000);

/// What the employee is, for CPF and SHG purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Residency {
    Citizen,
    PrYear1,
    PrYear2,
    PrYear3Plus,
    EmploymentPass,
    SPass,
    WorkPermit,
    /// Blank, typo or any other status: fails closed to "no CPF".
    Foreigner,
}

impl Residency {
    /// Citizens and every PR year are inside the CPF/SHG net.
    pub fn is_citizen_or_pr(self) -> bool {
        matches!(
            self,
            Residency::Citizen | Residency::PrYear1 | Residency::PrYear2 | Residency::PrYear3Plus
        )
    }

    /// EP, S Pass and Work Permit holders pay no CPF at all.
    pub fn cpf_exempt(self) -> bool {
        matches!(
            self,
            Residency::EmploymentPass | Residency::SPass | Residency::WorkPermit
        )
    }
}

/// PR year from the SPR approval date: under 12 months is year 1, under 24 is
/// year 2, otherwise year 3 and above. A future SPR date falls into year 1.
pub fn pr_residency_from_spr(spr: (i32, u32), period: (i32, u32)) -> Residency {
    let diff = (period.0 - spr.0) * 12 + (period.1 as i32 - spr.1 as i32);
    if diff < 12 {
        Residency::PrYear1
    } else if diff < 24 {
        Residency::PrYear2
    } else {
        Residency::PrYear3Plus
    }
}

/// Inclusive age band. The reference app uses `payroll year - birth year` and
/// ignores the birthday, so 55 means "55 or younger".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeBand {
    UpTo55,
    UpTo56To60,
    UpTo61To65,
    UpTo66To70,
    Over70,
}

impl AgeBand {
    pub fn from_years(years: i32) -> Self {
        if years <= 55 {
            AgeBand::UpTo55
        } else if years <= 60 {
            AgeBand::UpTo56To60
        } else if years <= 65 {
            AgeBand::UpTo61To65
        } else if years <= 70 {
            AgeBand::UpTo66To70
        } else {
            AgeBand::Over70
        }
    }

    pub fn index(self) -> usize {
        match self {
            AgeBand::UpTo55 => 0,
            AgeBand::UpTo56To60 => 1,
            AgeBand::UpTo61To65 => 2,
            AgeBand::UpTo66To70 => 3,
            AgeBand::Over70 => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpfRate {
    pub employer_bp: i32,
    pub employee_bp: i32,
}

/// One effective-dated CPF table: ceilings plus the three rate sets.
#[derive(Debug, Clone, Copy)]
pub struct CpfTable {
    pub effective_from: (i32, u32),
    pub ow_ceiling: Cents,
    pub aw_annual_ceiling: Cents,
    pub standard: [CpfRate; 5],
    pub pr_year1: [CpfRate; 5],
    pub pr_year2: [CpfRate; 5],
}

impl CpfTable {
    /// Newest table that starts on or before the period; older periods get the
    /// oldest table.
    pub fn for_period(year: i32, month: u32) -> &'static CpfTable {
        CPF_TABLES
            .iter()
            .rev()
            .find(|t| t.effective_from <= (year, month))
            .unwrap_or(&CPF_TABLES[0])
    }

    /// Rates for the residency. PRs who opted into full rates use `standard`.
    pub fn rates(&self, residency: Residency, band: AgeBand) -> CpfRate {
        let idx = band.index();
        match residency {
            Residency::PrYear1 => self.pr_year1[idx],
            Residency::PrYear2 => self.pr_year2[idx],
            _ => self.standard[idx],
        }
    }
}

const fn cpf_rate(employer_bp: i32, employee_bp: i32) -> CpfRate {
    CpfRate {
        employer_bp,
        employee_bp,
    }
}

/// Oldest-first tables; selection walks them newest-first.
pub const CPF_TABLES: [CpfTable; 4] = [
    CpfTable {
        effective_from: (2020, 1),
        ow_ceiling: Cents::from_cents(600_000),
        aw_annual_ceiling: AW_ANNUAL_CEILING,
        standard: [
            cpf_rate(1700, 2000),
            cpf_rate(1450, 1500),
            cpf_rate(1100, 950),
            cpf_rate(900, 750),
            cpf_rate(750, 500),
        ],
        pr_year1: [
            cpf_rate(400, 500),
            cpf_rate(400, 500),
            cpf_rate(350, 350),
            cpf_rate(350, 250),
            cpf_rate(350, 250),
        ],
        pr_year2: [
            cpf_rate(900, 1500),
            cpf_rate(750, 850),
            cpf_rate(600, 600),
            cpf_rate(500, 500),
            cpf_rate(500, 250),
        ],
    },
    CpfTable {
        effective_from: (2024, 1),
        ow_ceiling: Cents::from_cents(680_000),
        aw_annual_ceiling: AW_ANNUAL_CEILING,
        standard: [
            cpf_rate(1700, 2000),
            cpf_rate(1500, 1600),
            cpf_rate(1150, 1050),
            cpf_rate(900, 750),
            cpf_rate(750, 500),
        ],
        pr_year1: [
            cpf_rate(400, 500),
            cpf_rate(400, 500),
            cpf_rate(350, 350),
            cpf_rate(350, 250),
            cpf_rate(350, 250),
        ],
        pr_year2: [
            cpf_rate(900, 1500),
            cpf_rate(800, 900),
            cpf_rate(650, 650),
            cpf_rate(500, 500),
            cpf_rate(500, 250),
        ],
    },
    CpfTable {
        effective_from: (2025, 1),
        ow_ceiling: Cents::from_cents(740_000),
        aw_annual_ceiling: AW_ANNUAL_CEILING,
        standard: [
            cpf_rate(1700, 2000),
            cpf_rate(1550, 1700),
            cpf_rate(1200, 1150),
            cpf_rate(900, 750),
            cpf_rate(750, 500),
        ],
        pr_year1: [
            cpf_rate(400, 500),
            cpf_rate(400, 500),
            cpf_rate(350, 350),
            cpf_rate(350, 250),
            cpf_rate(350, 250),
        ],
        pr_year2: [
            cpf_rate(900, 1500),
            cpf_rate(850, 950),
            cpf_rate(700, 700),
            cpf_rate(500, 500),
            cpf_rate(500, 250),
        ],
    },
    CpfTable {
        effective_from: (2026, 1),
        ow_ceiling: Cents::from_cents(800_000),
        aw_annual_ceiling: AW_ANNUAL_CEILING,
        standard: [
            cpf_rate(1700, 2000),
            cpf_rate(1600, 1800),
            cpf_rate(1250, 1250),
            cpf_rate(900, 750),
            cpf_rate(750, 500),
        ],
        pr_year1: [
            cpf_rate(400, 500),
            cpf_rate(400, 500),
            cpf_rate(350, 350),
            cpf_rate(350, 250),
            cpf_rate(350, 250),
        ],
        pr_year2: [
            cpf_rate(900, 1500),
            cpf_rate(900, 1000),
            cpf_rate(750, 750),
            cpf_rate(500, 500),
            cpf_rate(500, 250),
        ],
    },
];

/// Skills Development Levy. One row since 2020; the stored max wage is kept for
/// completeness because the levy cap does the same job.
#[derive(Debug, Clone, Copy)]
pub struct SdlTable {
    pub effective_from: (i32, u32),
    pub rate_bp: i32,
    pub min_levy: Cents,
    pub max_levy: Cents,
    pub max_wage: Cents,
}

pub const SDL_TABLES: [SdlTable; 1] = [SdlTable {
    effective_from: (2020, 1),
    rate_bp: 25,
    min_levy: Cents::from_cents(200),
    max_levy: Cents::from_cents(1_125),
    max_wage: Cents::from_cents(450_000),
}];

pub fn sdl_table(year: i32, month: u32) -> &'static SdlTable {
    SDL_TABLES
        .iter()
        .find(|t| t.effective_from <= (year, month))
        .unwrap_or(&SDL_TABLES[SDL_TABLES.len() - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_select_newest_row_not_after_the_period() {
        assert_eq!(CpfTable::for_period(2026, 1).ow_ceiling.cents(), 800_000);
        assert_eq!(CpfTable::for_period(2025, 12).ow_ceiling.cents(), 740_000);
        assert_eq!(CpfTable::for_period(2024, 6).ow_ceiling.cents(), 680_000);
        assert_eq!(CpfTable::for_period(2019, 12).ow_ceiling.cents(), 600_000);
        assert_eq!(CpfTable::for_period(2030, 5).ow_ceiling.cents(), 800_000);
    }

    #[test]
    fn pr_years_count_from_the_spr_date() {
        assert_eq!(
            pr_residency_from_spr((2025, 7), (2026, 1)),
            Residency::PrYear1
        );
        assert_eq!(
            pr_residency_from_spr((2024, 6), (2026, 1)),
            Residency::PrYear2
        );
        assert_eq!(
            pr_residency_from_spr((2024, 1), (2026, 1)),
            Residency::PrYear3Plus
        );
        assert_eq!(
            pr_residency_from_spr((2023, 1), (2026, 1)),
            Residency::PrYear3Plus
        );
        assert_eq!(
            pr_residency_from_spr((2027, 1), (2026, 1)),
            Residency::PrYear1
        );
    }
}
