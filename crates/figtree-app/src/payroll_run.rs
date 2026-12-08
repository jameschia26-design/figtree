//! Running a pay period through the statutory tables, and checking the rates
//! typed into the setup wizard against the table in force for that period.
//!
//! The tables are authoritative: they are effective-dated and cited in
//! `spec/payroll-sg.md`. A figure typed into the wizard is compared with them,
//! and any difference is reported rather than silently applied, so a company can
//! never pay the wrong CPF by accident.
use figtree_core::money::Cents;
use figtree_payroll::cpf::{calculate_cpf, CpfRequest};
use figtree_payroll::rates::{CpfTable, Residency};
use figtree_payroll::sdl::calculate_sdl;
use figtree_payroll::shg::{calculate_shg, ShgOverride};

use crate::payroll_setup::PayrollSettings;

/// What one employee is paid and what the statutes take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayslipTotals {
    pub gross: Cents,
    pub employee_cpf: Cents,
    pub employer_cpf: Cents,
    pub sdl: Cents,
    pub shg_employee: Cents,
    pub shg_employer: Cents,
    pub net_pay: Cents,
}

impl PayslipTotals {
    /// What the pay run costs the company: gross plus the employer's share.
    pub fn employer_cost(&self) -> Cents {
        self.gross + self.employer_cpf + self.sdl + self.shg_employer
    }
}

/// One employee's inputs for a period.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmployeePay {
    pub residency: Residency,
    pub birth_year: i32,
    pub race: String,
    pub religion: String,
    pub shg: ShgOverride,
    pub ow_wages: Cents,
    pub aw_wages: Cents,
    pub ytd_ow_subject: Cents,
    pub ytd_aw_paid: Cents,
}

/// Runs one employee through CPF, SDL and SHG.
pub fn run_pay(employee: &EmployeePay, period_year: i32, period_month: u32) -> PayslipTotals {
    let cpf = calculate_cpf(&CpfRequest {
        residency: employee.residency,
        pr_full_cpf_opt_in: false,
        birth_year: employee.birth_year,
        period_year,
        period_month,
        ow_wages: employee.ow_wages,
        aw_wages: employee.aw_wages,
        ytd_ow_subject: employee.ytd_ow_subject,
        ytd_aw_paid: employee.ytd_aw_paid,
    });
    let gross = employee.ow_wages + employee.aw_wages;
    let shg = calculate_shg(
        gross,
        employee.residency,
        &employee.race,
        &employee.religion,
        employee.shg,
    );
    let employee_cpf = cpf.employee_total();
    // SHG is an employee-only contribution in Singapore; there is no employer
    // share, so the field stays zero.
    let shg_employee = shg.amount;
    PayslipTotals {
        gross,
        employee_cpf,
        employer_cpf: cpf.employer_total(),
        sdl: calculate_sdl(gross, period_year, period_month),
        shg_employee,
        shg_employer: Cents::ZERO,
        net_pay: gross - employee_cpf - shg_employee,
    }
}

/// Differences between the rates typed into the wizard and the statutory table
/// in force for the period. Empty means the wizard agrees with statute.
pub fn rate_warnings(settings: &PayrollSettings, year: i32, month: u32) -> Vec<String> {
    let table = CpfTable::for_period(year, month);
    let sdl = figtree_payroll::rates::sdl_table(year, month);
    let mut warnings = Vec::new();
    let standard = table.standard[0];
    let typed_employee = settings.employee_cpf_percent.trim().parse::<f64>();
    let typed_employer = settings.employer_cpf_percent.trim().parse::<f64>();
    let table_employee = f64::from(standard.employee_bp) / 100.0;
    let table_employer = f64::from(standard.employer_bp) / 100.0;
    if let Ok(typed) = typed_employee {
        if (typed - table_employee).abs() > 0.005 {
            warnings.push(format!(
                "Employee CPF is typed as {typed:.2}% but the table in force for {year}-{month:02} says {table_employee:.2}%; the table is used."
            ));
        }
    }
    if let Ok(typed) = typed_employer {
        if (typed - table_employer).abs() > 0.005 {
            warnings.push(format!(
                "Employer CPF is typed as {typed:.2}% but the table in force says {table_employer:.2}%; the table is used."
            ));
        }
    }
    if let Ok(typed) = settings.sdl_percent.trim().parse::<f64>() {
        let table_sdl = f64::from(sdl.rate_bp) / 100.0;
        if (typed - table_sdl).abs() > 0.005 {
            warnings.push(format!(
                "SDL is typed as {typed:.2}% but the table in force says {table_sdl:.2}%; the table is used."
            ));
        }
    }
    warnings
}

use figtree_core::account::Chart;
use figtree_core::journal::JournalEntry;
use figtree_core::period::Period;
use figtree_payroll::journal::{payroll_journal, PayRun, PayrollAccounts};
use figtree_store::payroll::{Employee, Payslip};
use figtree_store::{CompanyDb, StoreError};
use uuid::Uuid;

/// Residency as the employee record spells it.
pub fn residency_of(code: &str) -> Residency {
    match code.trim().to_ascii_uppercase().as_str() {
        "SC" | "" => Residency::Citizen,
        "PR1" => Residency::PrYear1,
        "PR2" => Residency::PrYear2,
        "PR3" => Residency::PrYear3Plus,
        "EP" => Residency::EmploymentPass,
        "SP" => Residency::SPass,
        "WP" => Residency::WorkPermit,
        _ => Residency::Foreigner,
    }
}

/// Statutory accounts, picked from the chart the way the reference picks its
/// defaults.
pub fn payroll_accounts(chart: &Chart) -> PayrollAccounts {
    use figtree_core::account::AccountType;
    let pick = |kind: AccountType, fallback: &str| {
        chart
            .accounts()
            .iter()
            .find(|a| a.kind == kind && !a.inactive)
            .map(|a| a.number.clone())
            .unwrap_or_else(|| fallback.to_string())
    };
    PayrollAccounts {
        wages_expense: pick(AccountType::Expenses, "6000"),
        employer_cpf_expense: pick(AccountType::Expenses, "6000"),
        sdl_expense: pick(AccountType::Expenses, "6000"),
        cpf_payable: pick(AccountType::OtherCurrentLiabilities, "2320"),
        sdl_payable: pick(AccountType::OtherCurrentLiabilities, "2320"),
        shg_payable: pick(AccountType::OtherCurrentLiabilities, "2320"),
        other_deductions_payable: pick(AccountType::OtherCurrentLiabilities, "2320"),
        net_pay: pick(AccountType::Cash, "1020"),
    }
}

/// What one whole pay period produced.
pub struct PeriodRun {
    pub payslips: Vec<Payslip>,
    /// One journal per employee, because the reference posts one check each.
    pub journals: Vec<JournalEntry>,
    pub gross: Cents,
    pub employee_cpf: Cents,
    pub employer_cpf: Cents,
    pub sdl: Cents,
    pub employee_shg: Cents,
    pub net_pay: Cents,
}

impl PeriodRun {
    pub fn employer_cost(&self) -> Cents {
        self.gross + self.employer_cpf + self.sdl
    }
}

/// Runs every active employee through the statutes, writes one payslip each and
/// posts that employee's own payroll journal, as one check each.
pub fn run_period(
    db: &mut CompanyDb,
    employees: &[Employee],
    accounts: &PayrollAccounts,
    date: &str,
    period: Period,
    reference: &str,
) -> Result<PeriodRun, String> {
    let mut slips = Vec::new();
    let mut journals = Vec::new();
    let mut run = PayRun {
        gross: Cents::ZERO,
        employee_cpf: Cents::ZERO,
        employer_cpf: Cents::ZERO,
        sdl: Cents::ZERO,
        employee_shg: Cents::ZERO,
        employer_shg: Cents::ZERO,
        other_deductions: Cents::ZERO,
    };
    let known: Vec<Uuid> = db
        .employees()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|e| e.id)
        .collect();
    for employee in employees.iter().filter(|e| e.active) {
        if !known.contains(&employee.id) {
            return Err(format!(
                "Employee {} is not in the company file.",
                employee.code
            ));
        }
        let totals = run_pay(
            &EmployeePay {
                residency: residency_of(&employee.residency),
                birth_year: employee.birth_year,
                race: employee.race.clone(),
                religion: employee.religion.clone(),
                shg: ShgOverride::parse(&employee.shg_override).unwrap_or(ShgOverride::Auto),
                ow_wages: employee.base_wage,
                aw_wages: Cents::ZERO,
                ytd_ow_subject: Cents::ZERO,
                ytd_aw_paid: Cents::ZERO,
            },
            period.year.0,
            u32::from(period.month),
        );
        // Each employee's own journal, the way a check posts one at a time.
        let employee_run = PayRun {
            gross: totals.gross,
            employee_cpf: totals.employee_cpf,
            employer_cpf: totals.employer_cpf,
            sdl: totals.sdl,
            employee_shg: totals.shg_employee,
            employer_shg: totals.shg_employer,
            other_deductions: Cents::ZERO,
        };
        let journal = payroll_journal(accounts, date, period, reference, &employee_run)
            .map_err(|e| e.to_string())?;
        db.save_journal(&journal)
            .map_err(|e: StoreError| e.to_string())?;
        run.gross += totals.gross;
        run.employee_cpf += totals.employee_cpf;
        run.employer_cpf += totals.employer_cpf;
        run.sdl += totals.sdl;
        run.employee_shg += totals.shg_employee;
        run.employer_shg += totals.shg_employer;
        slips.push(Payslip {
            id: Uuid::new_v4(),
            employee_id: employee.id,
            run_date: date.to_string(),
            gross: totals.gross,
            employee_cpf: totals.employee_cpf,
            employer_cpf: totals.employer_cpf,
            sdl: totals.sdl,
            employee_shg: totals.shg_employee,
            employer_shg: totals.shg_employer,
            other_deductions: Cents::ZERO,
            net_pay: totals.net_pay,
            journal_id: Some(journal.id),
        });
        journals.push(journal);
    }
    if slips.is_empty() {
        return Err("There are no active employees to pay.".to_string());
    }
    for slip in &slips {
        db.save_payslip(slip)
            .map_err(|e: StoreError| e.to_string())?;
    }
    Ok(PeriodRun {
        gross: run.gross,
        employee_cpf: run.employee_cpf,
        employer_cpf: run.employer_cpf,
        sdl: run.sdl,
        employee_shg: run.employee_shg,
        net_pay: run.net_pay(),
        payslips: slips,
        journals,
    })
}

/// The Pay Employees window: a date, a reference, the employees to pay and the
/// figures the run will produce before anything is posted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PayRunForm {
    /// The company name printed across the top of the window (capture p-404).
    pub company: String,
    pub date: String,
    pub reference: String,
    pub employees: Vec<(Uuid, String, String, i32, Cents, bool)>,
    pub error: Option<String>,
    pub message: Option<String>,
    pub run_requested: bool,
    pub close_requested: bool,
    /// The Jobs button opens Labor Distribution to Jobs (capture p-406).
    pub labor_requested: bool,
}

impl PayRunForm {
    /// A blank window: the pay-through date starts on today, as every reference
    /// window's date does, and no employee is ticked.
    pub fn new() -> Self {
        Self {
            date: figtree_core::arap::Date::today().us_long(),
            ..Self::default()
        }
    }

    /// Fills the window from the company's employee list.
    pub fn load(db: &CompanyDb) -> Self {
        let mut form = Self::new();
        form.company = db.company_name().unwrap_or_default();
        for employee in db.employees().unwrap_or_default() {
            form.employees.push((
                employee.id,
                employee.code,
                employee.name,
                employee.birth_year,
                employee.base_wage,
                employee.active,
            ));
        }
        form
    }

    /// What the run will pay, before it is posted.
    pub fn preview(&self) -> PayslipTotals {
        let mut total = PayslipTotals {
            gross: Cents::ZERO,
            employee_cpf: Cents::ZERO,
            employer_cpf: Cents::ZERO,
            sdl: Cents::ZERO,
            shg_employee: Cents::ZERO,
            shg_employer: Cents::ZERO,
            net_pay: Cents::ZERO,
        };
        for (_, _, _, birth_year, wage, _active) in self.employees.iter().filter(|e| e.5) {
            let pay = run_pay(
                &EmployeePay {
                    residency: Residency::Citizen,
                    birth_year: *birth_year,
                    race: String::new(),
                    religion: String::new(),
                    shg: ShgOverride::Auto,
                    ow_wages: *wage,
                    aw_wages: Cents::ZERO,
                    ytd_ow_subject: Cents::ZERO,
                    ytd_aw_paid: Cents::ZERO,
                },
                2026,
                12,
            );
            total.gross += pay.gross;
            total.employee_cpf += pay.employee_cpf;
            total.employer_cpf += pay.employer_cpf;
            total.sdl += pay.sdl;
            total.shg_employee += pay.shg_employee;
            total.net_pay += pay.net_pay;
        }
        total
    }

    /// Employees the operator left ticked, by id.
    pub fn chosen(&self) -> Vec<Uuid> {
        self.employees.iter().filter(|e| e.5).map(|e| e.0).collect()
    }
}

/// The window's toolbar, left to right (capture p-404).
pub const TOOLBAR: [&str; 12] = [
    "Close", "New", "List", "Save", "Print", "Delete", "Jobs", "Journal", "Event", "Reports",
    "Attach", "Help",
];

pub const TITLE: &str = "Payroll Entry";
pub const ADD_PAY_TYPE: &str = "Add another pay type";
pub const CHANGE_ORDER: &str = "Change order of payroll fields";
pub const UNCALCULATED: &str = "Uncalculated";

/// Draws the Payroll Entry window in the reference's arrangement (p-404). The
/// reference pays one employee per window; Figtree keeps its tick list inside
/// the Salary Amounts area so a period can still be run in one pass, which is
/// a declared difference.
pub fn draw_pay_run(ui: &mut egui::Ui, form: &mut PayRunForm) {
    ui.set_max_width(790.0);
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            if ui.button(label).clicked() && label == "Jobs" {
                form.labor_requested = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.button(">");
            let _ = ui.button("<");
            ui.heading(TITLE);
        });
    });
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.label(form.company.clone());
        });
    });
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_min_width(430.0);
            ui.horizontal(|ui| {
                ui.label("Employee ID:");
                let selected_label = form
                    .employees
                    .iter()
                    .find(|e| e.5)
                    .map(|e| format!("{} - {}", e.1, e.2))
                    .unwrap_or_default();
                let rows: Vec<(usize, String, bool)> = form
                    .employees
                    .iter()
                    .enumerate()
                    .map(|(index, e)| (index, format!("{} - {}", e.1, e.2), e.5))
                    .collect();
                let mut picked: Option<usize> = None;
                egui::ComboBox::from_id_salt("pay-employee")
                    .selected_text(selected_label)
                    .show_ui(ui, |ui| {
                        for (index, label, pay) in &rows {
                            if ui.selectable_label(*pay, label.as_str()).clicked() {
                                picked = Some(*index);
                            }
                        }
                    });
                if let Some(index) = picked {
                    for (position, entry) in form.employees.iter_mut().enumerate() {
                        entry.5 = position == index;
                    }
                }
            });
            ui.add_space(6.0);
            ui.label("Pay to the");
            ui.label("Order of:");
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                egui::Grid::new("pay-head-right")
                    .num_columns(2)
                    .show(ui, |ui| {
                        ui.label("Check Number:");
                        ui.add(egui::TextEdit::singleline(&mut form.reference).desired_width(90.0));
                        ui.end_row();
                        ui.label("Date:");
                        ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(90.0));
                        ui.end_row();
                        ui.label("$");
                        let mut gross = form.preview().gross.display();
                        ui.add_enabled(false, egui::TextEdit::singleline(&mut gross));
                        ui.end_row();
                        ui.label("Cash Account");
                        let cash = "Cash on Hand".to_string();
                        egui::ComboBox::from_id_salt("pay-cash")
                            .selected_text(cash.clone())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut cash.clone(), cash.clone(), cash.clone());
                            });
                        ui.end_row();
                        ui.label("Cash Account Balance");
                        ui.label(UNCALCULATED);
                        ui.end_row();
                        ui.label("Pay Period Ends");
                        ui.add(
                            egui::TextEdit::singleline(&mut form.date.clone()).desired_width(90.0),
                        );
                        ui.end_row();
                        ui.label("Weeks in Pay Period");
                        let mut weeks = String::new();
                        ui.add_enabled(false, egui::TextEdit::singleline(&mut weeks));
                        ui.end_row();
                    });
            });
        });
    });
    ui.horizontal_top(|ui| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(390.0);
                ui.label("Salary Amounts");
                egui::Grid::new("pay-salary")
                    .num_columns(3)
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong("Employee");
                        ui.strong("Salary Fields");
                        ui.strong("Salary");
                        ui.end_row();
                        for (_, code, name, _, wage, pay) in form.employees.iter_mut() {
                            ui.horizontal(|ui| {
                                ui.checkbox(pay, code.as_str());
                                ui.label(name.as_str());
                            });
                            ui.label("Regular");
                            ui.label(wage.display());
                            ui.end_row();
                        }
                    });
                let _ = ui.link(ADD_PAY_TYPE);
            });
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(300.0);
                ui.label("Taxes - Benefits - Liabilities");
                egui::Grid::new("pay-taxes")
                    .num_columns(3)
                    .striped(true)
                    .show(ui, |ui| {
                        for heading in ["Name", "Amount", "Memo"] {
                            ui.strong(heading);
                        }
                        ui.end_row();
                        let preview = form.preview();
                        for (name, amount) in [
                            ("Employee CPF", preview.employee_cpf),
                            ("Employer CPF", preview.employer_cpf),
                            ("SDL", preview.sdl),
                            ("SHG", preview.shg_employee),
                        ] {
                            ui.label(name);
                            ui.label(amount.display());
                            ui.label("");
                            ui.end_row();
                        }
                    });
                let _ = ui.link(CHANGE_ORDER);
            });
        });
    });
    ui.horizontal(|ui| {
        ui.label("Gross Pay:");
        ui.label(form.preview().gross.display());
    });
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x1c, 0x6b, 0x2f), message);
    }
    if let Some(error) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error);
    }
    ui.horizontal(|ui| {
        if ui.button("Pay Employees").clicked() {
            form.run_requested = true;
        }
        if ui.button("Close").clicked() {
            form.close_requested = true;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn employee(birth_year: i32, wage: i64) -> EmployeePay {
        EmployeePay {
            residency: Residency::Citizen,
            birth_year,
            race: "Chinese".into(),
            religion: String::new(),
            shg: ShgOverride::Auto,
            ow_wages: Cents::from_cents(wage),
            aw_wages: Cents::ZERO,
            ytd_ow_subject: Cents::ZERO,
            ytd_aw_paid: Cents::ZERO,
        }
    }

    #[test]
    fn a_three_thousand_wage_pays_the_published_statutory_amounts() {
        let totals = run_pay(&employee(1990, 300_000), 2026, 12);
        assert_eq!(totals.gross, Cents::from_cents(300_000));
        assert_eq!(
            totals.employee_cpf,
            Cents::from_cents(60_000),
            "20% of 3,000"
        );
        assert_eq!(
            totals.employer_cpf,
            Cents::from_cents(51_000),
            "17% of 3,000"
        );
        assert_eq!(totals.sdl, Cents::from_cents(750), "0.25% of 3,000");
        assert_eq!(
            totals.net_pay,
            Cents::from_cents(300_000 - 60_000 - totals.shg_employee.cents())
        );
        assert!(
            totals.shg_employee.cents() > 0,
            "a citizen with no opt-out pays SHG"
        );
    }

    #[test]
    fn a_foreigner_pays_no_cpf_but_the_company_still_pays_sdl() {
        let mut pay = employee(1990, 300_000);
        pay.residency = Residency::EmploymentPass;
        pay.shg = ShgOverride::NoFund;
        let totals = run_pay(&pay, 2026, 12);
        assert_eq!(totals.employee_cpf, Cents::ZERO);
        assert_eq!(totals.employer_cpf, Cents::ZERO);
        assert_eq!(totals.sdl, Cents::from_cents(750));
        assert_eq!(totals.net_pay, Cents::from_cents(300_000));
    }

    #[test]
    fn the_default_wizard_rates_agree_with_the_table() {
        let settings = PayrollSettings::default();
        assert!(rate_warnings(&settings, 2026, 12).is_empty());
    }

    #[test]
    fn a_typed_rate_that_disagrees_is_reported_and_never_applied() {
        let settings = PayrollSettings {
            employee_cpf_percent: "19".into(),
            ..PayrollSettings::default()
        };
        let warnings = rate_warnings(&settings, 2026, 12);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("19.00%"));
        assert!(warnings[0].contains("the table is used"));
        // The run itself still follows statute.
        let totals = run_pay(&employee(1990, 300_000), 2026, 12);
        assert_eq!(totals.employee_cpf, Cents::from_cents(60_000));
    }
}
