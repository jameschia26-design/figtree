//! The Tax Liability Report in its Singapore form, from capture p-475.
use figtree_core::money::Cents;
use figtree_reports::tax::{tax_liability, TaxRow};

fn row() -> TaxRow {
    TaxRow {
        employee_id: "SYN-E1".into(),
        employee: "Synthetic Employee".into(),
        gross: Cents::from_cents(300_000),
        cpf_employee: Cents::from_cents(60_000),
        cpf_employer: Cents::from_cents(51_000),
        sdl: Cents::from_cents(1_125),
        shg_employee: Cents::from_cents(100),
        shg_employer: Cents::ZERO,
    }
}

#[test]
fn the_report_keeps_the_captured_frame_and_prints_the_statutory_figures() {
    let text = tax_liability(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[row()],
    )
    .render_text()
    .lines
    .join("\n");
    for title in [
        "Tax Liability Report",
        "Employee ID",
        "Adj Gross",
        "CPF",
        "SDL",
        "SHG",
        "Total",
        "CPF Total",
        "SDL Total",
        "SHG Total",
        "Employer Total",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("3,000.00"), "{text}");
}

#[test]
fn the_employer_total_adds_the_employer_side_only() {
    let text = tax_liability("C", "For the Period", &[row()])
        .render_text()
        .lines
        .join("\n");
    // 510.00 employer CPF plus 11.25 SDL.
    assert!(text.contains("521.25"), "{text}");
}

#[test]
fn an_empty_report_prints_the_reference_message() {
    let text = tax_liability("C", "For the Period", &[])
        .render_text()
        .lines
        .join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
}
