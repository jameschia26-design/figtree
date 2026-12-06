//! Sales tax behaviour with synthetic jurisdictions.
use figtree_core::money::Cents;
use figtree_core::sales_tax::{tax_invoice, InvoiceLine, Jurisdiction, TaxCode, TaxError};

fn code(id: &str, rates: &[(&str, i32)]) -> TaxCode {
    let jurisdictions = rates
        .iter()
        .map(|(name, bp)| Jurisdiction::new(name, *bp).unwrap())
        .collect();
    TaxCode::new(id, id, jurisdictions).unwrap()
}

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

#[test]
fn single_jurisdiction_rounds_half_away_from_zero() {
    let tax = code("GST7", &[("GST", 700)]);
    assert_eq!(tax.tax_on(cents(100)), cents(7));
    // 5.00 * 7% = 0.35
    assert_eq!(tax.tax_on(cents(500)), cents(35));
    // 7.14 * 7% = 0.4998 -> 0.50
    assert_eq!(tax.tax_on(cents(714)), cents(50));
}

#[test]
fn two_jurisdictions_add_up() {
    let tax = code("ST8", &[("State", 600), ("City", 200)]);
    assert_eq!(tax.total_basis_points(), 800);
    assert_eq!(tax.tax_on(cents(1_000)), cents(80));
}

#[test]
fn invoice_separates_taxable_and_exempt() {
    let codes = vec![code("GST7", &[("GST", 700)])];
    let lines = vec![
        InvoiceLine {
            amount: cents(10_000),
            taxable: true,
            tax_code: None,
        },
        InvoiceLine {
            amount: cents(2_500),
            taxable: false,
            tax_code: None,
        },
    ];
    let out = tax_invoice(&codes, "GST7", &lines).unwrap();
    assert_eq!(out.taxable, cents(10_000));
    assert_eq!(out.exempt, cents(2_500));
    assert_eq!(out.total, cents(700));
    assert_eq!(out.by_jurisdiction, vec![("GST".to_string(), cents(700))]);
}

#[test]
fn line_override_uses_its_own_code() {
    let codes = vec![code("GST7", &[("GST", 700)]), code("EXPORT", &[("GST", 0)])];
    let lines = vec![InvoiceLine {
        amount: cents(50_000),
        taxable: true,
        tax_code: Some("EXPORT".to_string()),
    }];
    let out = tax_invoice(&codes, "GST7", &lines).unwrap();
    assert_eq!(out.total, Cents::ZERO);
    assert_eq!(out.taxable, cents(50_000));
}

#[test]
fn unknown_code_is_refused() {
    let codes = vec![code("GST7", &[("GST", 700)])];
    let lines = vec![InvoiceLine {
        amount: cents(100),
        taxable: true,
        tax_code: Some("NOPE".to_string()),
    }];
    assert_eq!(
        tax_invoice(&codes, "GST7", &lines),
        Err(TaxError::UnknownCode("NOPE".to_string()))
    );
}

#[test]
fn rates_outside_the_range_are_refused() {
    assert_eq!(
        Jurisdiction::new("Bad", 10_001),
        Err(TaxError::BadRate(10_001))
    );
    assert_eq!(Jurisdiction::new("Bad", -1), Err(TaxError::BadRate(-1)));
}

#[test]
fn empty_code_is_refused() {
    assert_eq!(
        TaxCode::new("EMPTY", "no jurisdictions", vec![]),
        Err(TaxError::NoJurisdictions("EMPTY".to_string()))
    );
}

#[test]
fn totals_match_the_sum_of_jurisdiction_parts() {
    let codes = vec![code("MIX", &[("State", 437), ("County", 125)])];
    let lines = vec![
        InvoiceLine {
            amount: cents(12_345),
            taxable: true,
            tax_code: None,
        },
        InvoiceLine {
            amount: cents(7_777),
            taxable: true,
            tax_code: None,
        },
    ];
    let out = tax_invoice(&codes, "MIX", &lines).unwrap();
    let sum: i64 = out.by_jurisdiction.iter().map(|(_, c)| c.cents()).sum();
    assert_eq!(sum, out.total.cents());
}
