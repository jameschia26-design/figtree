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
    // OK, Cancel and Help stand in a column at the right; the Custom Fields
    // box holds the five labels and the note under them (capture p-287).
    ui.horizontal_top(|ui| {
        // A frame keeps its parent's horizontal layout, so the box gets its own
        // column or its rows run sideways.
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(458.0);
                ui.set_max_width(458.0);
                ui.label("Custom Fields");
                egui::Grid::new("job-defaults-fields")
                    .num_columns(3)
                    .spacing([6.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("");
                        ui.label("Field Labels");
                        ui.label("Enabled");
                        ui.end_row();
                        for (index, field) in defaults.fields.iter_mut().enumerate() {
                            ui.label(format!("{}.", index + 1));
                            ui.add(
                                egui::TextEdit::singleline(&mut field.label).desired_width(120.0),
                            );
                            ui.checkbox(&mut field.enabled, "");
                            ui.end_row();
                        }
                    });
                ui.add_space(8.0);
                ui.add(egui::Label::new(NOTE).wrap());
            });
        });
        ui.vertical(|ui| {
            if ui
                .add_sized(egui::vec2(70.0, 22.0), egui::Button::new("OK"))
                .clicked()
            {
                defaults.save_requested = true;
            }
            let _ = ui.add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Cancel"));
            let _ = ui.add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Help"));
        });
    });
    if let Some(message) = &defaults.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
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
