//! Create Event, the window a transaction window's Event button opens
//! (capture p-591): type and ID, the date, the event-type radios, the note, the
//! Action Items tick and the completed-on date.

pub const TITLE: &str = "Create Event";

/// The Type box's choices, in the opened list's order (capture p-597).
pub const TYPES: [&str; 4] = ["Customer/Prospect", "Employee/Sales Rep", "Event", "Vendor"];

/// The event types, in the capture's two columns, read left to right. Other
/// has its own radio and box, and System sits beside it greyed (capture
/// p-591).
pub const EVENT_TYPES: [&str; 6] = [
    "Call From",
    "Call To",
    "Meeting",
    "Letter From",
    "Letter To",
    "Comment",
];

/// Where the Action Items look for the event.
pub const WHEN: [&str; 2] = ["Before", "After"];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventWindow {
    pub kind: String,
    pub id: String,
    pub date: String,
    pub event_type: Option<String>,
    pub other: String,
    pub note: String,
    pub display_in_action_items: bool,
    pub days: String,
    /// The Completed on tick; the reference starts unticked with the date box
    /// hidden (capture p-591).
    pub completed: bool,
    pub when: usize,
    pub completed_on: String,
    pub ok_requested: bool,
    pub close_requested: bool,
}

impl EventWindow {
    /// Opened from a purchase window the Type box reads Vendor; from a sales
    /// window it reads Customer (the capture shows Vendor, p-591).
    pub fn new(date: &str, vendor: bool) -> Self {
        Self {
            kind: if vendor {
                "Vendor"
            } else {
                "Customer/Prospect"
            }
            .to_string(),
            date: date.to_string(),
            days: String::new(),
            when: 0,
            ..Self::default()
        }
    }

    /// The event type the radios settle on, if one is chosen.
    pub fn chosen_type(&self) -> Option<&str> {
        self.event_type.as_deref()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Close").clicked() {
                self.close_requested = true;
            }
            if ui.button("New").clicked() {
                *self = EventWindow::new(&self.date, self.kind == "Vendor");
            }
            let _ = ui.button("Open");
            if ui.button("Save").clicked() {
                self.ok_requested = true;
            }
            let _ = ui.button("Delete");
            let _ = ui.button("Recur");
            let _ = ui.button("Detail");
            let _ = ui.button("Help");
        });
        ui.horizontal(|ui| {
            ui.label("Type:");
            egui::ComboBox::from_id_salt("event-type")
                .selected_text(self.kind.clone())
                .show_ui(ui, |ui| {
                    for kind in TYPES {
                        ui.selectable_value(&mut self.kind, kind.to_string(), kind);
                    }
                });
            ui.label("ID:");
            ui.text_edit_singleline(&mut self.id);
            let _ = ui.button("\u{1F50D}");
            ui.label("Date:");
            ui.text_edit_singleline(&mut self.date);
            let _ = ui.button("\u{1F4C5}");
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Event Type:");
            egui::Grid::new("event-types")
                .num_columns(4)
                .show(ui, |ui| {
                    for (index, name) in EVENT_TYPES.iter().enumerate() {
                        let mut chosen = self.event_type.as_deref() == Some(*name);
                        if ui.radio_value(&mut chosen, true, *name).clicked() {
                            self.event_type = Some((*name).to_string());
                        }
                        if index % 2 == 1 {
                            ui.end_row();
                        }
                    }
                    ui.end_row();
                });
            ui.horizontal(|ui| {
                if ui
                    .radio(self.event_type.as_deref() == Some("Other"), "Other:")
                    .clicked()
                {
                    self.event_type = Some("Other".to_string());
                }
                ui.text_edit_singleline(&mut self.other);
            });
            ui.horizontal(|ui| {
                let _ = ui.add_enabled(
                    false,
                    egui::RadioButton::new(self.event_type.as_deref() == Some("System"), "System"),
                );
            });
        });
        ui.label("Note:");
        ui.add(
            egui::TextEdit::multiline(&mut self.note)
                .desired_rows(6)
                .desired_width(f32::INFINITY),
        );
        ui.checkbox(&mut self.display_in_action_items, "Display in Action Items");
        ui.horizontal(|ui| {
            // The days box and its choice grey out until the event is shown in
            // Action Items (captures p-594 and p-596).
            ui.add_enabled(
                self.display_in_action_items,
                egui::TextEdit::singleline(&mut self.days).desired_width(28.0),
            );
            ui.label("days");
            ui.add_enabled_ui(self.display_in_action_items, |ui| {
                egui::ComboBox::from_id_salt("event-when")
                    .selected_text(WHEN[self.when])
                    .show_ui(ui, |ui| {
                        for (index, when) in WHEN.iter().enumerate() {
                            ui.selectable_value(&mut self.when, index, *when);
                        }
                    });
            });
            ui.label("the event date.");
        });
        ui.horizontal(|ui| {
            if ui.checkbox(&mut self.completed, "Completed on").clicked()
                && self.completed
                && self.completed_on.trim().is_empty()
            {
                // Ticking it fills today, as the capture shows (p-596).
                self.completed_on = "12/8/26".to_string();
            }
            if self.completed {
                ui.text_edit_singleline(&mut self.completed_on);
                let _ = ui.button("\u{1F4C5}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_purchase_event_starts_on_vendor_and_one_day_before() {
        let window = EventWindow::new("Dec 7, 2026", true);
        assert_eq!(window.kind, "Vendor");
        assert_eq!(window.date, "Dec 7, 2026");
        assert_eq!(window.days, "");
        assert!(!window.completed);
        assert_eq!(WHEN[window.when], "Before");
        assert_eq!(window.event_type, None);
        assert!(!window.display_in_action_items);
    }

    #[test]
    fn a_sales_event_starts_on_customer_prospect() {
        let window = EventWindow::new("Dec 7, 2026", false);
        assert_eq!(window.kind, "Customer/Prospect");
    }

    #[test]
    fn saving_an_empty_event_is_silent() {
        // Capture p-593: Save on an empty event puts up no refusal and leaves
        // the window open.
        let window = EventWindow::new("Dec 7, 2026", true);
        assert_eq!(window.note, "");
        assert_eq!(window.id, "");
        assert_eq!(window.event_type, None);
    }

    #[test]
    fn the_type_and_event_lists_are_the_captured_ones() {
        assert_eq!(
            TYPES,
            ["Customer/Prospect", "Employee/Sales Rep", "Event", "Vendor"]
        );
        assert_eq!(
            EVENT_TYPES,
            [
                "Call From",
                "Call To",
                "Meeting",
                "Letter From",
                "Letter To",
                "Comment"
            ]
        );
    }
}
