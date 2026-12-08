//! The Note window a transaction window's Note button opens (capture p-588):
//! three note tabs, the hint line, the note box and the Print placement.

pub const TITLE: &str = "Note";
pub const HINT: &str = "Use Ctrl+Enter to move to the next line of the note.";
pub const TABS: [&str; 3] = ["Customer Note", "Statement Note", "Internal Note"];
/// A purchase window's note carries two tabs and no statement note
/// (capture p-599).
pub const PURCHASE_TABS: [&str; 2] = ["Vendor Note", "Internal Note"];
pub const PLACEMENTS: [&str; 2] = ["Before Line Items", "After Line Items"];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NoteWindow {
    pub customer: String,
    pub statement: String,
    pub internal: String,
    pub active_tab: usize,
    /// Opened from a purchase window rather than a sales one.
    pub vendor: bool,
    /// 0 = before the lines, 1 = after them.
    pub placement: usize,
    pub close_requested: bool,
    pub ok_requested: bool,
}

impl NoteWindow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_for(vendor: bool) -> Self {
        Self {
            vendor,
            ..Self::default()
        }
    }

    /// The tabs this window shows: a purchase carries the vendor and internal
    /// note only (capture p-599).
    pub fn tabs(&self) -> &'static [&'static str] {
        if self.vendor {
            &PURCHASE_TABS
        } else {
            &TABS
        }
    }

    /// The text the given tab edits.
    pub fn text_mut(&mut self, tab: usize) -> &mut String {
        match (tab, self.vendor) {
            (0, _) => &mut self.customer,
            (1, true) => &mut self.internal,
            (1, false) => &mut self.statement,
            _ => &mut self.internal,
        }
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
            for (index, tab) in self.tabs().iter().enumerate() {
                if ui
                    .selectable_label(self.active_tab == index, *tab)
                    .clicked()
                {
                    self.active_tab = index;
                }
            }
        });
        ui.label("Note:");
        let active = self.active_tab;
        let text = self.text_mut(active);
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
    fn a_purchase_note_has_two_tabs_and_no_statement_note() {
        let window = NoteWindow::new_for(true);
        assert_eq!(window.tabs(), ["Vendor Note", "Internal Note"]);
        let mut window = window;
        window.text_mut(1).push_str("chase delivery");
        assert_eq!(window.internal, "chase delivery");
        assert_eq!(window.statement, "");
    }

    #[test]
    fn a_sales_note_keeps_its_three_tabs() {
        let window = NoteWindow::new_for(false);
        assert_eq!(
            window.tabs(),
            ["Customer Note", "Statement Note", "Internal Note"]
        );
    }

    #[test]
    fn the_window_starts_on_the_customer_note_before_the_lines() {
        let window = NoteWindow::new();
        assert_eq!(window.active_tab, 0);
        assert_eq!(window.placement, 0);
        assert_eq!(TABS[window.active_tab], "Customer Note");
        assert_eq!(PLACEMENTS[window.placement], "Before Line Items");
    }
}
