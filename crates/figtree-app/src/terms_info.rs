//! Terms Information, the small window a transaction window's Terms lookup opens
//! (capture p-636): the date due, the discount amount and date, and the terms as
//! they will read on the form.

pub const TITLE: &str = "Terms Information";
pub const ROWS: [&str; 4] = [
    "Date Due",
    "Discount Amount",
    "Discount Date",
    "Displayed Terms",
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TermsInfo {
    pub date_due: String,
    pub discount_amount: String,
    pub discount_date: String,
    pub displayed_terms: String,
    pub ok_requested: bool,
    pub close_requested: bool,
}

impl TermsInfo {
    /// The window opens with the amount at zero and the rest waiting for the
    /// terms to be chosen (capture p-636).
    pub fn new() -> Self {
        Self {
            discount_amount: "0.00".to_string(),
            ..Self::default()
        }
    }

    /// OK and Cancel run down the left of the four rows (capture p-636).
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                if ui
                    .add_sized(egui::vec2(66.0, 22.0), egui::Button::new("OK"))
                    .clicked()
                {
                    self.ok_requested = true;
                }
                if ui
                    .add_sized(egui::vec2(66.0, 22.0), egui::Button::new("Cancel"))
                    .clicked()
                {
                    self.close_requested = true;
                }
            });
            ui.vertical(|ui| {
                // A right-to-left row fills whatever width it is given, which
                // lets the window size itself instead of the fields. The
                // capture's labels start at the left and are the same width
                // apart, so the row flows left to right.
                let row = |ui: &mut egui::Ui, label: &str, field: &mut String, width: f32| {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        ui.add(egui::TextEdit::singleline(field).desired_width(width));
                    });
                };
                // Every box is the same narrow width in the capture: the widest
                // label sets the row, not the field (p-636, 265 px wide).
                row(ui, "Date Due", &mut self.date_due, 90.0);
                row(ui, "Discount Amount", &mut self.discount_amount, 90.0);
                row(ui, "Discount Date", &mut self.discount_date, 90.0);
                row(ui, "Displayed Terms", &mut self.displayed_terms, 90.0);
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_on_the_captured_rows() {
        let window = TermsInfo::new();
        assert_eq!(ROWS.len(), 4);
        assert_eq!(window.discount_amount, "0.00");
        assert_eq!(window.date_due, "");
        assert_eq!(window.displayed_terms, "");
    }
}
