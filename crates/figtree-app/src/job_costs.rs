//! Maintain Phases and Maintain Cost Codes (captures p-328 and p-329).
//!
//! Both are the same small record: an ID, a description, an inactive tick and a
//! cost type. A phase may instead take its cost from cost codes, which is the
//! second radio on the phase window. Records live in the company's settings as
//! JSON, so no schema change is needed.

use serde::{Deserialize, Serialize};

pub const TOOLBAR: [&str; 8] = [
    "Close",
    "New",
    "List",
    "Save",
    "Save & New",
    "Delete",
    "Change ID",
    "Help",
];
pub const COST_TYPES: [&str; 5] = [
    "Labor",
    "Materials",
    "Expense",
    "Equipment",
    "Subcontractor",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseRecord {
    pub id: String,
    pub description: String,
    pub inactive: bool,
    /// True when this phase takes its cost from cost codes rather than a type.
    pub uses_cost_codes: bool,
    pub cost_type: String,
}

impl Default for PhaseRecord {
    fn default() -> Self {
        Self {
            id: String::new(),
            description: String::new(),
            inactive: false,
            uses_cost_codes: false,
            cost_type: COST_TYPES[0].to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostCodeRecord {
    pub id: String,
    pub description: String,
    pub inactive: bool,
    pub cost_type: String,
}

impl Default for CostCodeRecord {
    fn default() -> Self {
        Self {
            id: String::new(),
            description: String::new(),
            inactive: false,
            cost_type: COST_TYPES[0].to_string(),
        }
    }
}

fn check(id: &str, description: &str, what: &str) -> Result<(), String> {
    if id.trim().is_empty() {
        return Err(format!(
            "You must enter a value in the {what} ID field before continuing."
        ));
    }
    if description.trim().is_empty() {
        return Err(
            "You must enter a value in the Description field before continuing.".to_string(),
        );
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhasesWindow {
    pub records: Vec<PhaseRecord>,
    pub draft: PhaseRecord,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl PhasesWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let records = db
            .setting("phases")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            records,
            ..Self::default()
        }
    }

    /// Saves the draft, replacing a phase with the same ID.
    pub fn save(&mut self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        check(&self.draft.id, &self.draft.description, "Phase")?;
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
        db.set_setting("phases", &text)
            .map_err(|error| error.to_string())
    }

    pub fn delete(&mut self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let id = self.draft.id.trim().to_string();
        self.records
            .retain(|record| !record.id.eq_ignore_ascii_case(&id));
        let text = serde_json::to_string(&self.records).map_err(|error| error.to_string())?;
        db.set_setting("phases", &text)
            .map_err(|error| error.to_string())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostCodesWindow {
    pub records: Vec<CostCodeRecord>,
    pub draft: CostCodeRecord,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl CostCodesWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let records = db
            .setting("costcodes")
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
        check(&self.draft.id, &self.draft.description, "Cost Code")?;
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
        db.set_setting("costcodes", &text)
            .map_err(|error| error.to_string())
    }
}

pub fn draw_phases(ui: &mut egui::Ui, window: &mut PhasesWindow) {
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let _ = ui.button(label);
        }
    });
    ui.heading("Maintain Phases");
    ui.horizontal(|ui| {
        ui.label("*Phase ID:");
        ui.text_edit_singleline(&mut window.draft.id);
        ui.label("◀");
        ui.label("▶");
        ui.checkbox(&mut window.draft.inactive, "Inactive");
    });
    ui.horizontal(|ui| {
        ui.label("Description:");
        ui.text_edit_singleline(&mut window.draft.description);
    });
    ui.radio_value(
        &mut window.draft.uses_cost_codes,
        false,
        "This phase uses the cost type:",
    );
    ui.horizontal(|ui| {
        ui.text_edit_singleline(&mut window.draft.cost_type);
        ui.radio_value(
            &mut window.draft.uses_cost_codes,
            true,
            "This phase uses cost codes:",
        );
    });
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        window.save_requested = true;
    }
}

pub fn draw_cost_codes(ui: &mut egui::Ui, window: &mut CostCodesWindow) {
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let _ = ui.button(label);
        }
    });
    ui.heading("Maintain Cost Codes");
    ui.horizontal(|ui| {
        ui.label("*Cost Code ID:");
        ui.text_edit_singleline(&mut window.draft.id);
        ui.label("◀");
        ui.label("▶");
        ui.checkbox(&mut window.draft.inactive, "Inactive");
    });
    ui.horizontal(|ui| {
        ui.label("Description:");
        ui.text_edit_singleline(&mut window.draft.description);
    });
    ui.horizontal(|ui| {
        ui.label("This cost code uses the cost type:");
        ui.text_edit_singleline(&mut window.draft.cost_type);
    });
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
    fn a_phase_needs_an_id_and_a_description() {
        let db = company();
        let mut window = PhasesWindow::default();
        assert_eq!(
            window.save(&db),
            Err("You must enter a value in the Phase ID field before continuing.".to_string())
        );
        window.draft.id = "P1".into();
        assert_eq!(
            window.save(&db),
            Err("You must enter a value in the Description field before continuing.".to_string())
        );
        window.draft.description = "Rough-in".into();
        assert_eq!(window.save(&db), Ok(()));
        assert_eq!(window.records.len(), 1);
        assert_eq!(window.records[0].cost_type, "Labor");
        assert!(!window.records[0].uses_cost_codes);
    }

    #[test]
    fn saving_the_same_id_twice_replaces_and_cost_codes_survive_a_reload() {
        let db = company();
        let mut window = CostCodesWindow::default();
        window.draft.id = "CC1".into();
        window.draft.description = "Wiring".into();
        window.save(&db).expect("save");
        window.draft.description = "Wiring and conduit".into();
        window.save(&db).expect("save again");
        assert_eq!(window.records.len(), 1);
        let reloaded = CostCodesWindow::load(&db);
        assert_eq!(reloaded.records[0].description, "Wiring and conduit");
    }
}
