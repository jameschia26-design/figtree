//! User-Maintained Payroll Formulas (captures p-336 and the three refusals
//! after it).
//!
//! Singapore payroll takes its rates from the statutory tables in
//! `figtree-payroll`, so these user formulas are kept as a record only: they
//! are stored, listed and validated, and the payroll engine does not read them.
//! That divergence is recorded in the golden.

use serde::{Deserialize, Serialize};

pub const TOOLBAR: [&str; 5] = ["Close", "New", "Save", "Delete", "Help"];
pub const CLASSIFY: [&str; 4] = ["Tax", "Deduction", "Addition", "Employer Contribution"];
pub const AGENCIES: [&str; 5] = ["Federal", "State", "Local", "CPF", "Other"];
pub const EFFECTS: [&str; 4] = [
    "Subtracts from gross",
    "Adds to gross",
    "Employer paid",
    "Does not affect gross",
];
pub const FILING_STATUS: [&str; 4] = ["All", "Single", "Married", "Head of Household"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Formula {
    pub id: String,
    pub name: String,
    pub classify: String,
    pub agency: String,
    pub effect: String,
    pub filing_status: String,
    pub filter: bool,
    pub formula: String,
}

impl Default for Formula {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            classify: CLASSIFY[0].to_string(),
            agency: AGENCIES[0].to_string(),
            effect: EFFECTS[0].to_string(),
            filing_status: FILING_STATUS[0].to_string(),
            filter: false,
            formula: String::new(),
        }
    }
}

impl Formula {
    /// The reference's refusals, in the order it shows them.
    pub fn check(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("Please enter an ID. (* = required field)".to_string());
        }
        if self.name.trim().is_empty() {
            return Err(
                "Please enter a name. (*=required field)\nThe formula name must include the name followed by the 2-digit effective year. (Example:  FICA 09)"
                    .to_string(),
            );
        }
        if self.formula.trim().is_empty() {
            return Err(
                "Please enter a formula. (*=required field)\nThe formula must include the ANSWER function followed by an equal sign (=). (Example: ANSWER = 1)"
                    .to_string(),
            );
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormulasWindow {
    pub records: Vec<Formula>,
    pub draft: Formula,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl FormulasWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let records = db
            .setting("payroll.formulas")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            records,
            ..Self::default()
        }
    }

    pub fn save(&mut self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        self.draft.check()?;
        let draft = self.draft.clone();
        match self
            .records
            .iter_mut()
            .find(|record| record.id.eq_ignore_ascii_case(&draft.id))
        {
            Some(existing) => *existing = draft,
            None => self.records.push(draft),
        }
        self.records.sort_by(|a, b| a.id.cmp(&b.id));
        let text = serde_json::to_string(&self.records).map_err(|error| error.to_string())?;
        db.set_setting("payroll.formulas", &text)
            .map_err(|error| error.to_string())
    }
}

pub fn draw_formulas(ui: &mut egui::Ui, window: &mut FormulasWindow) {
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let _ = ui.button(label);
        }
    });
    ui.heading("User-Maintained Payroll Formulas");
    ui.horizontal(|ui| {
        ui.label("*Formula ID:");
        ui.text_edit_singleline(&mut window.draft.id);
        ui.label("◀");
        ui.label("▶");
        ui.label("*How do you classify this formula?");
        egui::ComboBox::from_id_salt("formula-classify")
            .selected_text(window.draft.classify.clone())
            .show_ui(ui, |ui| {
                for option in CLASSIFY {
                    ui.selectable_value(&mut window.draft.classify, option.to_string(), option);
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("*Name:");
        ui.add(
            egui::TextEdit::singleline(&mut window.draft.name)
                .hint_text("Enter name and 2-digit year"),
        );
        ui.label("example: FICA 09");
        ui.label("Tax agency:");
        egui::ComboBox::from_id_salt("formula-agency")
            .selected_text(window.draft.agency.clone())
            .show_ui(ui, |ui| {
                for option in AGENCIES {
                    ui.selectable_value(&mut window.draft.agency, option.to_string(), option);
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("Effect on gross pay:");
        egui::ComboBox::from_id_salt("formula-effect")
            .selected_text(window.draft.effect.clone())
            .show_ui(ui, |ui| {
                for option in EFFECTS {
                    ui.selectable_value(&mut window.draft.effect, option.to_string(), option);
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("Filing status:");
        egui::ComboBox::from_id_salt("formula-filing")
            .selected_text(window.draft.filing_status.clone())
            .show_ui(ui, |ui| {
                for option in FILING_STATUS {
                    ui.selectable_value(
                        &mut window.draft.filing_status,
                        option.to_string(),
                        option,
                    );
                }
            });
        ui.checkbox(
            &mut window.draft.filter,
            "Use this formula as a filter on the Payroll Tax report",
        );
    });
    ui.label("*Formula:");
    ui.add(
        egui::TextEdit::multiline(&mut window.draft.formula)
            .desired_rows(10)
            .desired_width(f32::INFINITY),
    );
    ui.label("Next Step: Add this formula to Employee Defaults.");
    ui.label("Keep your formulas up-to-date — subscribe to the Payroll Tax Update Service.");
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        window.save_requested = true;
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

    #[test]
    fn the_three_refusals_come_in_the_reference_order() {
        let db = company();
        let mut window = FormulasWindow::default();
        assert_eq!(
            window.save(&db),
            Err("Please enter an ID. (* = required field)".to_string())
        );
        window.draft.id = "CPF26".into();
        assert!(window
            .save(&db)
            .unwrap_err()
            .starts_with("Please enter a name."));
        window.draft.name = "CPF 26".into();
        assert!(window
            .save(&db)
            .unwrap_err()
            .starts_with("Please enter a formula."));
        window.draft.formula = "ANSWER = 1".into();
        assert_eq!(window.save(&db), Ok(()));
        assert_eq!(window.records.len(), 1);
        assert_eq!(window.records[0].classify, "Tax");
        assert_eq!(window.records[0].agency, "Federal");
        assert_eq!(window.records[0].effect, "Subtracts from gross");
        assert_eq!(window.records[0].filing_status, "All");
    }
}
