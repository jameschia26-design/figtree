//! Purge Wizard.
//!
//! Pages captured: Welcome (p-303) and Back Up (p-304). The reference refuses to
//! move on until a backup has been made, which is the one hard rule here; the
//! purge itself removes journals older than the oldest open year.

use figtree_core::period::FiscalYear;

pub const WELCOME_TITLE: &str = "Welcome to the Figtree Purge Wizard";
pub const WELCOME: &str = "Purging data is a process in which Figtree goes through your company data and removes old transactions and deletes inactive customers, vendors, employees, etc.";
pub const BACKUP_TITLE: &str = "Back Up Company Data";
pub const BACKUP: &str = "Before Figtree purges your data, you must create at least one backup file of your company's information. When the backup process is complete, click Next to continue.";
pub const BACKUP_NOTE: &str = "NOTE: It is highly recommended that you make at least two backup files before purging. Keep one backup file for reference in case you have to retrieve old data or repeat the purge process. Store a second backup file in a secure, offsite location for audit trail purposes.";
pub const PURGE_TITLE: &str = "Purge Company Data";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeWizard {
    pub page: usize,
    pub last_closed: FiscalYear,
    pub company_in_backup_name: bool,
    pub backup_made: bool,
    pub backup_requested: bool,
    pub purge_requested: bool,
    pub message: Option<String>,
}

impl PurgeWizard {
    pub fn new(last_closed: FiscalYear) -> Self {
        Self {
            page: 0,
            last_closed,
            company_in_backup_name: true,
            backup_made: false,
            backup_requested: false,
            purge_requested: false,
            message: None,
        }
    }

    /// "For this company, the most recently closed fiscal year ends on ...".
    pub fn closed_year_line(&self) -> String {
        format!(
            "You can purge old transactions only in years that have been closed. For this company, the most recently closed fiscal year ends on December 31, {}.",
            self.last_closed.0
        )
    }

    pub fn payroll_line(&self) -> String {
        format!(
            "You can purge payroll and 1099 transactions only when both the fiscal and payroll tax years are closed. For this company, the last closed payroll tax year ends on December 31, {}.",
            self.last_closed.0
        )
    }

    /// Next is greyed until a backup exists, as the capture shows.
    pub fn can_continue(&self) -> bool {
        self.page != 1 || self.backup_made
    }
}

pub fn draw_purge_wizard(ui: &mut egui::Ui, wizard: &mut PurgeWizard) {
    match wizard.page {
        0 => {
            ui.heading(WELCOME_TITLE);
            ui.label(WELCOME);
            ui.label("Closed Years");
            ui.label(wizard.closed_year_line());
            ui.label(wizard.payroll_line());
        }
        1 => {
            ui.heading(BACKUP_TITLE);
            ui.label(BACKUP);
            ui.checkbox(
                &mut wizard.company_in_backup_name,
                "Include company name in the backup file name",
            );
            if ui.button("Back Up").clicked() {
                wizard.backup_requested = true;
            }
            ui.label(BACKUP_NOTE);
        }
        _ => {
            ui.heading(PURGE_TITLE);
            ui.label(format!(
                "Old transactions dated before December 31, {} will be removed. This cannot be undone.",
                wizard.last_closed.0
            ));
        }
    }
    if let Some(message) = &wizard.message {
        ui.label(message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("< Back").clicked() {
            wizard.page = wizard.page.saturating_sub(1);
        }
        if wizard.page < 2 {
            if ui
                .add_enabled(wizard.can_continue(), egui::Button::new("Next >"))
                .clicked()
            {
                wizard.page += 1;
            }
        } else if ui.button("Purge").clicked() {
            wizard.purge_requested = true;
        }
        let _ = ui.button("Cancel");
        let _ = ui.button("Help");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backup_page_blocks_until_a_backup_is_made() {
        let mut wizard = PurgeWizard::new(FiscalYear(2025));
        assert!(wizard.can_continue());
        wizard.page = 1;
        assert!(!wizard.can_continue());
        wizard.backup_made = true;
        assert!(wizard.can_continue());
        assert!(wizard
            .closed_year_line()
            .ends_with("most recently closed fiscal year ends on December 31, 2025."));
    }
}
