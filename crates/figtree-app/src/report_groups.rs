//! Report Groups (pawlegacy.dll:155).
//!
//! The editor the Reports window's Group button opens: the report index down
//! the left with its description, the group name and description on the right,
//! and Add/Remove between them. Groups live in the company's settings so a
//! saved group survives the window.

use figtree_store::CompanyDb;
use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Report Groups";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportGroups {
    pub group_name: String,
    pub group_description: String,
    pub groups: Vec<String>,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub close_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl ReportGroups {
    pub fn load(db: &CompanyDb) -> Self {
        let mut groups = Self::default();
        if let Ok(Some(text)) = db.setting("report.groups") {
            if let Ok(saved) = serde_json::from_str::<Self>(&text) {
                groups.group_name = saved.group_name;
                groups.group_description = saved.group_description;
                groups.groups = saved.groups;
            }
        }
        groups
    }

    pub fn save(&mut self, db: &CompanyDb) -> bool {
        if self.group_name.trim().is_empty() {
            // The template's own field is the group's name, so a blank one is
            // not a group at all.
            self.message = Some("A report group needs a name.".to_string());
            return false;
        }
        if !self
            .groups
            .iter()
            .any(|name| name == self.group_name.as_str())
        {
            self.groups.push(self.group_name.clone());
        }
        self.message = None;
        let text = serde_json::to_string(self).unwrap_or_default();
        db.set_setting("report.groups", &text).is_ok()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui, reports: &[String]) {
        ui.horizontal(|ui| {
            for label in ["Close", "Save", "Help"] {
                if ui.button(label).clicked() {
                    match label {
                        "Save" => self.save_requested = true,
                        "Close" => self.close_requested = true,
                        _ => {}
                    }
                }
            }
        });
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label("Report Index:");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_size(egui::vec2(150.0, 110.0));
                    egui::ScrollArea::vertical()
                        .id_salt("report-index")
                        .max_height(110.0)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                for name in reports {
                                    ui.label(name.as_str());
                                }
                            });
                        });
                });
                ui.label("Description of Report:");
                ui.add(
                    egui::TextEdit::multiline(&mut String::new())
                        .desired_width(150.0)
                        .desired_rows(3),
                );
            });
            ui.vertical(|ui| {
                if ui.button("Add").clicked() && !self.group_name.trim().is_empty() {
                    self.groups.push(self.group_name.clone());
                }
                if ui.button("Remove").clicked() {
                    self.groups.retain(|name| name != self.group_name.as_str());
                }
            });
            ui.vertical(|ui| {
                ui.label("Report Group Name:");
                ui.add(egui::TextEdit::singleline(&mut self.group_name).desired_width(150.0));
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_size(egui::vec2(150.0, 110.0));
                    egui::ScrollArea::vertical()
                        .id_salt("report-group-list")
                        .max_height(110.0)
                        .show(ui, |ui| {
                            let mut chosen = None;
                            for (index, name) in self.groups.iter().enumerate() {
                                if ui.selectable_label(false, name.as_str()).clicked() {
                                    chosen = Some(index);
                                }
                            }
                            if let Some(index) = chosen {
                                self.group_name = self.groups[index].clone();
                            }
                        });
                });
                ui.label("Description of Report Group:");
                ui.add(
                    egui::TextEdit::multiline(&mut self.group_description)
                        .desired_width(150.0)
                        .desired_rows(3),
                );
            });
        });
        if let Some(message) = &self.message {
            ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_needs_a_name_and_survives_the_window() {
        let db = CompanyDb::open_memory().unwrap();
        let mut groups = ReportGroups::load(&db);
        assert!(!groups.save(&db), "a blank name is refused");
        assert_eq!(
            groups.message.as_deref(),
            Some("A report group needs a name.")
        );
        groups.group_name = "Month End".into();
        assert!(groups.save(&db));
        assert_eq!(
            ReportGroups::load(&db).groups,
            vec!["Month End".to_string()]
        );
    }
}
