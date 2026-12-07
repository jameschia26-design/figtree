//! Job Defaults: the five custom field labels every job screen offers.
//!
//! Capture p-287 shows a single Custom Fields tab with the three labels already
//! filled in and all five enabled.

use serde::{Deserialize, Serialize};

pub const NOTE: &str = "Custom fields can be used to enter extra information about jobs. Use the fields above to label them on all your job screens. The enabled box must be checked for text to be entered.";

pub const CAPTURED_LABELS: [&str; 5] = [
    "Second Contact",
    "Special Instruct",
    "Site Phone #",
    "Contact Date",
    "Work Phone #",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobField {
    pub label: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobDefaults {
    pub fields: Vec<JobField>,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for JobDefaults {
    fn default() -> Self {
        Self::captured()
    }
}

impl JobDefaults {
    pub fn captured() -> Self {
        Self {
            fields: CAPTURED_LABELS
                .iter()
                .map(|label| JobField {
                    label: (*label).to_string(),
                    enabled: true,
                })
                .collect(),
            save_requested: false,
            message: None,
        }
    }

    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut defaults = Self::captured();
        if let Ok(Some(text)) = db.setting("job.defaults") {
            if let Ok(saved) = serde_json::from_str::<JobDefaults>(&text) {
                if saved.fields.len() == 5 {
                    defaults.fields = saved.fields;
                }
            }
        }
        defaults.save_requested = false;
        defaults.message = None;
        defaults
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("job.defaults", &text)
            .map_err(|error| error.to_string())
    }
}

pub fn draw_job_defaults(ui: &mut egui::Ui, defaults: &mut JobDefaults) {
    ui.label("Custom Fields");
    ui.horizontal(|ui| {
        ui.label("Field Labels");
        ui.label("Enabled");
    });
    for (index, field) in defaults.fields.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("{}.", index + 1));
            ui.text_edit_singleline(&mut field.label);
            ui.checkbox(&mut field.enabled, "");
        });
    }
    ui.label(NOTE);
    if let Some(message) = &defaults.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("OK").clicked() {
        defaults.save_requested = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_captured_labels_are_enabled() {
        let defaults = JobDefaults::captured();
        assert_eq!(defaults.fields.len(), 5);
        assert_eq!(defaults.fields[0].label, "Second Contact");
        assert_eq!(defaults.fields[4].label, "Work Phone #");
        assert!(defaults.fields.iter().all(|field| field.enabled));
    }
}
