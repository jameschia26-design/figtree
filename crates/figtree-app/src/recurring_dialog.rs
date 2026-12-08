//! Create Recurring Payments, the window a transaction window's Recur button
//! opens (capture p-583).

pub const TITLE: &str = "Create Recurring Payments";
/// A purchase window's Recur carries its own title (capture p-601).
pub const PURCHASE_TITLE: &str = "Create Recurring Purchases";
pub const QUESTION: &str = "How often do you want to recur this transaction?";
/// The frequency list in the order the reference opens it (capture p-602).
pub const FREQUENCIES: [&str; 7] = [
    "Monthly",
    "Every four weeks",
    "Biweekly",
    "Per period",
    "Quarterly",
    "Twice a year",
    "Yearly",
];

/// How the transaction ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ending {
    #[default]
    OnDate,
    AfterCount,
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
    /// Opened from a purchase window, which adds the Reference Numbers group
    /// (capture p-601); a check's window has none (capture p-583).
    pub vendor: bool,
    pub assign_numbers: bool,
    pub begin_number: String,
    pub close_requested: bool,
    pub ok_requested: bool,
}

impl RecurringDialog {
    pub fn new(first_date: &str) -> Self {
        Self::new_for(first_date, false)
    }

    pub fn new_for(first_date: &str, vendor: bool) -> Self {
        Self {
            frequency: "Monthly".to_string(),
            first_date: first_date.to_string(),
            end_date: first_date.to_string(),
            occurrences: "1".to_string(),
            ending: Some(Ending::OnDate),
            vendor,
            close_requested: false,
            ok_requested: false,
            ..Self::default()
        }
    }

    /// The window's title, which names payments or purchases.
    pub fn title(&self) -> &'static str {
        if self.vendor {
            PURCHASE_TITLE
        } else {
            TITLE
        }
    }

    /// The date the window was given, read either as M/D/YYYY or as the
    /// reference's own "Dec 7, 2026".
    fn date(&self) -> Option<figtree_core::arap::Date> {
        if let Ok(date) = figtree_core::arap::Date::parse(&self.first_date) {
            return Some(date);
        }
        let (month, rest) = self.first_date.split_once(' ')?;
        let day = rest.split(',').next()?.trim();
        let year = rest.split(',').nth(1)?.trim();
        if year.len() != 4 {
            return None;
        }
        let month = match month {
            "Jan" => 1,
            "Feb" => 2,
            "Mar" => 3,
            "Apr" => 4,
            "May" => 5,
            "Jun" => 6,
            "Jul" => 7,
            "Aug" => 8,
            "Sep" => 9,
            "Oct" => 10,
            "Nov" => 11,
            "Dec" => 12,
            _ => return None,
        };
        figtree_core::arap::Date::parse(&format!("{month}/{day}/{year}")).ok()
    }

    /// The day of the month the first transaction falls on, read from M/D/YYYY.
    fn day_of_month(&self) -> String {
        let day = match self.date() {
            Some(date) => date.day.to_string(),
            None => "1".to_string(),
        };
        let suffix = match day.as_str() {
            "1" | "21" | "31" => "st",
            "2" | "22" => "nd",
            "3" | "23" => "rd",
            _ => "th",
        };
        format!("{day}{suffix}")
    }

    /// The weekday the first transaction falls on, as the two weekly choices
    /// name it ("Monday(s)", capture p-604).
    fn weekday(&self) -> String {
        const NAMES: [&str; 7] = [
            "Sunday(s)",
            "Monday(s)",
            "Tuesday(s)",
            "Wednesday(s)",
            "Thursday(s)",
            "Friday(s)",
            "Saturday(s)",
        ];
        match self.date() {
            Some(date) => NAMES[(date.weekday_sun0() % 7) as usize].to_string(),
            None => "Monday(s)".to_string(),
        }
    }

    /// "This transaction will recur on the 7th every month." The two weekly
    /// choices name the weekday instead of the day (capture p-604), and the
    /// longer gaps are counted in months (captures p-603 and p-605 to p-608).
    pub fn sentence(&self) -> String {
        let on = match self.frequency.as_str() {
            "Every four weeks" => format!("{} every four weeks", self.weekday()),
            "Biweekly" => format!("{} every two weeks", self.weekday()),
            "Per period" => format!("the {} every period", self.day_of_month()),
            "Quarterly" => format!("the {} every three months", self.day_of_month()),
            "Twice a year" => format!("the {} every six months", self.day_of_month()),
            "Yearly" => format!("the {} every twelve months", self.day_of_month()),
            _ => format!("the {} every month", self.day_of_month()),
        };
        format!("This transaction will recur on {on}.")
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
            let _ = ui.button("\u{1F4C5}");
        });
        let mut ending = self.ending;
        ui.radio_value(&mut ending, Some(Ending::OnDate), "End on:");
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.text_edit_singleline(&mut self.end_date);
            let _ = ui.button("\u{1F4C5}");
        });
        ui.radio_value(&mut ending, Some(Ending::AfterCount), "End after:");
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.text_edit_singleline(&mut self.occurrences);
            ui.label("occurrence(s)");
        });
        ui.radio_value(&mut ending, Some(Ending::Never), "No end date");
        self.ending = ending;
        if self.vendor {
            ui.separator();
            ui.label("Reference Numbers");
            // The tick is set and greyed while the number box stays editable
            // (capture p-601).
            self.assign_numbers = true;
            let _ = ui.add_enabled(
                false,
                egui::Checkbox::new(&mut self.assign_numbers, "Assign invoice numbers"),
            );
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.label("Begin with number:");
                ui.add(egui::TextEdit::singleline(&mut self.begin_number).desired_width(120.0));
            });
        }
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
        daily.frequency = "Biweekly".to_string();
        assert_eq!(
            daily.sentence(),
            "This transaction will recur on Tuesday(s) every two weeks."
        );
        let mut yearly = RecurringDialog::new("12/23/26");
        yearly.frequency = "Yearly".to_string();
        assert_eq!(
            yearly.sentence(),
            "This transaction will recur on the 23rd every twelve months."
        );
        let mut twice = RecurringDialog::new_for("Dec 7, 2026", true);
        twice.frequency = "Twice a year".to_string();
        assert_eq!(
            twice.sentence(),
            "This transaction will recur on the 7th every six months."
        );
        let mut quarterly = RecurringDialog::new("12/7/2026");
        quarterly.frequency = "Quarterly".to_string();
        assert_eq!(
            quarterly.sentence(),
            "This transaction will recur on the 7th every three months."
        );
        let mut per_period = RecurringDialog::new("12/7/2026");
        per_period.frequency = "Per period".to_string();
        assert_eq!(
            per_period.sentence(),
            "This transaction will recur on the 7th every period."
        );
    }

    #[test]
    fn the_window_starts_on_the_captured_choices() {
        let dialog = RecurringDialog::new("12/7/2026");
        assert_eq!(dialog.frequency, "Monthly");
        assert_eq!(dialog.end_date, "12/7/2026");
        assert_eq!(dialog.occurrences, "1");
        assert_eq!(dialog.ending, Some(Ending::OnDate));
        assert!(!dialog.vendor);
        assert_eq!(dialog.title(), "Create Recurring Payments");
    }

    #[test]
    fn a_purchase_window_adds_the_reference_numbers_group() {
        let dialog = RecurringDialog::new_for("12/7/2026", true);
        assert_eq!(dialog.title(), "Create Recurring Purchases");
        assert_eq!(dialog.begin_number, "");
        assert!(!dialog.assign_numbers);
    }

    #[test]
    fn the_frequency_list_is_the_captured_one() {
        assert_eq!(
            FREQUENCIES,
            [
                "Monthly",
                "Every four weeks",
                "Biweekly",
                "Per period",
                "Quarterly",
                "Twice a year",
                "Yearly"
            ]
        );
    }
}
