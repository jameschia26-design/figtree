//! Sales tax: tax codes, jurisdictions and the rounding rule the reference uses.
//!
//! Peachtree keeps a tax code per customer with up to two jurisdictions and
//! rounds tax to the cent on the invoice total, not per line. Rates are basis
//! points so nothing here needs floating point.
use crate::money::Cents;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TaxError {
    #[error("tax rate {0} basis points is outside 0..=10000")]
    BadRate(i32),
    #[error("tax code {0} has no jurisdictions")]
    NoJurisdictions(String),
    #[error("unknown tax code {0}")]
    UnknownCode(String),
}

/// Amount in cents times basis points, rounded half away from zero.
fn tax_at(taxable: Cents, basis_points: i32) -> Cents {
    let scaled = i128::from(taxable.cents()) * i128::from(basis_points);
    let whole = scaled / 10_000;
    let rest = scaled % 10_000;
    let rounded = if rest.abs() * 2 >= 10_000 {
        whole + scaled.signum()
    } else {
        whole
    };
    Cents::from_cents(rounded as i64)
}

/// One taxing authority: a name and a rate in hundredths of a percent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Jurisdiction {
    pub name: String,
    pub basis_points: i32,
}

impl Jurisdiction {
    pub fn new(name: &str, basis_points: i32) -> Result<Self, TaxError> {
        if !(0..=10_000).contains(&basis_points) {
            return Err(TaxError::BadRate(basis_points));
        }
        Ok(Self {
            name: name.to_string(),
            basis_points,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxCode {
    pub id: String,
    pub description: String,
    pub jurisdictions: Vec<Jurisdiction>,
    pub inactive: bool,
}

impl TaxCode {
    pub fn new(
        id: &str,
        description: &str,
        jurisdictions: Vec<Jurisdiction>,
    ) -> Result<Self, TaxError> {
        if jurisdictions.is_empty() {
            return Err(TaxError::NoJurisdictions(id.to_string()));
        }
        Ok(Self {
            id: id.to_string(),
            description: description.to_string(),
            jurisdictions,
            inactive: false,
        })
    }

    pub fn total_basis_points(&self) -> i32 {
        self.jurisdictions.iter().map(|j| j.basis_points).sum()
    }

    /// Tax on a taxable amount, rounded half away from zero to the cent.
    pub fn tax_on(&self, taxable: Cents) -> Cents {
        tax_at(taxable, self.total_basis_points())
    }
}

/// One line as entered: amount, whether it is taxable, and an optional
/// override for the line's tax code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceLine {
    pub amount: Cents,
    pub taxable: bool,
    pub tax_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxBreakdown {
    pub taxable: Cents,
    pub exempt: Cents,
    /// Tax per jurisdiction, in the code's order, for the taxable total.
    pub by_jurisdiction: Vec<(String, Cents)>,
    pub total: Cents,
}

/// Taxes an invoice total. The customer's code applies to every taxable line
/// unless the line names its own.
pub fn tax_invoice(
    codes: &[TaxCode],
    customer_code: &str,
    lines: &[InvoiceLine],
) -> Result<TaxBreakdown, TaxError> {
    let mut taxable = Cents::ZERO;
    let mut exempt = Cents::ZERO;
    let mut per_code: Vec<(String, Cents)> = Vec::new();

    for line in lines {
        if !line.taxable {
            exempt += line.amount;
            continue;
        }
        let id = line.tax_code.as_deref().unwrap_or(customer_code);
        let code = codes
            .iter()
            .find(|c| c.id == id && !c.inactive)
            .ok_or_else(|| TaxError::UnknownCode(id.to_string()))?;
        taxable += line.amount;
        match per_code.iter_mut().find(|(n, _)| n == &code.id) {
            Some((_, total)) => *total += line.amount,
            None => per_code.push((code.id.clone(), line.amount)),
        }
    }

    let mut by_jurisdiction: Vec<(String, Cents)> = Vec::new();
    let mut total = Cents::ZERO;
    for (code_id, amount) in per_code {
        let code = codes
            .iter()
            .find(|c| c.id == code_id)
            .expect("checked above");
        for j in &code.jurisdictions {
            let part = code.tax_on_for(j, amount);
            total += part;
            match by_jurisdiction.iter_mut().find(|(n, _)| n == &j.name) {
                Some((_, sum)) => *sum += part,
                None => by_jurisdiction.push((j.name.clone(), part)),
            }
        }
    }

    Ok(TaxBreakdown {
        taxable,
        exempt,
        by_jurisdiction,
        total,
    })
}

impl TaxCode {
    /// Tax for one jurisdiction alone, same rounding rule as `tax_on`.
    pub fn tax_on_for(&self, jurisdiction: &Jurisdiction, taxable: Cents) -> Cents {
        tax_at(taxable, jurisdiction.basis_points)
    }
}
