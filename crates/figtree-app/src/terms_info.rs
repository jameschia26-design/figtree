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
                let row = |ui: &mut egui::Ui, label: &str, field: &mut String, width: f32| {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(egui::TextEdit::singleline(field).desired_width(width));
                            ui.label(label);
                        });
                    });
                };
                row(ui, "Date Due", &mut self.date_due, 140.0);
                row(ui, "Discount Amount", &mut self.discount_amount, 60.0);
                row(ui, "Discount Date", &mut self.discount_date, 140.0);
                row(ui, "Displayed Terms", &mut self.displayed_terms, 140.0);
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
