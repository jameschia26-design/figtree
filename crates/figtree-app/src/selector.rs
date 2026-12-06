//! Reports & Forms: the Select a Report or Form window.
//!
//! The category list and every report name under it come from
//! `spec/reports.json`, which was read off the reference's own window
//! (captures p-175..p-186). A report whose builder exists opens; the rest say so
//! plainly rather than pretending to print.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ReportCatalogue {
    pub categories: std::collections::BTreeMap<String, Vec<String>>,
    pub category_order: Vec<String>,
}

impl ReportCatalogue {
    /// Reads the captured catalogue; anything unreadable leaves an empty list,
    /// never an invented report.
    pub fn from_json(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }

    pub fn categories(&self) -> Vec<&String> {
        if self.category_order.is_empty() {
            self.categories.keys().collect()
        } else {
            self.category_order
                .iter()
                .filter(|name| self.categories.contains_key(*name))
                .collect()
        }
    }

    pub fn reports(&self, category: &str) -> Vec<String> {
        self.categories.get(category).cloned().unwrap_or_default()
    }
}

/// The window's own state: which category and which report are chosen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectorState {
    pub category: usize,
    pub report: usize,
    pub message: Option<String>,
    pub display_requested: bool,
    pub forms_tab: bool,
}

impl SelectorState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the chosen report within the current category.
    pub fn step(&mut self, forward: bool, count: usize) {
        if count == 0 {
            self.report = 0;
            return;
        }
        self.report = if forward {
            (self.report + 1) % count
        } else {
            (self.report + count - 1) % count
        };
    }
}

/// Draws the window: tabs, the category list down the left and the reports with
/// their one-line descriptions down the right.
pub fn draw(ui: &mut egui::Ui, catalogue: &ReportCatalogue, state: &mut SelectorState) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut state.forms_tab, false, "Reports");
        ui.selectable_value(&mut state.forms_tab, true, "Forms");
    });
    ui.separator();
    let categories = catalogue.categories();
    if categories.is_empty() {
        ui.label("The report list is not available.");
        return;
    }
    let category = categories[state.category.min(categories.len() - 1)].clone();
    egui::SidePanel::left("report-categories")
        .resizable(false)
        .default_width(180.0)
        .show_inside(ui, |ui| {
            for (index, name) in categories.iter().enumerate() {
                if ui
                    .selectable_label(state.category == index, name.as_str())
                    .clicked()
                {
                    state.category = index;
                    state.report = 0;
                }
            }
        });
    let reports = catalogue.reports(&category);
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (index, name) in reports.iter().enumerate() {
            if ui
                .selectable_label(state.report == index, name.as_str())
                .clicked()
            {
                state.report = index;
            }
        }
    });
    if let Some(message) = &state.message {
        ui.separator();
        ui.label(message.as_str());
    }
    ui.horizontal(|ui| {
        if ui.button("Display").clicked() {
            state.display_requested = true;
        }
        if ui.button("Close").clicked() {
            state.message = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = r#"{
      "categories": {
        "Accounts Payable": ["Aged Payables", "Purchase Journal"],
        "General Ledger": ["General Ledger Trial Balance"]
      },
      "category_order": ["General Ledger", "Accounts Payable"]
    }"#;

    #[test]
    fn the_catalogue_keeps_the_captured_order() {
        let catalogue = ReportCatalogue::from_json(SPEC);
        assert_eq!(
            catalogue.categories(),
            vec!["General Ledger", "Accounts Payable"]
        );
        assert_eq!(
            catalogue.reports("Accounts Payable"),
            vec!["Aged Payables".to_string(), "Purchase Journal".to_string()]
        );
    }

    #[test]
    fn an_unreadable_catalogue_yields_no_reports() {
        let catalogue = ReportCatalogue::from_json("not json");
        assert!(catalogue.categories().is_empty());
        assert!(catalogue.reports("Accounts Payable").is_empty());
    }

    #[test]
    fn stepping_wraps_at_both_ends() {
        let mut state = SelectorState::new();
        state.step(true, 3);
        assert_eq!(state.report, 1);
        state.step(false, 3);
        state.step(false, 3);
        assert_eq!(state.report, 2);
        state.step(false, 0);
        assert_eq!(state.report, 0);
    }
}
