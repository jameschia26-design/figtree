//! Payroll Setup Wizard. The reference's six steps and wording are kept
//! (`spec/screens/payroll-setup-wizard.json`); the identifiers collected are
//! Singapore's, and every rate is the operator's to set.
pub const STEPS: [&str; 6] = [
    "Home",
    "Payroll Options",
    "Company Information",
    "Benefits",
    "Taxes",
    "Setup Complete",
];

/// The Home page's four bullets (capture p-35), Singapore wording.
pub const HOME_BULLETS: [(&str, &str); 4] = [
    (
        "Choose Payroll Options",
        "Choose between Full Service or In-House solutions",
    ),
    (
        "Enter Company Information",
        "UEN, CPF submission number, Pay Types, etc.",
    ),
    (
        "Set Up Benefits",
        "Vacation, Sick, Insurance Plans, Retirement, Flexible Spending Accounts, etc.",
    ),
    (
        "Set Up Taxes",
        "Select GL accounts for taxes you collected, Create local taxes",
    ),
];

/// Which in-house payroll option the operator picked. Figtree has one engine,
/// so both stay available and neither changes behaviour; the choice is recorded
/// because the reference records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PayrollOption {
    /// The reference's outsourced service; kept as a recorded choice only.
    FullService,
    #[default]
    InHouse,
}

/// The Benefits page's five choices with their sub-captions (capture p-399).
pub const BENEFITS: [(&str, &str); 5] = [
    ("Vacation", ""),
    ("Sick Time", ""),
    (
        "Insurance Plans",
        "(Medical, Dental, Vision, Long and short-term disability)",
    ),
    (
        "Retirement Plans",
        "(SIMPLE, 401(k), Roth 401(k), IRA, Roth IRA, 403(b), etc.)",
    ),
    (
        "Flexible Spending Accounts",
        "(Medical Care, Dependent Care, Health Savings Account, Adoption Assistance)",
    ),
];

pub const COMPLETE_STEPS: [&str; 3] = [
    "Open the Employees & Payroll Navigation Center",
    "Click the Payroll Setup button",
    "Select Payroll Settings",
];
pub const COMPLETE_BENEFITS: &str = "For information about adding additional benefits, deductions, or reimbursements not mentioned in the Payroll Setup Wizard, click here.";
pub const COMPLETE_TAXES: &str = "For information about adding additional taxes, click here.";
pub const COMPLETE_EMPLOYEES: &str =
    "For information on how to set up individual employees, click here.";

pub const EXTRA_HEADING: &str = "Other Payroll Options";
pub const EXTRA_INTRO: &str = "Did you know we also offer Direct Deposit and e-filing options?";
pub const DIRECT_DEPOSIT: &str = "Direct Deposit";
pub const DIRECT_DEPOSIT_NOTE: &str = "You can add direct deposit to any in-house solution to make paying your employees even easier. Our direct deposit solution seamlessly integrates with Figtree.";
pub const ORDER_DIRECT_DEPOSIT: &str = "Order Direct Deposit online now";
pub const E_FILING: &str = "E-filing (available only as a part of Figtree Select Payroll)";
pub const E_FILING_NOTE: &str = "We will handle your payroll tax form filing and deposits for you. We will also file your company's IR8As to the tax authority. This will help speed up your tax form processing.";
pub const ORDER_SELECT_PAYROLL: &str = "Order Figtree Select Payroll online now";
pub const HOW_REGISTER: &str = "How do I register?";
pub const SUB_HEADING: &str = "Payroll Options \u{2014} Do It Yourself In-House";
pub const SUB_INTRO: &str =
    "Choose between our two different Do It Yourself In-House payroll options.";
pub const TAX_UPDATE: &str = "Tax Update Service";
pub const TAX_UPDATE_NOTE: &str = "Run your own payroll while we update your payroll and tax information for you. This option includes:";
pub const TAX_UPDATE_BULLETS: [&str; 2] = [
    "Up-to-date tax formulas. This means less setup and ensures accurate tax calculations because we track tax changes for you.",
    "Updated tax forms that are printable and signature-ready for filing.",
];
pub const ORDERED_LABEL: &str =
    "I have already ordered Figtree Select Payroll or Figtree Simple Payroll";
pub const REGISTER_NOW: &str = "Register Now";
pub const SELF_SERVICE: &str = "Do It Yourself";
pub const SELF_NOTE: &str =
    "Enter all payroll information yourself. Choosing this option will require you to:";
pub const SELF_BULLETS: [&str; 3] = [
    "Keep track of changes to tax laws, limits, and calculations.",
    "Manually enter and maintain all payroll tax formulas.",
    "Manually complete your payroll tax forms.",
];
pub const OPTIONS_INTRO: &str = "Before you can begin setting up payroll, choose whether you want to use our Full Service Payroll solution or our Do It Yourself In-House payroll option.";
pub const FULL_SERVICE: &str = "Full Service Payroll";
pub const IN_HOUSE: &str = "Do It Yourself In-House";
pub const ORDER_ONLINE: &str = "Order online now";
pub const LEARN_MORE: &str = "Learn more";
pub const FULL_SERVICE_NOTE: &str = "Figtree Managed Payroll is our full-service payroll solution. Experienced professionals process payroll for you. Simply approve your payroll online and we do the rest. This solution includes:";
pub const FULL_SERVICE_BULLETS: [&str; 6] = [
    "Accurate, on-time tax deposits & filings",
    "Direct deposit",
    "Penalty-free guarantee",
    "Employee withholding calculations",
    "Paycheck delivery, or print from your PC",
    "Tax-form processing",
];
pub const IN_HOUSE_NOTE: &str =
    "Select this option if you want to run payroll yourself. With this solution you can:";
pub const IN_HOUSE_BULLETS: [&str; 4] = [
    "Enter employee information",
    "Calculate payroll tax withholdings",
    "Print paychecks",
    "Run payroll reports",
];
pub const IN_HOUSE_CLOSING: &str = "You can choose to have us update your tax calculations (including formulas, regulatory changes, and limits) and provide you with tax forms. Plus, you can add direct deposit and e-filing for tax forms, including IR8As.";

/// Everything the wizard collects. Defaults are Singapore's published figures
/// for the current year, and every one of them is editable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayrollSettings {
    pub uen: String,
    pub cpf_submission_no: String,
    pub option: PayrollOption,
    pub employee_cpf_percent: String,
    pub employer_cpf_percent: String,
    pub sdl_percent: String,
    pub sdl_minimum: String,
    pub sdl_maximum: String,
    pub shg_rates: String,
    /// The reference's account choices (captures p-398 and p-400).
    pub tax_liability_account: String,
    pub tax_expense_account: String,
    pub hourly_accounts: [String; 4],
    pub salary_accounts: [String; 4],
    /// Benefits ticked on the Benefits page (capture p-399).
    pub benefits: [bool; 5],
}

impl Default for PayrollSettings {
    fn default() -> Self {
        Self {
            uen: String::new(),
            cpf_submission_no: String::new(),
            option: PayrollOption::InHouse,
            employee_cpf_percent: "20".into(),
            employer_cpf_percent: "17".into(),
            sdl_percent: "0.25".into(),
            sdl_minimum: "2.00".into(),
            sdl_maximum: "11.25".into(),
            shg_rates: "2.00, 3.50, 5.00, 7.50, 11.00".into(),
            tax_liability_account: "2330 - CPF Payable".into(),
            tax_expense_account: "6100 - Payroll Tax Expense".into(),
            hourly_accounts: [
                "6000 - Wages Expense".into(),
                "6000 - Wages Expense".into(),
                String::new(),
                String::new(),
            ],
            salary_accounts: [
                "6000 - Wages Expense".into(),
                String::new(),
                String::new(),
                String::new(),
            ],
            benefits: [false; 5],
        }
    }
}

impl PayrollSettings {
    /// The company's UEN is the one field payroll cannot run without.
    pub fn validate(&self) -> Result<(), String> {
        if self.uen.trim().is_empty() {
            return Err("You must specify a UEN before continuing with payroll setup.".to_string());
        }
        for (text, what) in [
            (&self.employee_cpf_percent, "employee CPF percentage"),
            (&self.employer_cpf_percent, "employer CPF percentage"),
            (&self.sdl_percent, "SDL percentage"),
        ] {
            if text.trim().parse::<f64>().is_err() {
                return Err(format!("The {what} must be a number."));
            }
        }
        Ok(())
    }

    /// Keys and values as they are stored, so a reload restores the wizard.
    pub fn to_settings(&self) -> Vec<(String, String)> {
        vec![
            ("payroll.uen".into(), self.uen.clone()),
            (
                "payroll.cpf_submission_no".into(),
                self.cpf_submission_no.clone(),
            ),
            (
                "payroll.option".into(),
                match self.option {
                    PayrollOption::FullService => "full-service",
                    PayrollOption::InHouse => "in-house",
                }
                .into(),
            ),
            (
                "payroll.employee_cpf_percent".into(),
                self.employee_cpf_percent.clone(),
            ),
            (
                "payroll.employer_cpf_percent".into(),
                self.employer_cpf_percent.clone(),
            ),
            ("payroll.sdl_percent".into(), self.sdl_percent.clone()),
            ("payroll.sdl_minimum".into(), self.sdl_minimum.clone()),
            ("payroll.sdl_maximum".into(), self.sdl_maximum.clone()),
            ("payroll.shg_rates".into(), self.shg_rates.clone()),
        ]
    }

    /// Rebuilds the form from stored settings, keeping the defaults for keys the
    /// company does not have yet.
    pub fn apply(&mut self, stored: &[(String, String)]) {
        for (key, value) in stored {
            match key.as_str() {
                "payroll.uen" => self.uen = value.clone(),
                "payroll.cpf_submission_no" => self.cpf_submission_no = value.clone(),
                "payroll.option" => {
                    self.option = if value == "full-service" {
                        PayrollOption::FullService
                    } else {
                        PayrollOption::InHouse
                    }
                }
                "payroll.employee_cpf_percent" => self.employee_cpf_percent = value.clone(),
                "payroll.employer_cpf_percent" => self.employer_cpf_percent = value.clone(),
                "payroll.sdl_percent" => self.sdl_percent = value.clone(),
                "payroll.sdl_minimum" => self.sdl_minimum = value.clone(),
                "payroll.sdl_maximum" => self.sdl_maximum = value.clone(),
                "payroll.shg_rates" => self.shg_rates = value.clone(),
                _ => {}
            }
        }
    }
}

/// State of the wizard window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wizard {
    pub step: usize,
    /// The Payroll Options step has a second page once In-House is chosen
    /// (capture p-394).
    pub options_detail: bool,
    /// The third Payroll Options page, Direct Deposit and E-filing (p-395).
    pub options_extra: bool,
    /// The Pay Types child page under Company Information (p-398).
    pub company_child: bool,
    pub ordered_service: bool,
    /// The pay period the rates are checked against.
    pub period: (i32, u32),
    pub settings: PayrollSettings,
    pub error: Option<String>,
    pub save_requested: bool,
    pub cancel_requested: bool,
}

impl Wizard {
    pub fn new() -> Self {
        Self {
            period: (2026, 12),
            ..Self::default()
        }
    }

    pub fn step_name(&self) -> &'static str {
        STEPS[self.step.min(STEPS.len() - 1)]
    }

    pub fn next(&mut self) {
        if let Err(message) = self.validate_step() {
            self.error = Some(message);
            return;
        }
        self.error = None;
        if self.step == 2 && self.company_child {
            self.company_child = false;
            self.step = 3;
            return;
        }
        if self.step == 1 && self.settings.option == PayrollOption::InHouse {
            if !self.options_detail {
                self.options_detail = true;
                return;
            }
            if !self.options_extra {
                self.options_extra = true;
                return;
            }
        }
        self.options_detail = false;
        self.options_extra = false;
        if self.step + 1 < STEPS.len() {
            self.step += 1;
        }
    }

    pub fn back(&mut self) {
        self.error = None;
        if self.step == 3 {
            self.step = 2;
            self.company_child = true;
            return;
        }
        if self.step == 2 && self.settings.option == PayrollOption::InHouse {
            // Company Information backs onto the last options page.
            self.step = 1;
            self.options_extra = true;
            return;
        }
        if self.step == 1 && self.options_extra {
            self.options_extra = false;
            return;
        }
        if self.step == 1 && self.options_detail {
            self.options_detail = false;
            return;
        }
        self.step = self.step.saturating_sub(1);
    }

    fn validate_step(&self) -> Result<(), String> {
        match self.step {
            2 => {
                if self.settings.uen.trim().is_empty() {
                    return Err(
                        "You must specify a UEN before continuing with payroll setup.".to_string(),
                    );
                }
                Ok(())
            }
            4 => self.settings.validate(),
            _ => Ok(()),
        }
    }

    /// Finishes the wizard on its last step.
    pub fn finish(&mut self) {
        if self.step + 1 == STEPS.len() {
            match self.settings.validate() {
                Ok(()) => self.save_requested = true,
                Err(message) => self.error = Some(message),
            }
        } else {
            self.next();
        }
    }
}

/// Draws the wizard: the step list on the left, the step's body on the right,
/// and the reference's five buttons along the bottom.
pub fn draw_wizard(ui: &mut egui::Ui, wizard: &mut Wizard) {
    ui.heading("Payroll Setup Wizard");
    // The reference pins Help and the four navigation buttons to the bottom of
    // the page (capture p-35).
    egui::TopBottomPanel::bottom("payroll-wizard-buttons").show_inside(ui, |ui| {
        ui.separator();
        ui.horizontal(|ui| {
            let _ = ui.link("Help");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Next >").clicked() {
                    wizard.finish();
                }
                if ui
                    .add_enabled(wizard.step > 0, egui::Button::new("< Back"))
                    .clicked()
                {
                    wizard.back();
                }
                if ui.button("Save for Later").clicked() {
                    wizard.save_requested = true;
                }
                if ui.button("Cancel").clicked() {
                    wizard.cancel_requested = true;
                }
            });
        });
    });
    ui.separator();
    // The panes get a fixed height so the button row stays at the bottom of
    // the page, as the reference draws it (capture p-35).
    let width = ui.available_width();
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(130.0, 300.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
            for (index, step) in STEPS.iter().enumerate() {
                if ui
                    .selectable_label(wizard.step == index, format!("> {step}"))
                    .clicked()
                {
                    wizard.step = index;
                    wizard.options_detail = false;
                    wizard.options_extra = false;
                }
                // The reference shows Pay Types as a child of Company
                // Information (capture p-396).
                if index == 2 && wizard.step == 2 {
                    ui.indent("company-information-children", |ui| {
                        let _ = ui.selectable_label(wizard.company_child, "Pay Types");
                    });
                }
            }
            },
        );
        ui.separator();
        ui.allocate_ui_with_layout(
            egui::vec2((width - 150.0).max(240.0), 300.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
            match wizard.step {
                0 => {
                    // The reference's Home page (capture p-35), with Singapore
                    // identifiers where it names Federal and State ones.
                    ui.heading("Home");
                    ui.label("The Payroll Setup Wizard walks you through entering the payroll information for your company.");
                    ui.add_space(6.0);
                    ui.label("From this wizard you can:");
                    for (lead, detail) in HOME_BULLETS {
                        ui.label(format!("\u{2022}  {lead} ({detail})"));
                    }
                    ui.add_space(6.0);
                    ui.label("Click Next to begin setting up the payroll options for your company.");
                }
                1 if wizard.options_extra => {
                    ui.heading(EXTRA_HEADING);
                    ui.label(EXTRA_INTRO);
                    ui.add_space(6.0);
                    ui.label(DIRECT_DEPOSIT);
                    let _ = ui.link(LEARN_MORE);
                    ui.label(DIRECT_DEPOSIT_NOTE);
                    let _ = ui.link(ORDER_DIRECT_DEPOSIT);
                    ui.add_space(6.0);
                    ui.label(E_FILING);
                    let _ = ui.link(LEARN_MORE);
                    ui.label(E_FILING_NOTE);
                    let _ = ui.link(ORDER_SELECT_PAYROLL);
                    let _ = ui.link(HOW_REGISTER);
                }
                1 if wizard.options_detail => {
                    ui.heading(SUB_HEADING);
                    ui.label(SUB_INTRO);
                    ui.add_space(6.0);
                    ui.radio_value(
                        &mut wizard.settings.option,
                        PayrollOption::InHouse,
                        TAX_UPDATE,
                    );
                    let _ = ui.link(ORDER_ONLINE);
                    let _ = ui.link(LEARN_MORE);
                    ui.label(TAX_UPDATE_NOTE);
                    for line in TAX_UPDATE_BULLETS {
                        ui.label(format!("\u{2022}  {line}"));
                    }
                    ui.checkbox(&mut wizard.ordered_service, ORDERED_LABEL);
                    let _ = ui.button(REGISTER_NOW);
                    ui.add_space(6.0);
                    ui.radio_value(
                        &mut wizard.settings.option,
                        PayrollOption::InHouse,
                        SELF_SERVICE,
                    );
                    let _ = ui.link(LEARN_MORE);
                    ui.label(SELF_NOTE);
                    for line in SELF_BULLETS {
                        ui.label(format!("\u{2022}  {line}"));
                    }
                }
                1 => {
                    // The reference's Payroll Options page (capture p-393).
                    // Its telephone number is vendor detail we do not ship.
                    ui.heading("Payroll Options");
                    ui.label(OPTIONS_INTRO);
                    ui.add_space(6.0);
                    ui.radio_value(
                        &mut wizard.settings.option,
                        PayrollOption::FullService,
                        FULL_SERVICE,
                    );
                    let _ = ui.link(ORDER_ONLINE);
                    let _ = ui.link(LEARN_MORE);
                    ui.label(FULL_SERVICE_NOTE);
                    for line in FULL_SERVICE_BULLETS {
                        ui.label(format!("\u{2022}  {line}"));
                    }
                    ui.add_space(6.0);
                    ui.radio_value(
                        &mut wizard.settings.option,
                        PayrollOption::InHouse,
                        IN_HOUSE,
                    );
                    let _ = ui.link(LEARN_MORE);
                    ui.label(IN_HOUSE_NOTE);
                    for line in IN_HOUSE_BULLETS {
                        ui.label(format!("\u{2022}  {line}"));
                    }
                    ui.add_space(6.0);
                    ui.label(IN_HOUSE_CLOSING);
                }
                2 if wizard.company_child => {
                    ui.heading("Pay Types");
                    ui.label("Enter the pay types (types of compensation offered to employees) and GL accounts you want to use to pay both hourly and salaried employees.");
                    ui.label("You can change the names and GL accounts of the pay types already listed below. You can also change the GL account for individual employees later.");
                    for (title, names, accounts) in [
                        (
                            "Hourly",
                            ["Regular", "Overtime", "Rate3", "Rate4"],
                            &mut wizard.settings.hourly_accounts,
                        ),
                        (
                            "Salary",
                            ["Salary", "Salary2", "Salary3", "Salary4"],
                            &mut wizard.settings.salary_accounts,
                        ),
                    ] {
                        ui.label(title);
                        egui::Grid::new(format!("pay-types-{title}"))
                            .num_columns(2)
                            .striped(true)
                            .show(ui, |ui| {
                                ui.strong("Pay Type");
                                ui.strong("GL Account Number");
                                ui.end_row();
                                for (name, account) in names.iter().zip(accounts.iter_mut()) {
                                    ui.label(*name);
                                    ui.text_edit_singleline(account);
                                    ui.end_row();
                                }
                            });
                    }
                }
                2 => {
                    ui.heading("Company Information");
                    egui::Grid::new("company-info").show(ui, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label("Company name:");
                        });
                        ui.label("(the open company)");
                        ui.end_row();
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label("* UEN:");
                        });
                        ui.add(
                            egui::TextEdit::singleline(&mut wizard.settings.uen)
                                .desired_width(140.0),
                        );
                        let _ = ui.link("What is this?");
                        ui.end_row();
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label("CPF submission number:");
                        });
                        ui.add(
                            egui::TextEdit::singleline(&mut wizard.settings.cpf_submission_no)
                                .desired_width(140.0),
                        );
                        let _ = ui.link("What is this?");
                        ui.end_row();
                    });
                    ui.add_space(40.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label("* = required field");
                    });
                }
                3 => {
                    ui.heading("Benefits");
                    ui.label("Select the benefits your company offers. Check all that apply regardless of who contributes to the plan.");
                    for (index, (name, detail)) in BENEFITS.iter().enumerate() {
                        ui.checkbox(&mut wizard.settings.benefits[index], *name);
                        if !detail.is_empty() {
                            ui.indent(format!("benefit-{index}"), |ui| {
                                ui.add(egui::Label::new(*detail).wrap());
                            });
                        }
                    }
                }
                4 => {
                    ui.heading("Payroll Taxes");
                    ui.label("Select the default GL accounts you want to use to track the amount owed (liability) and the expense amount for payroll taxes.");
                    egui::Grid::new("payroll-tax-accounts").show(ui, |ui| {
                        ui.label("Tax liability acct no.:");
                        ui.text_edit_singleline(&mut wizard.settings.tax_liability_account);
                        let _ = ui.link("What is this?");
                        ui.end_row();
                        ui.label("Tax expense acct no.:");
                        ui.text_edit_singleline(&mut wizard.settings.tax_expense_account);
                        let _ = ui.link("What is this?");
                        ui.end_row();
                    });
                    ui.add_space(8.0);
                    ui.label("Statutory rates");
                    egui::Grid::new("payroll-rates").show(ui, |ui| {
                        for (label, value) in [
                            ("Employee CPF percent", &mut wizard.settings.employee_cpf_percent),
                            ("Employer CPF percent", &mut wizard.settings.employer_cpf_percent),
                            ("SDL percent", &mut wizard.settings.sdl_percent),
                            ("SDL minimum", &mut wizard.settings.sdl_minimum),
                            ("SDL maximum", &mut wizard.settings.sdl_maximum),
                            ("SHG rates by age band", &mut wizard.settings.shg_rates),
                        ] {
                            ui.label(label);
                            ui.add(egui::TextEdit::singleline(value).desired_width(120.0));
                            ui.end_row();
                        }
                    });
                }
                _ => {
                    ui.heading("Setup Complete");
                    ui.label("Congratulations! You have completed the Payroll Setup Wizard.");
                    ui.add_space(6.0);
                    ui.label("To edit your settings in this wizard later:");
                    for (index, line) in COMPLETE_STEPS.iter().enumerate() {
                        ui.label(format!("{}. {line}", index + 1));
                    }
                    ui.add_space(6.0);
                    ui.label(COMPLETE_BENEFITS);
                    ui.label(COMPLETE_TAXES);
                    ui.label(COMPLETE_EMPLOYEES);
                }
            }
            if wizard.step == 4 {
                for warning in crate::payroll_run::rate_warnings(&wizard.settings, wizard.period.0, wizard.period.1) {
                    ui.colored_label(egui::Color32::from_rgb(0x8a, 0x5a, 0x00), warning);
                }
            }
            if let Some(error) = &wizard.error {
                ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error);
            }
            },
        );
    });
    ui.separator();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pay_types_child_page_sits_between_company_information_and_benefits() {
        let mut wizard = Wizard::new();
        wizard.step = 2;
        wizard.settings.uen = "202612345A".into();
        wizard.company_child = true;
        wizard.next();
        assert_eq!(wizard.step, 3, "the child page goes on to Benefits");
        assert!(!wizard.company_child);
        wizard.back();
        assert_eq!(wizard.step, 2);
        assert!(wizard.company_child, "Benefits backs onto the child page");
    }

    #[test]
    fn the_options_step_has_the_reference_s_second_page() {
        let mut wizard = Wizard::new();
        wizard.step = 1;
        wizard.settings.option = PayrollOption::InHouse;
        wizard.next();
        assert_eq!(wizard.step, 1);
        assert!(wizard.options_detail);
        // The step has three pages: the choice, the In-House detail and the
        // Direct Deposit/E-filing page.
        wizard.next();
        assert_eq!(wizard.step, 1);
        assert!(wizard.options_extra);
        wizard.next();
        assert_eq!(wizard.step, 2);
        assert!(!wizard.options_detail && !wizard.options_extra);
        wizard.back();
        assert_eq!(wizard.step, 1);
        assert!(wizard.options_extra);
        wizard.back();
        assert!(!wizard.options_extra);
        wizard.back();
        assert_eq!(wizard.step, 0, "the first options page backs to Home");
    }

    #[test]
    fn the_wizard_keeps_the_reference_steps() {
        let mut wizard = Wizard::new();
        assert_eq!(wizard.step_name(), "Home");
        wizard.next();
        assert_eq!(wizard.step_name(), "Payroll Options");
        wizard.back();
        assert_eq!(wizard.step_name(), "Home");
        assert_eq!(STEPS.len(), 6);
    }

    #[test]
    fn a_company_cannot_leave_company_information_without_a_uen() {
        let mut wizard = Wizard::new();
        wizard.step = 2;
        wizard.next();
        assert_eq!(wizard.step, 2, "the step stays put");
        assert!(wizard.error.as_deref().unwrap_or_default().contains("UEN"));
        wizard.settings.uen = "202612345A".into();
        wizard.next();
        assert_eq!(wizard.step, 3);
        assert!(wizard.error.is_none());
    }

    #[test]
    fn every_rate_survives_a_save_and_reload() {
        let settings = PayrollSettings {
            uen: "202612345A".into(),
            employee_cpf_percent: "19".into(),
            ..PayrollSettings::default()
        };
        let stored = settings.to_settings();
        let mut reloaded = PayrollSettings::default();
        reloaded.apply(&stored);
        assert_eq!(reloaded.uen, "202612345A");
        assert_eq!(reloaded.employee_cpf_percent, "19");
        assert_eq!(reloaded.sdl_maximum, settings.sdl_maximum);
    }

    #[test]
    fn a_rate_that_is_not_a_number_is_refused() {
        let mut settings = PayrollSettings {
            uen: "202612345A".into(),
            sdl_percent: "quarter".into(),
            ..PayrollSettings::default()
        };
        assert!(settings.validate().is_err());
        settings.sdl_percent = "0.25".into();
        assert!(settings.validate().is_ok());
    }
}
