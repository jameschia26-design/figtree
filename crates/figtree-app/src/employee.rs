//! Maintain Employees & Sales Reps.
//!
//! Field order, tabs and the Employee / Sales Rep / Both choice come from
//! capture p-40. The pay details the payroll engine needs live on the employee
//! row; the contact block is kept in the company's settings.
//!
//! The reference's Social Security No. field is deliberately absent: Figtree's
//! payroll is Singapore's, and the identifier it needs is the employee's NRIC or
//! FIN, which belongs with the pay details rather than this address block.

use figtree_core::money::Cents;
use figtree_store::payroll::Employee;
use serde::{Deserialize, Serialize};

pub const TABS: [&str; 7] = [
    "General",
    "Additional Info",
    "Pay Info",
    "Withholding Info",
    "Vacation/Sick Time",
    "Employee Fields",
    "Company Fields",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmployeeForm {
    pub code: String,
    pub first: String,
    pub middle: String,
    pub last: String,
    pub suffix: String,
    pub nickname: String,
    /// Employee, Sales Rep or Both.
    pub kind: String,
    pub inactive: bool,
    /// The address block is three stacked lines in the reference (p-387).
    pub address: String,
    pub address2: String,
    pub address3: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub email: String,
    pub email2: String,
    pub home_phone: String,
    pub work_phone: String,
    pub mobile_phone: String,
    pub employee_type: String,
    /// Pay details: birth year, residency and the monthly base wage.
    pub birth_year: String,
    pub residency: String,
    /// SHG routing: race, religion and any explicit fund choice.
    pub race: String,
    pub religion: String,
    pub shg_override: String,
    pub base_wage: String,
    /// General tab extras the reference draws beside the address block.
    pub ssn: String,
    pub custom: [String; 5],
    /// Additional Info tab: emergency contact and employment details.
    pub emergency_name: String,
    pub emergency_relationship: String,
    pub emergency_phone1: String,
    pub emergency_phone2: String,
    pub marital_status: String,
    pub gender: String,
    pub job_title: String,
    pub job_code: String,
    pub division: String,
    pub location: String,
    pub department: String,
    pub supervisor: String,
    pub employment_status: String,
    pub hired: String,
    pub terminated: String,
    pub rehired: String,
    /// Pay Info tab.
    pub pay_method: String,
    pub pay_frequency: String,
    pub rate_bill: String,
    pub hours_per_period: String,
    pub eligible_health: bool,
    pub w2_electronic: bool,
    #[serde(skip)]
    pub tab: usize,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for EmployeeForm {
    fn default() -> Self {
        Self::new()
    }
}

impl EmployeeForm {
    pub fn new() -> Self {
        Self {
            code: String::new(),
            first: String::new(),
            middle: String::new(),
            last: String::new(),
            suffix: String::new(),
            nickname: String::new(),
            kind: "Employee".into(),
            inactive: false,
            address: String::new(),
            address2: String::new(),
            address3: String::new(),
            city: String::new(),
            state: String::new(),
            zip: String::new(),
            country: String::new(),
            email: String::new(),
            email2: String::new(),
            home_phone: String::new(),
            work_phone: String::new(),
            mobile_phone: String::new(),
            employee_type: "Regular".into(),
            birth_year: "1990".into(),
            residency: "SC".into(),
            race: String::new(),
            religion: String::new(),
            shg_override: "Auto".into(),
            base_wage: "0.00".into(),
            ssn: String::new(),
            custom: Default::default(),
            emergency_name: String::new(),
            emergency_relationship: String::new(),
            emergency_phone1: String::new(),
            emergency_phone2: String::new(),
            marital_status: String::new(),
            gender: String::new(),
            job_title: String::new(),
            job_code: String::new(),
            division: String::new(),
            location: String::new(),
            department: String::new(),
            supervisor: String::new(),
            employment_status: String::new(),
            hired: String::new(),
            terminated: String::new(),
            rehired: String::new(),
            pay_method: "Hourly - Hours per Period".into(),
            pay_frequency: "Weekly".into(),
            rate_bill: "0.00".into(),
            hours_per_period: "40.00".into(),
            eligible_health: false,
            w2_electronic: false,
            tab: 0,
            save_requested: false,
            message: None,
        }
    }

    pub fn load(db: &figtree_store::CompanyDb, code: &str) -> Self {
        let mut form = Self::new();
        if code.trim().is_empty() {
            return form;
        }
        form.code = code.to_string();
        if let Ok(Some(employee)) = db
            .employees()
            .map(|all| all.into_iter().find(|employee| employee.code == code))
        {
            form.apply_employee(&employee);
        }
        for (field, name) in [
            (&mut form.address, "address"),
            (&mut form.city, "city"),
            (&mut form.state, "state"),
            (&mut form.zip, "zip"),
            (&mut form.country, "country"),
            (&mut form.email, "email"),
            (&mut form.email2, "email2"),
            (&mut form.home_phone, "home_phone"),
            (&mut form.work_phone, "work_phone"),
            (&mut form.mobile_phone, "mobile_phone"),
            (&mut form.employee_type, "employee_type"),
            (&mut form.kind, "kind"),
            (&mut form.ssn, "ssn"),
            (&mut form.emergency_name, "emergency_name"),
            (&mut form.emergency_relationship, "emergency_relationship"),
            (&mut form.emergency_phone1, "emergency_phone1"),
            (&mut form.emergency_phone2, "emergency_phone2"),
            (&mut form.marital_status, "marital_status"),
            (&mut form.gender, "gender"),
            (&mut form.job_title, "job_title"),
            (&mut form.job_code, "job_code"),
            (&mut form.division, "division"),
            (&mut form.location, "location"),
            (&mut form.department, "department"),
            (&mut form.supervisor, "supervisor"),
            (&mut form.employment_status, "employment_status"),
            (&mut form.hired, "hired"),
            (&mut form.terminated, "terminated"),
            (&mut form.rehired, "rehired"),
            (&mut form.pay_method, "pay_method"),
            (&mut form.pay_frequency, "pay_frequency"),
            (&mut form.rate_bill, "rate_bill"),
            (&mut form.hours_per_period, "hours_per_period"),
        ] {
            if let Ok(Some(value)) = db.setting(&format!("employee.{code}.{name}")) {
                *field = value;
            }
        }
        for (index, slot) in form.custom.iter_mut().enumerate() {
            if let Ok(Some(value)) = db.setting(&format!("employee.{code}.custom{index}")) {
                *slot = value;
            }
        }
        form
    }

    fn apply_employee(&mut self, employee: &Employee) {
        self.code = employee.code.clone();
        self.last = employee.name.clone();
        self.inactive = !employee.active;
        self.birth_year = employee.birth_year.to_string();
        self.residency = employee.residency.clone();
        self.race = employee.race.clone();
        self.religion = employee.religion.clone();
        self.shg_override = employee.shg_override.clone();
        self.base_wage = employee.base_wage.display();
    }

    /// The name as the employee row keeps it: the reference shows separate
    /// first and last boxes, and the register prints "First Last".
    pub fn full_name(&self) -> String {
        let parts = [self.first.trim(), self.middle.trim(), self.last.trim()];
        parts
            .iter()
            .filter(|part| !part.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn employee(&self) -> Result<Employee, String> {
        if self.code.trim().is_empty() {
            return Err(
                "You must enter a value in the Employee ID field before continuing.".to_string(),
            );
        }
        if self.full_name().is_empty() {
            return Err("You must enter a value in the Name field before continuing.".to_string());
        }
        let birth_year: i32 = self
            .birth_year
            .trim()
            .parse()
            .map_err(|_| "The birth year must be a number.".to_string())?;
        let base_wage = Cents::from_str_amount(self.base_wage.trim())
            .map_err(|_| "The base wage is not a valid amount.".to_string())?;
        Ok(Employee {
            id: uuid::Uuid::new_v4(),
            code: self.code.trim().to_string(),
            name: self.full_name(),
            birth_year,
            residency: self.residency.trim().to_uppercase(),
            base_wage,
            active: !self.inactive,
            race: self.race.trim().to_string(),
            religion: self.religion.trim().to_string(),
            shg_override: if self.shg_override.trim().is_empty() {
                "Auto".to_string()
            } else {
                self.shg_override.trim().to_string()
            },
        })
    }

    pub fn store(&self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        let employee = self.employee()?;
        db.save_employee(&employee)
            .map_err(|error| error.to_string())?;
        for (index, value) in self.custom.iter().enumerate() {
            db.set_setting(
                &format!("employee.{}.custom{index}", self.code.trim()),
                value,
            )
            .map_err(|error| error.to_string())?;
        }
        for (value, name) in [
            (&self.address, "address"),
            (&self.city, "city"),
            (&self.state, "state"),
            (&self.zip, "zip"),
            (&self.country, "country"),
            (&self.email, "email"),
            (&self.email2, "email2"),
            (&self.home_phone, "home_phone"),
            (&self.work_phone, "work_phone"),
            (&self.mobile_phone, "mobile_phone"),
            (&self.employee_type, "employee_type"),
            (&self.kind, "kind"),
            (&self.ssn, "ssn"),
            (&self.emergency_name, "emergency_name"),
            (&self.emergency_relationship, "emergency_relationship"),
            (&self.emergency_phone1, "emergency_phone1"),
            (&self.emergency_phone2, "emergency_phone2"),
            (&self.marital_status, "marital_status"),
            (&self.gender, "gender"),
            (&self.job_title, "job_title"),
            (&self.job_code, "job_code"),
            (&self.division, "division"),
            (&self.location, "location"),
            (&self.department, "department"),
            (&self.supervisor, "supervisor"),
            (&self.employment_status, "employment_status"),
            (&self.hired, "hired"),
            (&self.terminated, "terminated"),
            (&self.rehired, "rehired"),
            (&self.pay_method, "pay_method"),
            (&self.pay_frequency, "pay_frequency"),
            (&self.rate_bill, "rate_bill"),
            (&self.hours_per_period, "hours_per_period"),
        ] {
            db.set_setting(&format!("employee.{}.{name}", self.code.trim()), value)
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }
}

/// The window's toolbar, left to right (capture p-387).
pub const TOOLBAR: [&str; 13] = [
    "Close",
    "New",
    "List",
    "Save",
    "Save & New",
    "Delete",
    "Change ID",
    "Event",
    "Log",
    "Letters",
    "Reports",
    "Attachments",
    "Help",
];

pub const HEADING: &str = "Maintain Employees & Sales Reps";
pub const PHOTO_LABEL: &str = "Add Photo";
pub const BEGINNING_BALANCES: &str = "Employee Beginning Balances";
pub const CUSTOMIZE_FIELDS: &str = "Customize these fields for your business";
pub const CUSTOMIZE_STATUSES: &str = "Customize statuses";

/// The Vacation/Sick Time tab's two panels carry one sentence each while the
/// company has no policies (capture p-643).
pub const NO_VACATION_POLICY: &str = "There are no vacation policies set up for this company. To set up a vacation policy, open Payroll Settings.";
pub const NO_SICK_POLICY: &str = "There are no sick time policies set up for this company. To set up a sick time policy, open Payroll Settings.";
/// The pay field map headings (captures p-644 and p-645).
pub const GROSS_PAYROLL: &str = "Gross Payroll Account:";
pub const EMPLOYEE_FIELD_COLUMNS: [&str; 7] = [
    "Field Name",
    "Use Defaults",
    "Account",
    "Calculated",
    "Formula",
    "Adjust",
    "Amount",
];
pub const COMPANY_FIELD_COLUMNS: [&str; 7] = [
    "Field Name",
    "Use Defaults",
    "Liability",
    "Expense",
    "Calculated",
    "Formula",
    "Adjust",
];

/// The payroll fields Figtree maps, which are Singapore's rather than the
/// reference's US taxes: (field, formula). The reference's own rows are
/// Fed_Income/FIT, Soc_Sec/FICA EE and MEDICARE/MEDICARE on the employee tab
/// and Soc_Sec_C, Medicare_C and Fed_Unemp_C on the company tab.
pub const EMPLOYEE_FIELDS_SG: [(&str, &str); 3] = [
    ("Cpf_Employee", "CPF EE"),
    ("Shg_Employee", "SHG"),
    ("Sdl_Employee", "SDL EE"),
];
pub const COMPANY_FIELDS_SG: [(&str, &str); 3] = [
    ("Cpf_Employer_C", "CPF ER"),
    ("Sdl_Employer_C", "SDL ER"),
    ("Shg_Employer_C", "SHG ER"),
];

pub fn draw_employee(ui: &mut egui::Ui, form: &mut EmployeeForm) {
    ui.set_max_width(780.0);
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let _ = ui.button(label);
        }
    });
    ui.heading(HEADING);
    ui.horizontal(|ui| {
        ui.label("*Employee ID");
        ui.text_edit_singleline(&mut form.code);
        let _ = ui.button("<");
        let _ = ui.button(">");
    });
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Name:");
                for (hint, field) in [
                    ("First", &mut form.first),
                    ("MI", &mut form.middle),
                    ("Last", &mut form.last),
                    ("Suffix", &mut form.suffix),
                    ("Nickname", &mut form.nickname),
                ] {
                    ui.add(
                        egui::TextEdit::singleline(field)
                            .hint_text(hint)
                            .desired_width(90.0),
                    );
                }
            });
        });
        // The three kinds stack beside the name row, with Inactive above them
        // (capture p-387).
        ui.vertical(|ui| {
            ui.checkbox(&mut form.inactive, "Inactive");
            for kind in ["Employee", "Sales Rep", "Both"] {
                if ui.radio(form.kind == kind, kind).clicked() {
                    form.kind = kind.to_string();
                }
            }
        });
    });
    ui.separator();
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut form.tab, index, *tab);
        }
    });
    match form.tab {
        0 => draw_general(ui, form),
        1 => draw_additional(ui, form),
        2 => draw_pay(ui, form),
        // Withholding Info holds the reference's W-4 detail; Singapore payroll
        // takes its deductions from the pay fields instead, so the tab says so
        // rather than showing another country's tax form.
        3 => {
            ui.label("Singapore payroll takes its deductions from the Pay Info and Vacation/Sick Time tabs.");
        }
        4 => draw_vacation(ui),
        5 => draw_field_map(
            ui,
            GROSS_PAYROLL,
            &EMPLOYEE_FIELD_COLUMNS,
            &EMPLOYEE_FIELDS_SG,
        ),
        _ => draw_field_map(
            ui,
            GROSS_PAYROLL,
            &COMPANY_FIELD_COLUMNS,
            &COMPANY_FIELDS_SG,
        ),
    }
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

fn draw_general(ui: &mut egui::Ui, form: &mut EmployeeForm) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            egui::Grid::new("employee-general-left")
                .num_columns(2)
                .show(ui, |ui| {
                    // Three address lines, then City / ST / Zip as three
                    // boxes, exactly as the reference draws them (p-387).
                    ui.label("Address");
                    ui.vertical(|ui| {
                        ui.text_edit_singleline(&mut form.address);
                        ui.text_edit_singleline(&mut form.address2);
                        ui.text_edit_singleline(&mut form.address3);
                    });
                    ui.end_row();
                    ui.label("City, ST, Zip");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut form.city).desired_width(90.0));
                        ui.add(egui::TextEdit::singleline(&mut form.state).desired_width(36.0));
                        ui.add(egui::TextEdit::singleline(&mut form.zip).desired_width(60.0));
                    });
                    ui.end_row();
                    for (label, field) in [
                        ("Country", &mut form.country),
                        ("E-mail", &mut form.email),
                        ("E-mail 2", &mut form.email2),
                    ] {
                        ui.label(label);
                        ui.text_edit_singleline(field);
                        ui.end_row();
                    }
                });
        });
        ui.vertical(|ui| {
            egui::Grid::new("employee-general-right")
                .num_columns(2)
                .show(ui, |ui| {
                    for (label, field) in [
                        ("Home phone", &mut form.home_phone),
                        ("Work phone", &mut form.work_phone),
                        ("Mobile phone", &mut form.mobile_phone),
                        ("Social Security No.", &mut form.ssn),
                        ("Type", &mut form.employee_type),
                    ] {
                        ui.label(label);
                        ui.text_edit_singleline(field);
                        ui.end_row();
                    }
                });
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_size(egui::vec2(120.0, 90.0));
                    let _ = ui.button(PHOTO_LABEL);
                });
            });
            let _ = ui.button(BEGINNING_BALANCES);
        });
    });
    ui.group(|ui| {
        ui.vertical(|ui| {
            ui.label("Customizable Fields");
            egui::Grid::new("employee-custom")
                .num_columns(4)
                .min_col_width(70.0)
                .show(ui, |ui| {
                    // The reference numbers down each column: 1-3 on the left,
                    // 4-5 on the right (capture p-387).
                    let mut fields = form.custom.iter_mut();
                    for row in 0..3 {
                        for column in 0..2 {
                            let number = if column == 0 { row + 1 } else { row + 4 };
                            // The capture's right-hand column greyed the last
                            // two boxes (p-387).
                            let greyed = column == 1 && row > 0;
                            match fields.next() {
                                Some(field) if !greyed => {
                                    ui.label(format!("{number}."));
                                    ui.text_edit_singleline(field);
                                }
                                _ => {
                                    ui.label(format!("{number}."));
                                    ui.add_enabled(
                                        false,
                                        egui::TextEdit::singleline(&mut String::new())
                                            .desired_width(120.0),
                                    );
                                }
                            }
                        }
                        ui.end_row();
                    }
                });
            let _ = ui.link(CUSTOMIZE_FIELDS);
        });
    });
}

fn draw_vacation(ui: &mut egui::Ui) {
    ui.horizontal_top(|ui| {
        for (heading, sentence) in [
            ("Vacation Settings", NO_VACATION_POLICY),
            ("Sick Time Settings", NO_SICK_POLICY),
        ] {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_size(egui::vec2(360.0, 260.0));
                    ui.strong(heading);
                    ui.label(sentence);
                });
            });
        }
    });
}

/// The Employee Fields and Company Fields maps, which name the payroll fields
/// and the accounts they post to.
fn draw_field_map(ui: &mut egui::Ui, gross: &str, columns: &[&str; 7], fields: &[(&str, &str)]) {
    ui.label(format!("{gross} 6000 Wages Expense"));
    egui::ScrollArea::both()
        .id_salt("employee-field-map")
        .max_height(240.0)
        .show(ui, |ui| {
            egui::Grid::new("field-map").show(ui, |ui| {
                for column in columns {
                    ui.strong(*column);
                }
                ui.end_row();
                for (field, formula) in fields {
                    ui.label(*field);
                    let mut ticked = true;
                    let _ = ui.checkbox(&mut ticked, "");
                    ui.label("2330");
                    if columns[2] == "Liability" {
                        ui.label("6100");
                    }
                    let mut calculated = true;
                    let _ = ui.checkbox(&mut calculated, "");
                    ui.label(*formula);
                    let _ = ui.button(">");
                    ui.label(if columns[6] == "Amount" { "0.00" } else { "" });
                    ui.end_row();
                }
            });
        });
}

fn draw_additional(ui: &mut egui::Ui, form: &mut EmployeeForm) {
    ui.horizontal_top(|ui| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label("Emergency Contact");
                egui::Grid::new("employee-emergency")
                    .num_columns(2)
                    .show(ui, |ui| {
                        for (label, field) in [
                            ("Name", &mut form.emergency_name),
                            ("Relationship", &mut form.emergency_relationship),
                            ("Phone 1", &mut form.emergency_phone1),
                            ("Phone 2", &mut form.emergency_phone2),
                        ] {
                            ui.label(label);
                            ui.text_edit_singleline(field);
                            ui.end_row();
                        }
                    });
            });
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label("Demographic Information");
                egui::Grid::new("employee-demographic")
                    .num_columns(2)
                    .show(ui, |ui| {
                        ui.label("Birth date");
                        ui.text_edit_singleline(&mut form.birth_year);
                        ui.end_row();
                        ui.label("Marital status");
                        ui.text_edit_singleline(&mut form.marital_status);
                        ui.end_row();
                        ui.label("Gender");
                        ui.text_edit_singleline(&mut form.gender);
                        ui.end_row();
                        // The reference calls this Ethnic origin; Figtree keeps
                        // the label because SHG routing reads it.
                        ui.label("Ethnic origin");
                        egui::ComboBox::from_id_salt("employee-race")
                            .selected_text(if form.race.is_empty() {
                                "No selection".to_string()
                            } else {
                                form.race.clone()
                            })
                            .show_ui(ui, |ui| {
                                for choice in ["Chinese", "Malay", "Indian", "Eurasian"] {
                                    ui.selectable_value(&mut form.race, choice.to_string(), choice);
                                }
                            });
                        ui.end_row();
                        // Singapore needs religion for the self-help fund; the
                        // reference has no such field.
                        ui.label("Religion");
                        ui.text_edit_singleline(&mut form.religion);
                        ui.end_row();
                    });
            });
        });
    });
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.label("Employment Details");
            ui.horizontal_top(|ui| {
                egui::Grid::new("employee-employment-left")
                    .num_columns(2)
                    .show(ui, |ui| {
                        for (label, field) in [
                            ("Job title", &mut form.job_title),
                            ("Job code", &mut form.job_code),
                            ("Division", &mut form.division),
                            ("Location", &mut form.location),
                            ("Department", &mut form.department),
                            ("Supervisor", &mut form.supervisor),
                        ] {
                            ui.label(label);
                            ui.text_edit_singleline(field);
                            ui.end_row();
                        }
                    });
                egui::Grid::new("employee-employment-right")
                    .num_columns(2)
                    .show(ui, |ui| {
                        for (label, field) in [
                            ("Employment status", &mut form.employment_status),
                            ("Hired", &mut form.hired),
                            ("Terminated", &mut form.terminated),
                            ("Rehired", &mut form.rehired),
                        ] {
                            ui.label(label);
                            ui.text_edit_singleline(field);
                            ui.end_row();
                        }
                    });
                let _ = ui.link(CUSTOMIZE_STATUSES);
            });
        });
    });
}

fn draw_pay(ui: &mut egui::Ui, form: &mut EmployeeForm) {
    egui::Grid::new("employee-pay-head")
        .num_columns(4)
        .show(ui, |ui| {
            ui.label("Pay Method");
            egui::ComboBox::from_id_salt("employee-pay-method")
                .selected_text(form.pay_method.clone())
                .show_ui(ui, |ui| {
                    for choice in [
                        "Hourly - Hours per Period",
                        "Salary",
                        "Hourly - Hourly Rate",
                        "Commission",
                    ] {
                        ui.selectable_value(&mut form.pay_method, choice.to_string(), choice);
                    }
                });
            ui.label("Pay Frequency");
            egui::ComboBox::from_id_salt("employee-pay-frequency")
                .selected_text(form.pay_frequency.clone())
                .show_ui(ui, |ui| {
                    for choice in ["Weekly", "Biweekly", "Semimonthly", "Monthly"] {
                        ui.selectable_value(&mut form.pay_frequency, choice.to_string(), choice);
                    }
                });
            ui.end_row();
            ui.label("Rate Used To Bill Customer");
            ui.text_edit_singleline(&mut form.rate_bill);
            ui.label("Hours Per Pay Period");
            ui.text_edit_singleline(&mut form.hours_per_period);
            ui.end_row();
        });
    egui::Grid::new("employee-pay-types")
        .num_columns(4)
        .striped(true)
        .show(ui, |ui| {
            for heading in ["Pay Type", "Use Defaults", "Account", "Hourly Pay Rate"] {
                ui.strong(heading);
            }
            ui.end_row();
            for name in ["Regular", "Overtime", ""] {
                ui.label(name);
                let mut used = true;
                ui.checkbox(&mut used, "");
                ui.label("");
                ui.label(if name.is_empty() { "" } else { "0.00" });
                ui.end_row();
            }
        });
    ui.horizontal(|ui| {
        let _ = ui.button("Performance Reviews");
        let _ = ui.button("Raise History");
    });
    ui.checkbox(&mut form.eligible_health, "Eligible for health insurance");
    ui.checkbox(&mut form.w2_electronic, "Receives W-2 electronically");
    ui.separator();
    // Singapore pay details the statutes read.
    egui::Grid::new("employee-pay-sg")
        .num_columns(2)
        .show(ui, |ui| {
            for (label, field) in [
                ("Birth year", &mut form.birth_year),
                ("Residency", &mut form.residency),
                ("Base wage", &mut form.base_wage),
            ] {
                ui.label(label);
                ui.text_edit_singleline(field);
                ui.end_row();
            }
        });
    ui.horizontal(|ui| {
        ui.label("SHG");
        egui::ComboBox::from_id_salt("employee-shg")
            .selected_text(form.shg_override.clone())
            .show_ui(ui, |ui| {
                for choice in ["Auto", "None", "CDAC", "SINDA", "ECF", "MBMF"] {
                    ui.selectable_value(&mut form.shg_override, choice.to_string(), choice);
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> figtree_store::CompanyDb {
        let mut db = figtree_store::CompanyDb::open_memory().expect("company");
        db.create_company(
            "SYNTHETIC PARITY FIXTURE",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
            true,
            true,
        )
        .expect("create");
        db
    }

    fn filled() -> EmployeeForm {
        EmployeeForm {
            code: "E010".into(),
            first: "Synthetic".into(),
            last: "Worker".into(),
            base_wage: "3,000.00".into(),
            ..EmployeeForm::new()
        }
    }

    #[test]
    fn the_name_is_first_and_last_as_the_register_prints_it() {
        assert_eq!(filled().full_name(), "Synthetic Worker");
    }

    #[test]
    fn saving_keeps_the_wage_and_the_contact_block() {
        let mut db = company();
        let mut form = filled();
        form.email = "worker@example.invalid".into();
        form.store(&mut db).expect("save");
        let loaded = EmployeeForm::load(&db, "E010");
        assert_eq!(loaded.full_name(), "Synthetic Worker");
        assert_eq!(loaded.base_wage, "3,000.00");
        assert_eq!(loaded.email, "worker@example.invalid");
    }

    #[test]
    fn a_blank_id_or_name_is_refused_in_the_reference_wording() {
        let form = EmployeeForm::new();
        assert_eq!(
            form.employee().map(|_| ()),
            Err("You must enter a value in the Employee ID field before continuing.".to_string())
        );
        let nameless = EmployeeForm {
            code: "E011".into(),
            ..EmployeeForm::new()
        };
        assert_eq!(
            nameless.employee().map(|_| ()),
            Err("You must enter a value in the Name field before continuing.".to_string())
        );
    }
}

#[cfg(test)]
mod tab_tests {
    use super::*;

    #[test]
    fn the_vacation_and_sick_panels_carry_their_sentences() {
        assert!(NO_VACATION_POLICY.contains("There are no vacation policies"));
        assert!(NO_SICK_POLICY.contains("There are no sick time policies"));
    }

    #[test]
    fn the_pay_field_maps_use_singapore_deductions() {
        assert_eq!(EMPLOYEE_FIELDS_SG[0], ("Cpf_Employee", "CPF EE"));
        assert_eq!(COMPANY_FIELDS_SG[0], ("Cpf_Employer_C", "CPF ER"));
        assert_eq!(EMPLOYEE_FIELD_COLUMNS.len(), 7);
        assert_eq!(COMPANY_FIELD_COLUMNS[2], "Liability");
    }
}
