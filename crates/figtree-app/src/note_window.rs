//! The Note window a transaction window's Note button opens (capture p-588):
//! three note tabs, the hint line, the note box and the Print placement.

pub const TITLE: &str = "Note";
pub const HINT: &str = "Use Ctrl+Enter to move to the next line of the note.";
pub const TABS: [&str; 3] = ["Customer Note", "Statement Note", "Internal Note"];
pub const PLACEMENTS: [&str; 2] = ["Before Line Items", "After Line Items"];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NoteWindow {
    pub customer: String,
    pub statement: String,
    pub internal: String,
    pub active_tab: usize,
    /// 0 = before the lines, 1 = after them.
    pub placement: usize,
    pub close_requested: bool,
    pub ok_requested: bool,
}

impl NoteWindow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                self.close_requested = true;
            }
            if ui.button("OK").clicked() {
                self.ok_requested = true;
            }
            let _ = ui.button("Help");
        });
        ui.label(HINT);
        ui.horizontal(|ui| {
            for (index, tab) in TABS.iter().enumerate() {
                if ui
                    .selectable_label(self.active_tab == index, *tab)
                    .clicked()
                {
                    self.active_tab = index;
                }
            }
        });
        ui.label("Note:");
        let text = match self.active_tab {
            1 => &mut self.statement,
            2 => &mut self.internal,
            _ => &mut self.customer,
        };
        ui.add(
            egui::TextEdit::multiline(text)
                .desired_rows(8)
                .desired_width(f32::INFINITY),
        );
        ui.horizontal(|ui| {
            ui.label("Print:");
            for (index, placement) in PLACEMENTS.iter().enumerate() {
                ui.radio_value(&mut self.placement, index, *placement);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_starts_on_the_customer_note_before_the_lines() {
        let window = NoteWindow::new();
        assert_eq!(window.active_tab, 0);
        assert_eq!(window.placement, 0);
        assert_eq!(TABS[window.active_tab], "Customer Note");
        assert_eq!(PLACEMENTS[window.placement], "Before Line Items");
    }
}
