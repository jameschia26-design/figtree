//! Set Up Accounting Periods (dialog template `pawlegacy.dll:152`, 368 x 171).
//!
//! Built from the dialog template: the two fiscal-year grids ("Period", "From",
//! "To"), the three boxes, and every caption come from it verbatim, including
//! the second grid's "Next Fiscal Year Accounting Periods" heading. The window
//! is not opened from any path in the reference build that was driven, so the
//! matrix marks it built from the template and no behaviour here is claimed as
//! observed.

use figtree_core::arap::Date;

pub const TITLE: &str = "Set Up Accounting Periods";
pub const BUTTONS: [&str; 3] = ["OK", "Cancel", "Help"];
pub const FISCAL_YEAR: &str = "Fiscal Year";
pub const PERIOD_COUNT: &str = "Number of accounting periods in the fiscal year:";
pub const FIRST_PERIOD: &str = "First period in which you will be entering data:";
pub const CALENDAR_YEAR: &str = "Calendar Year:";
pub const PAYROLL_YEAR: &str = "The new Payroll year will be:";
pub const CURRENT_HEADING: &str = "Current Fiscal Year Accounting Periods";
pub const NEXT_HEADING: &str = "Next Fiscal Year Accounting Periods";
pub const GRID_HEADING: [&str; 3] = ["Period", "From", "To"];

/// One row of either grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodRow {
    pub number: u8,
    pub from: String,
    pub to: String,
}

/// The dialog's contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodSetup {
    pub periods: u8,
    /// The month the first period starts in, 1-12.
    pub first_period: u8,
    pub calendar_year: i32,
    pub ok_requested: bool,
}

impl Default for PeriodSetup {
    fn default() -> Self {
        Self::new()
    }
}

impl PeriodSetup {
    pub fn new() -> Self {
        let today = Date::today();
        Self {
            periods: 12,
            first_period: 1,
            calendar_year: today.year,
            ok_requested: false,
        }
    }

    /// Draws the window as its template lays it out (pawlegacy.dll:152). The
    /// reference never opened it on any path that was driven, so the layout is
    /// the template's and nothing here is claimed as observed.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for label in BUTTONS {
                if ui.button(label).clicked() && label == "OK" {
                    self.ok_requested = true;
                }
            }
        });
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label(FISCAL_YEAR);
                ui.separator();
                ui.label(PERIOD_COUNT);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.periods.to_string())
                            .desired_width(40.0),
                    );
                });
                ui.label(FIRST_PERIOD);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.first_period.to_string())
                            .desired_width(40.0),
                    );
                });
                ui.separator();
                ui.label(CURRENT_HEADING);
                period_grid(ui, "current-periods", &self.current_rows());
            });
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(CALENDAR_YEAR);
                    ui.monospace(self.calendar_year.to_string());
                });
                ui.label(PAYROLL_YEAR);
                ui.monospace(self.calendar_year.to_string());
                ui.add_space(8.0);
                ui.label(NEXT_HEADING);
                period_grid(ui, "next-periods", &self.next_rows());
            });
        });
    }

    /// The current year's grid: period *n* runs from the first period's month
    /// for *n - 1* months, and each period ends on the last day of its month.
    pub fn current_rows(&self) -> Vec<PeriodRow> {
        let mut rows = Vec::new();
        let mut year = self.calendar_year;
        let mut month = self.first_period.max(1);
        for number in 1..=self.periods {
            rows.push(self.row(number, year, month));
            month += 1;
            if month > 12 {
                month = 1;
                year += 1;
            }
        }
        rows
    }

    /// The next year's grid starts where the current one ended.
    pub fn next_rows(&self) -> Vec<PeriodRow> {
        let mut year = self.calendar_year;
        let mut month = self.first_period.max(1);
        for _ in 0..self.periods {
            month += 1;
            if month > 12 {
                month = 1;
                year += 1;
            }
        }
        let shifted = PeriodSetup {
            first_period: month,
            calendar_year: year,
            ..self.clone()
        };
        shifted.current_rows()
    }

    fn row(&self, number: u8, year: i32, month: u8) -> PeriodRow {
        let last = days_in_month(year, month);
        PeriodRow {
            number,
            from: Date {
                year,
                month,
                day: 1,
            }
            .us_short(),
            to: Date {
                year,
                month,
                day: last,
            }
            .us_short(),
        }
    }
}

/// Days in a month; the core keeps its copy private to the modules that use it.
fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 30,
    }
}

/// One of the two period grids: the template's three column headings and its
/// rows.
fn period_grid(ui: &mut egui::Ui, id: &str, rows: &[PeriodRow]) {
    egui::Grid::new(id)
        .num_columns(GRID_HEADING.len())
        .striped(true)
        .show(ui, |ui| {
            for heading in GRID_HEADING {
                ui.strong(heading);
            }
            ui.end_row();
            for row in rows {
                ui.label(row.number.to_string());
                ui.label(row.from.clone());
                ui.label(row.to.clone());
                ui.end_row();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_periods_run_month_by_month_from_the_first() {
        let setup = PeriodSetup {
            periods: 12,
            first_period: 1,
            calendar_year: 2026,
            ok_requested: false,
        };
        let rows = setup.current_rows();
        assert_eq!(rows.len(), 12);
        assert_eq!(rows[0].number, 1);
        assert_eq!(rows[0].from, "1/1/26");
        assert_eq!(rows[0].to, "1/31/26");
        assert_eq!(rows[11].to, "12/31/26");
    }

    #[test]
    fn a_july_start_crosses_into_the_next_year() {
        let setup = PeriodSetup {
            periods: 12,
            first_period: 7,
            calendar_year: 2026,
            ok_requested: false,
        };
        let rows = setup.current_rows();
        assert_eq!(rows[0].from, "7/1/26");
        assert_eq!(rows[11].from, "6/1/27");
        assert_eq!(rows[11].to, "6/30/27");
        let next = setup.next_rows();
        assert_eq!(next.len(), 12);
        assert_eq!(next[0].from, "7/1/27");
    }

    #[test]
    fn a_thirteen_period_year_still_ends_on_a_month_end() {
        let setup = PeriodSetup {
            periods: 13,
            first_period: 1,
            calendar_year: 2026,
            ok_requested: false,
        };
        let rows = setup.current_rows();
        assert_eq!(rows.len(), 13);
        assert_eq!(rows[12].to, "1/31/27");
        assert_eq!(rows[12].from, "1/1/27");
    }
}
