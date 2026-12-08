//! Change Accounting Period.
//!
//! Wording, the 24 open periods and the three boxes come from capture p-58.
//! Choosing a period sets where the next entry is dated; nothing is posted.

use figtree_core::period::{Period, PeriodSettings};

pub const TEXT: &str = "To change your current accounting period, from the list select the period you want to operate in. Moving forward, you should do this at the beginning of each new accounting period. If a \"lock\" icon appears next to periods listed in the box, security has been turned on. This restricts certain Figtree users from working with transactions that fall in periods prior to the currently open one.";

/// "01 - Jan, 2026 to Jan 31, 2026", the reference's own line.
pub fn period_line(period: Period) -> String {
    let year = period.year.0;
    let month = month_name(period.month);
    let last = days_in_month(year, period.month);
    format!(
        "{:02} - {month}, {year} to {month} {last}, {year}",
        period.month
    )
}

/// "12 - Dec 01, 2026 to Dec 31, 2026", the current-period box.
pub fn current_line(period: Period) -> String {
    let year = period.year.0;
    let month = month_name(period.month);
    let last = days_in_month(year, period.month);
    format!(
        "{:02} - {month} 01, {year} to {month} {last}, {year}",
        period.month
    )
}

pub fn fiscal_year_line(year: i32) -> String {
    format!("January 1, {year} to December 31, {year}")
}

fn month_name(month: u8) -> &'static str {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS[(month.clamp(1, 12) - 1) as usize]
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        _ => 28,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangePeriodWindow {
    pub periods: Vec<Period>,
    pub selected: usize,
    pub current: Period,
    pub fiscal_years: Vec<i32>,
}

impl ChangePeriodWindow {
    pub fn open(settings: &PeriodSettings) -> Self {
        let mut periods = Vec::new();
        for year in &settings.open_years {
            for month in 1..=12u8 {
                periods.push(Period::new(year.0, month));
            }
        }
        if periods.is_empty() {
            periods.push(settings.current);
        }
        let selected = periods
            .iter()
            .position(|period| *period == settings.current)
            .unwrap_or(0);
        Self {
            periods,
            selected,
            current: settings.current,
            fiscal_years: settings.open_years.iter().map(|year| year.0).collect(),
        }
    }

    pub fn chosen(&self) -> Period {
        self.periods
            .get(self.selected)
            .copied()
            .unwrap_or(self.current)
    }
}

pub fn draw_change_period(ui: &mut egui::Ui, window: &mut ChangePeriodWindow) {
    // Cancel, OK and Help head the dialog, then the paragraph and the period
    // list with its three boxes beside it (capture p-58).
    ui.horizontal(|ui| {
        let _ = ui.button("Cancel");
        let _ = ui.button("OK");
        let _ = ui.button("Help");
    });
    ui.label(TEXT);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label("Open Accounting Periods:");
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("open-periods")
                        .max_height(300.0)
                        .show(ui, |ui| {
                            for (index, period) in window.periods.iter().enumerate() {
                                if ui
                                    .selectable_label(
                                        window.selected == index,
                                        period_line(*period),
                                    )
                                    .clicked()
                                {
                                    window.selected = index;
                                }
                            }
                        });
                });
            });
        });
        ui.vertical(|ui| {
            ui.label("Current Accounting Period:");
            ui.group(|ui| ui.label(current_line(window.current)));
            ui.add_space(10.0);
            ui.label("Open Fiscal Years:");
            ui.group(|ui| {
                ui.vertical(|ui| {
                    for year in &window.fiscal_years {
                        ui.label(fiscal_year_line(*year));
                    }
                });
            });
            ui.add_space(10.0);
            ui.label("Open Payroll Tax Years:");
            ui.group(|ui| {
                ui.vertical(|ui| {
                    for year in &window.fiscal_years {
                        ui.label(fiscal_year_line(*year));
                    }
                });
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::period::FiscalYear;

    fn settings() -> PeriodSettings {
        PeriodSettings::new(1, Period::new(2026, 12))
    }

    #[test]
    fn the_lines_are_worded_as_the_capture_shows_them() {
        assert_eq!(
            period_line(Period::new(2026, 1)),
            "01 - Jan, 2026 to Jan 31, 2026"
        );
        assert_eq!(
            current_line(Period::new(2026, 12)),
            "12 - Dec 01, 2026 to Dec 31, 2026"
        );
        assert_eq!(
            fiscal_year_line(2026),
            "January 1, 2026 to December 31, 2026"
        );
    }

    #[test]
    fn the_window_lists_the_open_periods_and_highlights_the_current_one() {
        let window = ChangePeriodWindow::open(&settings());
        assert_eq!(window.periods.len(), 24);
        assert_eq!(window.chosen(), Period::new(2026, 12));
        assert_eq!(window.periods[0], Period::new(2026, 1));
        assert_eq!(window.periods[23], Period::new(2027, 12));
    }

    #[test]
    fn a_future_open_year_lists_its_twelve_months() {
        let mut settings = settings();
        settings.open_years = vec![FiscalYear(2026), FiscalYear(2027)];
        let window = ChangePeriodWindow::open(&settings);
        assert_eq!(window.fiscal_years, vec![2026, 2027]);
    }
}
