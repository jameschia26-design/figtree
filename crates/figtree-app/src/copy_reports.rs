//! Copy Reports, Financial Statements & Letter Templates.
//!
//! Layout from the dialog template (`pawlegacy.dll:433`, 331 x 226) and capture
//! p-654, which is the window as the Copy button on Select a Report opens it. The
//! capture supplies the footer line and shows the Copy button greyed with an empty
//! New Name, which is the rule built here.

pub const TITLE: &str = "Copy Reports, Financial Statements & Letter Templates";
pub const COMPANY_LABEL: &str = "S&elect a Company to Copy from:";
pub const BROWSE: &str = "&Browse...";
pub const REPORT_LABEL: &str = "&Report or Financial Statement to Copy:";
pub const NEW_NAME: &str = "New &Name:";
pub const NEW_DESCRIPTION: &str = "New &Description:";
pub const INCLUDE_STANDARD: &str = "&Include Standard Financial Statements";
pub const BUTTONS: [&str; 3] = ["Close", "Copy2&C", "Help"];
/// The line under the buttons, as capture p-654 prints it.
pub const FOOTER: &str = "Select a report to copy to the current open company.";
/// What the report box offers before a company is chosen.
pub const ALL_REPORTS: &str = "All Reports, Statements and Templates";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyReports {
    /// The company copied from; empty until one is chosen.
    pub company: String,
    /// The report box's current choice.
    pub choice: String,
    /// The company's reports, listed under the box.
    pub reports: Vec<String>,
    pub chosen_report: usize,
    pub new_name: String,
    pub new_description: String,
    pub include_standard: bool,
    pub copy_requested: bool,
}

impl Default for CopyReports {
    fn default() -> Self {
        Self::new()
    }
}

impl CopyReports {
    pub fn new() -> Self {
        Self {
            company: String::new(),
            choice: ALL_REPORTS.to_string(),
            reports: Vec::new(),
            chosen_report: 0,
            new_name: String::new(),
            new_description: String::new(),
            include_standard: false,
            copy_requested: false,
        }
    }

    /// The Copy button answers only once there is a name to copy it under, which
    /// is how p-654 opens: greyed, with the name box empty.
    pub fn copy_enabled(&self) -> bool {
        !self.new_name.trim().is_empty()
    }

    /// Press Copy. Refuses without a name or without a company to copy from.
    pub fn press_copy(&mut self) -> bool {
        if !self.copy_enabled() || self.company.trim().is_empty() {
            return false;
        }
        self.copy_requested = true;
        true
    }

    /// The report the copy is about: the chosen one, or every report when the box
    /// still says all of them.
    pub fn selected(&self) -> Option<&str> {
        if self.choice == ALL_REPORTS {
            return None;
        }
        self.reports.get(self.chosen_report).map(String::as_str)
    }
}

/// Draw the window. Copy stays greyed until a name is typed, as p-654 shows.
pub fn draw_copy_reports(ui: &mut egui::Ui, form: &mut CopyReports) {
    ui.horizontal(|ui| {
        ui.label(COMPANY_LABEL);
        ui.text_edit_singleline(&mut form.company);
        let _ = ui.button(BROWSE);
    });
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label(REPORT_LABEL);
            egui::ComboBox::from_id_salt("copy-report")
                .selected_text(form.choice.clone())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut form.choice, ALL_REPORTS.to_string(), ALL_REPORTS);
                    let reports = form.reports.clone();
                    for name in reports {
                        ui.selectable_value(&mut form.choice, name.clone(), name.as_str());
                    }
                });
            egui::ScrollArea::vertical()
                .max_height(120.0)
                .show(ui, |ui| {
                    let mut chosen = form.chosen_report;
                    for (index, name) in form.reports.iter().enumerate() {
                        if ui
                            .selectable_label(chosen == index, name.as_str())
                            .clicked()
                        {
                            chosen = index;
                        }
                    }
                    form.chosen_report = chosen;
                });
        });
        ui.vertical(|ui| {
            ui.label(NEW_NAME);
            ui.text_edit_singleline(&mut form.new_name);
            ui.label(NEW_DESCRIPTION);
            ui.text_edit_multiline(&mut form.new_description);
        });
    });
    ui.checkbox(&mut form.include_standard, INCLUDE_STANDARD);
    ui.horizontal(|ui| {
        let _ = ui.button(BUTTONS[0]);
        if ui
            .add_enabled(form.copy_enabled(), egui::Button::new(BUTTONS[1]))
            .clicked()
        {
            form.press_copy();
        }
        let _ = ui.button(BUTTONS[2]);
    });
    ui.separator();
    ui.label(FOOTER);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_waits_for_a_name_and_a_company() {
        let mut window = CopyReports::new();
        assert!(!window.copy_enabled(), "p-654 opens with Copy greyed");
        assert!(!window.press_copy());
        window.new_name = "Our Ledger".into();
        assert!(window.copy_enabled());
        assert!(!window.press_copy(), "no company to copy from yet");
        window.company = "Sample Company".into();
        assert!(window.press_copy());
        assert!(window.copy_requested);
    }

    #[test]
    fn the_all_choice_copies_every_report() {
        let mut window = CopyReports::new();
        window.reports = vec!["General Ledger".into(), "Trial Balance".into()];
        assert_eq!(window.choice, ALL_REPORTS);
        assert_eq!(window.selected(), None);
        window.choice = "General Ledger".into();
        assert_eq!(window.selected(), Some("General Ledger"));
    }
}
