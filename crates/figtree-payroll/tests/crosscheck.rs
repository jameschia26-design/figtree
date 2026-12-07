//! Cross-check against the SG Payroll Go packages.
//!
//! `spec/goldens/payroll-sg-crosscheck.json` was produced by running those
//! packages on made-up inputs (see tools/payroll/crosscheck.go). Every figure
//! below therefore comes from the live production rules, not from our reading
//! of them.
use figtree_core::money::Cents;
use figtree_payroll::cpf::{calculate_cpf, CpfRequest};
use figtree_payroll::rates::Residency;
use figtree_payroll::sdl::calculate_sdl;
use figtree_payroll::shg::{calculate_shg, ShgOverride};

fn golden() -> serde_json::Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/goldens/payroll-sg-crosscheck.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("golden")).expect("json")
}

fn residency(status: &str) -> Residency {
    match status {
        "Citizen" => Residency::Citizen,
        "PR_Yr1" => Residency::PrYear1,
        "PR_Yr2" => Residency::PrYear2,
        "PR_Yr3Plus" => Residency::PrYear3Plus,
        "EP" => Residency::EmploymentPass,
        "SPass" => Residency::SPass,
        "WP" => Residency::WorkPermit,
        _ => Residency::Foreigner,
    }
}

fn cents(value: f64) -> Cents {
    Cents::from_cents((value * 100.0).round() as i64)
}

#[test]
fn cpf_matches_the_go_packages_on_every_synthetic_case() {
    let doc = golden();
    for case in doc["cpf"].as_array().expect("cpf cases") {
        let name = case["name"].as_str().unwrap_or_default();
        let (year, month) = {
            let text = case["month"].as_str().unwrap_or("2026-01");
            let mut parts = text.split('-');
            (
                parts
                    .next()
                    .unwrap_or("2026")
                    .parse::<i32>()
                    .unwrap_or(2026),
                parts.next().unwrap_or("1").parse::<u32>().unwrap_or(1),
            )
        };
        let birth_year = case["dob"]
            .as_str()
            .unwrap_or("1990-01-01")
            .split('-')
            .next()
            .and_then(|text| text.parse::<i32>().ok())
            .unwrap_or(1990);
        let request = CpfRequest {
            residency: residency(case["status"].as_str().unwrap_or("Citizen")),
            pr_full_cpf_opt_in: false,
            birth_year,
            period_year: year,
            period_month: month,
            ow_wages: cents(case["wages"].as_f64().unwrap_or(0.0)),
            aw_wages: cents(case["aw"].as_f64().unwrap_or(0.0)),
            ytd_ow_subject: Cents::ZERO,
            ytd_aw_paid: Cents::ZERO,
        };
        let out = calculate_cpf(&request);
        assert_eq!(
            out.employee_total(),
            cents(case["employee_cpf"].as_f64().unwrap_or(0.0)),
            "{name}: employee CPF"
        );
        assert_eq!(
            out.employer_total(),
            cents(case["employer_cpf"].as_f64().unwrap_or(0.0)),
            "{name}: employer CPF"
        );
        assert_eq!(
            out.total(),
            cents(case["total_cpf"].as_f64().unwrap_or(0.0)),
            "{name}: total CPF"
        );
        assert_eq!(
            out.ow.subject,
            cents(case["subject"].as_f64().unwrap_or(0.0)),
            "{name}: subject wages"
        );
    }
}

#[test]
fn sdl_matches_the_go_packages_on_every_synthetic_case() {
    let doc = golden();
    for case in doc["sdl"].as_array().expect("sdl cases") {
        let gross = cents(case["gross"].as_f64().unwrap_or(0.0));
        let levy = calculate_sdl(gross, 2026, 1);
        assert_eq!(
            levy,
            cents(case["levy"].as_f64().unwrap_or(0.0)),
            "gross {gross}"
        );
    }
}

#[test]
fn shg_matches_the_go_packages_on_every_synthetic_case() {
    let doc = golden();
    for case in doc["shg"].as_array().expect("shg cases") {
        let override_ = match case["override"].as_str().unwrap_or("") {
            "" => ShgOverride::Auto,
            "None" => ShgOverride::NoFund,
            other => {
                ShgOverride::Fund(figtree_payroll::shg::ShgFund::from_code(other).expect("fund"))
            }
        };
        let out = calculate_shg(
            cents(case["wages"].as_f64().unwrap_or(0.0)),
            residency(case["status"].as_str().unwrap_or("Citizen")),
            case["race"].as_str().unwrap_or_default(),
            case["religion"].as_str().unwrap_or_default(),
            override_,
        );
        assert_eq!(
            out.fund.map(|fund| fund.code()).unwrap_or("None"),
            case["type"].as_str().unwrap_or("None"),
            "fund for {case}"
        );
        assert_eq!(
            out.amount,
            cents(case["deduction"].as_f64().unwrap_or(0.0)),
            "deduction for {case}"
        );
    }
}
