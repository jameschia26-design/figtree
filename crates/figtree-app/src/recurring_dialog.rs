//! Create Recurring Payments, the window a transaction window's Recur button
//! opens (capture p-583).

pub const TITLE: &str = "Create Recurring Payments";
pub const QUESTION: &str = "How often do you want to recur this transaction?";
pub const FREQUENCIES: [&str; 5] = ["Weekly", "Biweekly", "Monthly", "Quarterly", "Annually"];

/// How the transaction ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ending {
    OnDate,
    AfterCount,
    #[default]
    Never,
}

/// The sentence the window prints under the date range.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecurringDialog {
    pub frequency: String,
    pub first_date: String,
    pub end_date: String,
    pub occurrences: String,
    pub ending: Option<Ending>,
    pub close_requested: bool,
    pub ok_requested: bool,
}

impl RecurringDialog {
    pub fn new(first_date: &str) -> Self {
        Self {
            frequency: "Monthly".to_string(),
            first_date: first_date.to_string(),
            end_date: first_date.to_string(),
            occurrences: "1".to_string(),
            ending: Some(Ending::Never),
            close_requested: false,
            ok_requested: false,
        }
    }

    /// The day of the month the first transaction falls on, read from M/D/YYYY.
    fn day_of_month(&self) -> String {
        let day = self
            .first_date
            .split('/')
            .nth(1)
            .unwrap_or("1")
            .trim_start_matches('0')
            .to_string();
        let suffix = match day.as_str() {
            "1" | "21" | "31" => "st",
            "2" | "22" => "nd",
            "3" | "23" => "rd",
            _ => "th",
        };
        format!("{day}{suffix}")
    }

    /// "This transaction will recur on the 7th every month."
    pub fn sentence(&self) -> String {
        let every = match self.frequency.as_str() {
            "Weekly" => "week",
            "Biweekly" => "two weeks",
            "Quarterly" => "quarter",
            "Annually" => "year",
            _ => "month",
        };
        format!(
            "This transaction will recur on the {} every {every}.",
            self.day_of_month()
        )
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.label(QUESTION);
        egui::ComboBox::from_id_salt("recurring-frequency")
            .selected_text(self.frequency.clone())
            .show_ui(ui, |ui| {
                for frequency in FREQUENCIES {
                    ui.selectable_value(&mut self.frequency, frequency.to_string(), frequency);
                }
            });
        ui.separator();
        ui.label("Date Range");
        ui.horizontal(|ui| {
            ui.label("First transaction date:");
            ui.text_edit_singleline(&mut self.first_date);
        });
        let mut ending = self.ending;
        ui.radio_value(&mut ending, Some(Ending::OnDate), "End on:");
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.text_edit_singleline(&mut self.end_date);
        });
        ui.radio_value(&mut ending, Some(Ending::AfterCount), "End after:");
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.text_edit_singleline(&mut self.occurrences);
            ui.label("occurrence(s)");
        });
        ui.radio_value(&mut ending, Some(Ending::Never), "No end date");
        self.ending = ending;
        ui.separator();
        ui.label(self.sentence());
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                self.ok_requested = true;
            }
            if ui.button("Cancel").clicked() {
                self.close_requested = true;
            }
            let _ = ui.button("Help");
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sentence_names_the_day_and_the_month() {
        let dialog = RecurringDialog::new("12/7/2026");
        assert_eq!(
            dialog.sentence(),
            "This transaction will recur on the 7th every month."
        );
        let mut daily = RecurringDialog::new("12/1/2026");
        daily.frequency = "Weekly".to_string();
        assert_eq!(
            daily.sentence(),
            "This transaction will recur on the 1st every week."
        );
        let mut yearly = RecurringDialog::new("12/23/2026");
        yearly.frequency = "Annually".to_string();
        assert_eq!(
            yearly.sentence(),
            "This transaction will recur on the 23rd every year."
        );
    }

    #[test]
    fn the_window_starts_on_the_captured_choices() {
        let dialog = RecurringDialog::new("12/7/2026");
        assert_eq!(dialog.frequency, "Monthly");
        assert_eq!(dialog.end_date, "12/7/2026");
        assert_eq!(dialog.occurrences, "1");
        assert_eq!(dialog.ending, Some(Ending::Never));
    }
}
