//! Modify Report - Aged Receivables and Aged Payables (capture p-218).
//!
//! The aged reports open their own options window instead of the common one:
//! a date choice and an as-of date, a sort column with a summarise tick, the
//! column and font links, and the filter list with the filters already on the
//! report.

use serde::{Deserialize, Serialize};

pub const DATE_LABEL: &str = "Date:";
pub const DATE_CHOICES: [&str; 4] = ["This Period", "Period to Date", "This Year", "Year to Date"];
pub const AS_OF: &str = "As of:";
pub const SORT_LABEL: &str = "Sort by:";
pub const SUMMARISE: &str = "Summarize report";
pub const OTHER_OPTIONS: &str = "Other Options";
pub const COLUMNS: &str = "Columns";
pub const FONTS: &str = "Fonts";
pub const FILTERS: &str = "Filters";
pub const SELECT_FILTER: &str = "Select a filter:";
pub const SELECT_OPTION: &str = "Select an option:";
pub const FILTERS_ON: &str = "Filters on report:";
pub const FILTER_COLUMNS: [&str; 2] = ["Filter", "Set To"];
pub const CLEAR_ALL: &str = "Clear All Filters";
pub const BUTTONS: [&str; 3] = ["OK", "Cancel", "Help"];

/// Which aged report the window belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Receivable,
    Payable,
}

impl Side {
    pub fn title(self) -> &'static str {
        match self {
            Self::Receivable => "Modify Report - Aged Receivables",
            Self::Payable => "Modify Report - Aged Payables",
        }
    }

    pub fn sort_choices(self) -> [&'static str; 4] {
        match self {
            Self::Receivable => ["Customer ID", "Customer Name", "Customer Type", "Job ID"],
            Self::Payable => ["Vendor ID", "Vendor Name", "Vendor Type", "Job ID"],
        }
    }

    pub fn filter_names(self) -> [&'static str; 8] {
        match self {
            Self::Receivable => [
                "AR Account ID",
                "Customer ID",
                "Customer Name",
                "Customer Type",
                "Credit Memos",
                "Job ID",
                "Aging Category",
                "Include Drop Shipments",
            ],
            Self::Payable => [
                "AP Account ID",
                "Vendor ID",
                "Vendor Name",
                "Vendor Type",
                "Credit Memos",
                "Job ID",
                "Aging Category",
                "Include Drop Shipments",
            ],
        }
    }

    /// The filters the reference has already put on the report.
    pub fn starting_filters(self) -> [(&'static str, &'static str); 2] {
        [("Credit Memos", "Yes"), ("Include Drop Shipments", "Yes")]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgedOptions {
    pub side: Side,
    pub date_choice: usize,
    pub as_of: String,
    pub sort: usize,
    pub summarise: bool,
    pub chosen_filter: usize,
    pub filters: Vec<(String, String)>,
    #[serde(skip)]
    pub ok_requested: bool,
}

impl AgedOptions {
    pub fn new(side: Side, as_of: &str) -> Self {
        Self {
            side,
            date_choice: 0,
            as_of: as_of.to_string(),
            sort: 0,
            summarise: false,
            chosen_filter: 0,
            filters: side
                .starting_filters()
                .iter()
                .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
                .collect(),
            ok_requested: false,
        }
    }

    pub fn clear_filters(&mut self) {
        self.filters.clear();
    }
}

pub fn draw_aged_options(ui: &mut egui::Ui, window: &mut AgedOptions) {
    ui.heading(window.side.title());
    ui.group(|ui| {
        ui.label("Dates");
        ui.horizontal(|ui| {
            ui.label(DATE_LABEL);
            egui::ComboBox::from_id_salt("aged-date")
                .selected_text(DATE_CHOICES[window.date_choice.min(DATE_CHOICES.len() - 1)])
                .show_ui(ui, |ui| {
                    for (index, choice) in DATE_CHOICES.iter().enumerate() {
                        ui.selectable_value(&mut window.date_choice, index, *choice);
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(AS_OF);
            ui.text_edit_singleline(&mut window.as_of);
        });
    });
    ui.group(|ui| {
        ui.label("Sorting and Summary");
        ui.horizontal(|ui| {
            ui.label(SORT_LABEL);
            let choices = window.side.sort_choices();
            egui::ComboBox::from_id_salt("aged-sort")
                .selected_text(choices[window.sort.min(choices.len() - 1)])
                .show_ui(ui, |ui| {
                    for (index, choice) in choices.iter().enumerate() {
                        ui.selectable_value(&mut window.sort, index, *choice);
                    }
                });
        });
        ui.checkbox(&mut window.summarise, SUMMARISE);
    });
    ui.group(|ui| {
        ui.label(OTHER_OPTIONS);
        ui.label(COLUMNS);
        ui.label(FONTS);
    });
    ui.group(|ui| {
        ui.label(FILTERS);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label(SELECT_FILTER);
                for (index, name) in window.side.filter_names().iter().enumerate() {
                    if ui
                        .selectable_label(window.chosen_filter == index, *name)
                        .clicked()
                    {
                        window.chosen_filter = index;
                    }
                }
            });
            ui.vertical(|ui| {
                ui.label(SELECT_OPTION);
            });
        });
        ui.horizontal(|ui| {
            ui.label(FILTERS_ON);
            egui::Grid::new("aged-filters").show(ui, |ui| {
                for heading in FILTER_COLUMNS {
                    ui.strong(heading);
                }
                ui.end_row();
                for (name, value) in &window.filters {
                    ui.label(name.clone());
                    ui.label(value.clone());
                    ui.end_row();
                }
            });
            if ui.button(CLEAR_ALL).clicked() {
                window.clear_filters();
            }
        });
    });
    ui.horizontal(|ui| {
        if ui.button(BUTTONS[0]).clicked() {
            window.ok_requested = true;
        }
        let _ = ui.button(BUTTONS[1]);
        let _ = ui.button(BUTTONS[2]);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_on_this_period_with_the_reference_filters() {
        let window = AgedOptions::new(Side::Receivable, "Dec 31, 2026");
        assert_eq!(window.side.title(), "Modify Report - Aged Receivables");
        assert_eq!(DATE_CHOICES[window.date_choice], "This Period");
        assert_eq!(window.as_of, "Dec 31, 2026");
        assert_eq!(window.side.sort_choices()[0], "Customer ID");
        assert!(!window.summarise);
        assert_eq!(
            window.filters,
            vec![
                ("Credit Memos".to_string(), "Yes".to_string()),
                ("Include Drop Shipments".to_string(), "Yes".to_string())
            ]
        );
        assert_eq!(window.side.filter_names()[0], "AR Account ID");
    }

    #[test]
    fn the_payables_window_sorts_by_vendor_and_can_clear_its_filters() {
        let mut window = AgedOptions::new(Side::Payable, "Dec 31, 2026");
        assert_eq!(window.side.title(), "Modify Report - Aged Payables");
        assert_eq!(window.side.sort_choices()[0], "Vendor ID");
        assert_eq!(window.side.filter_names()[0], "AP Account ID");
        window.clear_filters();
        assert!(window.filters.is_empty());
    }
}
