//! Payroll report layouts, from captures p-465, p-471 and p-477. The statutory
//! columns are Singapore's, in the reference's own column positions.
use figtree_core::money::Cents;
use figtree_reports::lists::{payroll_earnings, payroll_register, PayrollLine};

fn amount(text: &str) -> Cents {
    Cents::from_str_amount(text).expect("amount")
}

fn line() -> PayrollLine {
    PayrollLine {
        employee_id: "E001".into(),
        employee: "Synthetic Employee".into(),
        masked: String::new(),
        reference: "PR-1".into(),
        date: "12/31/26".into(),
        pay_type: "Salary".into(),
        hours: String::new(),
        pay_amount: amount("3,000.00"),
        amount: amount("3,000.00"),
        gross: amount("3,000.00"),
        cpf_employee: amount("600.00"),
        cpf_employer: amount("510.00"),
        sdl: amount("2.25"),
        shg_employee: amount("1.00"),
        net: amount("2,399.00"),
    }
}

#[test]
fn the_payroll_register_prints_the_captured_columns_with_singapore_statutory_ones() {
    let report = payroll_register(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[line()],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Payroll Register",
        "Pay Type",
        "Pay Hr",
        "Pay Amt",
        "Gross",
        "CPF_Employee",
        "CPF_Employer",
        "SDL",
        "SHG_Employee",
        "Net_Pay",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("E001"), "{text}");
    assert!(text.contains("600.00"), "{text}");
}

#[test]
fn the_earnings_reports_print_the_employee_and_the_statutory_amounts() {
    for title in ["Current Earnings Report", "Yearly Earnings Report"] {
        let report = payroll_earnings(
            "SYNTHETIC PARITY FIXTURE",
            title,
            "For the Period From Dec 1, 2026 to Dec 31, 2026",
            &[line()],
        );
        let text = report.render_text().lines.join("\n");
        assert!(text.contains(title), "{text}");
        assert!(text.contains("CPF_Employee"), "{text}");
        assert!(text.contains("2,399.00"), "{text}");
    }
}

#[test]
fn an_empty_payroll_report_prints_the_reference_message() {
    let report = payroll_register(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[],
    );
    let text = report.render_text().lines.join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
}
