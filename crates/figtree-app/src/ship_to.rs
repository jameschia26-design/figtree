//! Ship To Address (pawlegacy.dll:IDDLG_SOSHIPTO).
//!
//! The invoice keeps the address inline, as capture p-160 shows; this dialog is
//! the editor behind its Ship To button, with the reference's own labels.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipTo {
    pub name: String,
    pub address1: String,
    pub address2: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub drop_ship: bool,
    /// Set by OK, read by the shell, which copies the fields back.
    #[serde(skip)]
    pub ok_requested: bool,
    #[serde(skip)]
    pub cancel_requested: bool,
}

impl ShipTo {
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                for (caption, cancel) in [("OK", false), ("Cancel", true)] {
                    let size = egui::vec2(66.0, 22.0);
                    if ui.add_sized(size, egui::Button::new(caption)).clicked() {
                        if cancel {
                            self.cancel_requested = true;
                        } else {
                            self.ok_requested = true;
                        }
                    }
                }
                let _ = ui.add_sized(egui::vec2(66.0, 22.0), egui::Button::new("Help"));
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.checkbox(&mut self.drop_ship, "Drop Ship");
                ui.separator();
                for (label, field) in [
                    ("Name:", &mut self.name),
                    ("Address:", &mut self.address1),
                    ("", &mut self.address2),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        ui.add(egui::TextEdit::singleline(field).desired_width(150.0));
                    });
                }
                ui.horizontal(|ui| {
                    ui.label("City, State  Zip:");
                    ui.add(egui::TextEdit::singleline(&mut self.city).desired_width(100.0));
                    ui.add(egui::TextEdit::singleline(&mut self.state).desired_width(30.0));
                    ui.add(egui::TextEdit::singleline(&mut self.zip).desired_width(60.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Country:");
                    ui.add(egui::TextEdit::singleline(&mut self.country).desired_width(80.0));
                });
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialog_starts_empty_with_drop_ship_clear() {
        let ship = ShipTo::default();
        assert!(!ship.drop_ship);
        assert!(ship.name.is_empty());
        assert!(ship.country.is_empty());
    }
}
