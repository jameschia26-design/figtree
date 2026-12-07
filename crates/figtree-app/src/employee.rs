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
    pub address: String,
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
        ] {
            if let Ok(Some(value)) = db.setting(&format!("employee.{code}.{name}")) {
                *field = value;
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
        ] {
            db.set_setting(&format!("employee.{}.{name}", self.code.trim()), value)
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }
}

pub fn draw_employee(ui: &mut egui::Ui, form: &mut EmployeeForm) {
    egui::Grid::new("employee-head")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Employee ID");
            ui.text_edit_singleline(&mut form.code);
            ui.end_row();
            ui.label("Name");
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut form.first);
                ui.text_edit_singleline(&mut form.middle);
                ui.text_edit_singleline(&mut form.last);
                ui.text_edit_singleline(&mut form.suffix);
                ui.text_edit_singleline(&mut form.nickname);
            });
            ui.end_row();
        });
    ui.horizontal(|ui| {
        for kind in ["Employee", "Sales Rep", "Both"] {
            let selected = form.kind == kind;
            if ui.radio(selected, kind).clicked() {
                form.kind = kind.to_string();
            }
        }
        ui.checkbox(&mut form.inactive, "Inactive");
    });
    ui.separator();
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut form.tab, index, *tab);
        }
    });
    match form.tab {
        0 => {
            egui::Grid::new("employee-general")
                .num_columns(2)
                .show(ui, |ui| {
                    for (label, field) in [
                        ("Address", &mut form.address),
                        ("City", &mut form.city),
                        ("State", &mut form.state),
                        ("Zip", &mut form.zip),
                        ("Country", &mut form.country),
                        ("E-mail", &mut form.email),
                        ("E-mail 2", &mut form.email2),
                        ("Home phone", &mut form.home_phone),
                        ("Work phone", &mut form.work_phone),
                        ("Mobile phone", &mut form.mobile_phone),
                        ("Type", &mut form.employee_type),
                    ] {
                        ui.label(label);
                        ui.text_edit_singleline(field);
                        ui.end_row();
                    }
                });
        }
        2 => {
            egui::Grid::new("employee-pay")
                .num_columns(2)
                .show(ui, |ui| {
                    for (label, field) in [
                        ("Birth year", &mut form.birth_year),
                        ("Residency", &mut form.residency),
                        ("Race", &mut form.race),
                        ("Religion", &mut form.religion),
                        ("Base wage", &mut form.base_wage),
                    ] {
                        ui.label(label);
                        ui.text_edit_singleline(field);
                        ui.end_row();
                    }
                });
            // The fund the reference lets you pick, or Auto to route by race
            // and religion.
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
        _ => {
            ui.label(format!("The {} tab is not built yet.", TABS[form.tab]));
        }
    }
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        form.save_requested = true;
    }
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
