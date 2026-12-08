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

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                self.ok_requested = true;
            }
            if ui.button("Cancel").clicked() {
                self.close_requested = true;
            }
        });
        ui.separator();
        egui::Grid::new("terms-information")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label("Date Due");
                ui.text_edit_singleline(&mut self.date_due);
                ui.end_row();
                ui.label("Discount Amount");
                ui.add(egui::TextEdit::singleline(&mut self.discount_amount).desired_width(90.0));
                ui.end_row();
                ui.label("Discount Date");
                ui.text_edit_singleline(&mut self.discount_date);
                ui.end_row();
                ui.label("Displayed Terms");
                ui.text_edit_singleline(&mut self.displayed_terms);
                ui.end_row();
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
