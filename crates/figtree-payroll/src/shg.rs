//! Self-help group contributions: band tables, race and religion routing.
//!
//! Amounts are exact dollars in the reference app, so nothing is rounded here.
use crate::rates::Residency;
use figtree_core::money::Cents;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShgFund {
    Cdac,
    Sinda,
    Ecf,
    Mbmf,
}

impl ShgFund {
    pub fn code(self) -> &'static str {
        match self {
            ShgFund::Cdac => "CDAC",
            ShgFund::Sinda => "SINDA",
            ShgFund::Ecf => "ECF",
            ShgFund::Mbmf => "MBMF",
        }
    }

    pub fn from_code(code: &str) -> Option<ShgFund> {
        match code.trim().to_ascii_uppercase().as_str() {
            "CDAC" => Some(ShgFund::Cdac),
            "SINDA" => Some(ShgFund::Sinda),
            "ECF" => Some(ShgFund::Ecf),
            "MBMF" => Some(ShgFund::Mbmf),
            _ => None,
        }
    }

    pub fn table(self) -> &'static ShgTable {
        match self {
            ShgFund::Cdac => &CDAC,
            ShgFund::Sinda => &SINDA,
            ShgFund::Ecf => &ECF,
            ShgFund::Mbmf => &MBMF,
        }
    }
}

/// Inclusive upper bound on gross wages and the amount charged below it.
#[derive(Debug, Clone, Copy)]
pub struct ShgBand {
    pub up_to: Cents,
    pub amount: Cents,
}

#[derive(Debug, Clone, Copy)]
pub struct ShgTable {
    pub fund: ShgFund,
    pub bands: &'static [ShgBand],
    /// Amount charged above the last band.
    pub above: Cents,
}

impl ShgTable {
    pub fn for_gross(&self, gross: Cents) -> Cents {
        self.bands
            .iter()
            .find(|b| gross <= b.up_to)
            .map_or(self.above, |b| b.amount)
    }
}

const fn band(upto_cents: i64, amount_cents: i64) -> ShgBand {
    ShgBand {
        up_to: Cents::from_cents(upto_cents),
        amount: Cents::from_cents(amount_cents),
    }
}

pub static CDAC: ShgTable = ShgTable {
    fund: ShgFund::Cdac,
    bands: &[
        band(200_000, 50),
        band(350_000, 100),
        band(500_000, 150),
        band(750_000, 200),
    ],
    above: Cents::from_cents(300),
};

pub static SINDA: ShgTable = ShgTable {
    fund: ShgFund::Sinda,
    bands: &[
        band(100_000, 100),
        band(150_000, 300),
        band(250_000, 500),
        band(450_000, 700),
        band(750_000, 900),
        band(1_000_000, 1_200),
        band(1_500_000, 1_800),
    ],
    above: Cents::from_cents(3_000),
};

pub static ECF: ShgTable = ShgTable {
    fund: ShgFund::Ecf,
    bands: &[
        band(100_000, 200),
        band(150_000, 400),
        band(250_000, 600),
        band(400_000, 900),
        band(700_000, 1_200),
        band(1_000_000, 1_600),
    ],
    above: Cents::from_cents(2_000),
};

pub static MBMF: ShgTable = ShgTable {
    fund: ShgFund::Mbmf,
    bands: &[
        band(100_000, 300),
        band(200_000, 450),
        band(300_000, 650),
        band(400_000, 1_500),
        band(600_000, 1_950),
        band(800_000, 2_200),
        band(1_000_000, 2_400),
    ],
    above: Cents::from_cents(2_600),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShgOverride {
    /// Route by race and religion.
    Auto,
    /// Explicit opt-out.
    NoFund,
    Fund(ShgFund),
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ShgError {
    #[error("unsupported SHG override: {0}")]
    BadOverride(String),
}

impl ShgOverride {
    /// `nil`, blank and `auto` (any case) mean auto; `None` is the opt-out;
    /// a fund code forces that fund. Anything else is an error.
    pub fn parse(value: &str) -> Result<ShgOverride, ShgError> {
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
            return Ok(ShgOverride::Auto);
        }
        if trimmed.eq_ignore_ascii_case("none") {
            return Ok(ShgOverride::NoFund);
        }
        ShgFund::from_code(trimmed)
            .map(ShgOverride::Fund)
            .ok_or_else(|| ShgError::BadOverride(trimmed.to_string()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShgContribution {
    pub fund: Option<ShgFund>,
    pub amount: Cents,
}

const NO_FUND: ShgContribution = ShgContribution {
    fund: None,
    amount: Cents::ZERO,
};

fn contribution(shg_fund: ShgFund, gross: Cents) -> ShgContribution {
    ShgContribution {
        fund: Some(shg_fund),
        amount: shg_fund.table().for_gross(gross),
    }
}

/// Contribution for one employee-month. The decision order is the reference
/// app's and matters: an override outranks race, and religion outranks
/// citizenship.
pub fn calculate_shg(
    gross: Cents,
    residency: Residency,
    race: &str,
    religion: &str,
    override_: ShgOverride,
) -> ShgContribution {
    if gross.cents() <= 0 {
        return NO_FUND;
    }
    match override_ {
        ShgOverride::NoFund => return NO_FUND,
        ShgOverride::Fund(f) => return contribution(f, gross),
        ShgOverride::Auto => {}
    }
    if religion.trim().eq_ignore_ascii_case("muslim") {
        return contribution(ShgFund::Mbmf, gross);
    }
    if !residency.is_citizen_or_pr() {
        return NO_FUND;
    }
    match race.trim().to_ascii_lowercase().as_str() {
        "chinese" => contribution(ShgFund::Cdac, gross),
        "indian" => contribution(ShgFund::Sinda, gross),
        "eurasian" => contribution(ShgFund::Ecf, gross),
        _ => NO_FUND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_are_inclusive_upper_bounds() {
        assert_eq!(CDAC.for_gross(Cents::from_cents(500_000)).cents(), 150);
        assert_eq!(CDAC.for_gross(Cents::from_cents(500_001)).cents(), 200);
        assert_eq!(MBMF.for_gross(Cents::from_cents(200_000)).cents(), 450);
        assert_eq!(MBMF.for_gross(Cents::from_cents(200_001)).cents(), 650);
    }

    #[test]
    fn overrides_parse() {
        assert_eq!(ShgOverride::parse("").unwrap(), ShgOverride::Auto);
        assert_eq!(ShgOverride::parse("AUTO").unwrap(), ShgOverride::Auto);
        assert_eq!(ShgOverride::parse("None").unwrap(), ShgOverride::NoFund);
        assert_eq!(
            ShgOverride::parse("sinda").unwrap(),
            ShgOverride::Fund(ShgFund::Sinda)
        );
        assert!(ShgOverride::parse("CPF").is_err());
    }
}
