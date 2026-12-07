//! Year-End Wizard.
//!
//! Two pages captured: Welcome (p-300) and Close Options (p-301). The wizard
//! closes the oldest open fiscal year and moves the company into the next one;
//! the closing entry goes in through `CompanyDb::close_year`, so the whole close
//! is one transaction.

use figtree_core::period::FiscalYear;

pub const WELCOME_TITLE: &str = "Welcome to the Figtree Year-End Wizard";
pub const WELCOME: [&str; 3] = [
    "Figtree allows you to enter and maintain data in two open payroll tax years and two open fiscal years. The term “payroll tax year” refers to the calendar year in which company payroll taxes are collected and paid, and vendor 1099 forms are printed. The term “fiscal year” refers to the annual time frame in which general ledger transactions are entered.",
    "This Year-End Wizard will assist you in closing the first of two open years (payroll or fiscal or both). Closing the first open year opens a new year and allows you to enter new data.",
    "To ensure that you have prepared for a year-end close, please refer to the Figtree Year-End Guide.",
];
pub const CLOSE_OPTIONS: &str = "Figtree strongly recommends that you do not close either your fiscal or payroll tax years at this time. The company you are attempting to close is operating in the first of two open fiscal years. We recommend you wait until you have paid your income taxes for the first fiscal year before closing that year.";
pub const CLOSE_NOTE: &str = "NOTE: Please refer to the year-end guide for help with closing.";

/// The three ways the reference offers to close.
pub const CHOICES: [&str; 3] = [
    "Fiscal and Payroll Tax Years",
    "Fiscal Year",
    "Payroll Tax Year",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearEndWizard {
    pub page: usize,
    pub choice: usize,
    pub fiscal_years: Vec<FiscalYear>,
    pub payroll_years: Vec<FiscalYear>,
    pub close_requested: bool,
    pub message: Option<String>,
}

impl YearEndWizard {
    pub fn new(current: FiscalYear) -> Self {
        Self {
            page: 0,
            choice: 0,
            fiscal_years: vec![current, FiscalYear(current.0 + 1)],
            payroll_years: vec![current, FiscalYear(current.0 + 1)],
            close_requested: false,
            message: None,
        }
    }

    /// The year the close would shut, oldest open year first.
    pub fn closing_year(&self) -> Option<FiscalYear> {
        self.fiscal_years.first().copied()
    }

    /// True while the company is in the first of two open years, which is when
    /// the reference shows its recommendation.
    pub fn recommends_waiting(&self) -> bool {
        self.fiscal_years.len() > 1
    }

    pub fn year_line(year: FiscalYear) -> String {
        format!("January 1, {} to December 31, {}", year.0, year.0)
    }
}

pub fn draw_year_end(ui: &mut egui::Ui, wizard: &mut YearEndWizard) {
    match wizard.page {
        0 => {
            ui.heading(WELCOME_TITLE);
            for paragraph in WELCOME {
                ui.label(paragraph);
            }
            ui.label("Current Open Years");
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label("Fiscal Years:");
                    for year in &wizard.fiscal_years {
                        ui.label(YearEndWizard::year_line(*year));
                    }
                });
                ui.vertical(|ui| {
                    ui.label("Payroll Tax Years:");
                    for year in &wizard.payroll_years {
                        ui.label(YearEndWizard::year_line(*year));
                    }
                });
            });
            ui.label("Click Next to continue.");
            ui.label("Click Help for more information on any window.");
        }
        _ => {
            ui.heading("Close Options");
            ui.label(CLOSE_OPTIONS);
            ui.label("Years to Close");
            for (index, choice) in CHOICES.iter().enumerate() {
                ui.radio_value(&mut wizard.choice, index, *choice);
            }
            if let Some(year) = wizard.closing_year() {
                ui.label(YearEndWizard::year_line(year));
            }
            ui.label(CLOSE_NOTE);
        }
    }
    if let Some(message) = &wizard.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("< Back").clicked() {
            wizard.page = wizard.page.saturating_sub(1);
        }
        if wizard.page == 0 {
            if ui.button("Next >").clicked() {
                wizard.page = 1;
            }
        } else if ui.button("Close Year").clicked() {
            wizard.close_requested = true;
        }
        let _ = ui.button("Cancel");
        let _ = ui.button("Help");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wizard_opens_on_welcome_with_both_open_years() {
        let wizard = YearEndWizard::new(FiscalYear(2026));
        assert_eq!(wizard.page, 0);
        assert_eq!(
            wizard.fiscal_years,
            vec![FiscalYear(2026), FiscalYear(2027)]
        );
        assert!(wizard.recommends_waiting());
        assert_eq!(wizard.closing_year(), Some(FiscalYear(2026)));
        assert_eq!(
            YearEndWizard::year_line(FiscalYear(2026)),
            "January 1, 2026 to December 31, 2026"
        );
    }
}
