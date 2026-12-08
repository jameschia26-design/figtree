//! General Ledger Defaults.
//!
//! Two tabs from captures p-277 (Rounding Account) and p-278 (Account Segments).
//! The rounding account is the account the close writes its pennies to; the
//! segments describe how the company's account numbers are built.

use serde::{Deserialize, Serialize};

pub const TABS: [&str; 2] = ["Rounding Account", "Account Segments"];
pub const MAX_ACCOUNT_LENGTH: u32 = 15;
pub const STRUCTURE_NOTE: &str =
    "[Total includes the sum of the lengths plus the segment separators. Maximum account length is 15.]";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    pub description: String,
    pub length: String,
    pub separator: String,
}

impl Default for Segment {
    fn default() -> Self {
        Self {
            description: String::new(),
            length: String::new(),
            separator: "/".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlDefaults {
    pub rounding_number: String,
    pub rounding_description: String,
    pub segments: Vec<Segment>,
    #[serde(skip)]
    pub tab: usize,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for GlDefaults {
    fn default() -> Self {
        Self::blank()
    }
}

impl GlDefaults {
    /// A blank window: the reference also opens with no segments on a new company.
    pub fn blank() -> Self {
        Self {
            rounding_number: String::new(),
            rounding_description: String::new(),
            segments: vec![Segment::default(); 5],
            tab: 0,
            save_requested: false,
            message: None,
        }
    }

    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut window = Self::blank();
        if let Ok(Some(text)) = db.setting("gl.defaults") {
            if let Ok(saved) = serde_json::from_str::<GlDefaults>(&text) {
                window.rounding_number = saved.rounding_number;
                window.rounding_description = saved.rounding_description;
                if saved.segments.len() == 5 {
                    window.segments = saved.segments;
                }
            }
        }
        window
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("gl.defaults", &text)
            .map_err(|error| error.to_string())
    }

    /// Total account length: the segment lengths plus one separator per join.
    pub fn total_length(&self) -> u32 {
        let filled: Vec<&Segment> = self
            .segments
            .iter()
            .filter(|segment| !segment.description.trim().is_empty() || self.length(segment) > 0)
            .collect();
        let lengths: u32 = filled.iter().map(|segment| self.length(segment)).sum();
        let separators = filled.len().saturating_sub(1) as u32;
        lengths + separators
    }

    fn length(&self, segment: &Segment) -> u32 {
        segment.length.trim().parse().unwrap_or(0)
    }

    /// Refuses a structure longer than the chart allows.
    pub fn check(&self) -> Result<(), String> {
        if self.total_length() > MAX_ACCOUNT_LENGTH {
            return Err(format!(
                "The total account length cannot be more than {MAX_ACCOUNT_LENGTH}."
            ));
        }
        if self
            .segments
            .iter()
            .any(|segment| !segment.length.trim().is_empty() && self.length(segment) == 0)
        {
            return Err("A segment length must be a whole number.".to_string());
        }
        Ok(())
    }
}

pub fn draw_gl_defaults(ui: &mut egui::Ui, defaults: &mut GlDefaults) {
    // Two tabs over an empty body, with OK, Cancel and Help in a column at the
    // right (capture p-277).
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_min_width(360.0);
            ui.horizontal(|ui| {
                for (index, tab) in TABS.iter().enumerate() {
                    ui.selectable_value(&mut defaults.tab, index, *tab);
                }
            });
            // The capture's account list is a fixed band, not the window's
            // remainder (p-277); filling it made the window 12 px too tall.
            let height = 170.0_f32;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_height(height);
                    if defaults.tab == 0 {
                        ui.group(|ui| {
                            ui.vertical(|ui| {
                                ui.label("Rounding Account");
                                egui::Grid::new("rounding-account")
                                    .num_columns(2)
                                    .spacing([10.0, 6.0])
                                    .show(ui, |ui| {
                                        ui.label("Number");
                                        ui.label("Description");
                                        ui.end_row();
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                egui::TextEdit::singleline(
                                                    &mut defaults.rounding_number,
                                                )
                                                .desired_width(60.0),
                                            );
                                            let _ = ui.button("..");
                                        });
                                        // The description is the chart account's,
                                        // so it is read rather than typed.
                                        ui.label(defaults.rounding_description.clone());
                                        ui.end_row();
                                    });
                            });
                        });
                    } else {
                        egui::Grid::new("account-segments")
                            .num_columns(4)
                            .show(ui, |ui| {
                                ui.label("");
                                ui.label("Segment Description");
                                ui.label("Length");
                                ui.label("Separator");
                                ui.end_row();
                                for (index, segment) in defaults.segments.iter_mut().enumerate() {
                                    ui.label((index + 1).to_string());
                                    ui.text_edit_singleline(&mut segment.description);
                                    ui.text_edit_singleline(&mut segment.length);
                                    ui.text_edit_singleline(&mut segment.separator);
                                    ui.end_row();
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.label("Total Account Length");
                            ui.monospace(defaults.total_length().to_string());
                        });
                        ui.label("Account Structure");
                        ui.label(STRUCTURE_NOTE);
                    }
                });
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
            if let Some(message) = &defaults.message {
                ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_total_length_adds_the_separators() {
        let mut defaults = GlDefaults::blank();
        defaults.segments[0].description = "Company".into();
        defaults.segments[0].length = "4".into();
        defaults.segments[1].description = "Account".into();
        defaults.segments[1].length = "4".into();
        // 4 + 4 plus the one separator between them.
        assert_eq!(defaults.total_length(), 9);
        assert_eq!(defaults.check(), Ok(()));
    }

    #[test]
    fn a_structure_over_fifteen_is_refused() {
        let mut defaults = GlDefaults::blank();
        for segment in &mut defaults.segments {
            segment.description = "Part".into();
            segment.length = "4".into();
        }
        // Five fours plus four separators is 24.
        assert_eq!(defaults.total_length(), 24);
        assert_eq!(
            defaults.check(),
            Err("The total account length cannot be more than 15.".to_string())
        );
    }
}
