//! Daily Register (capture p-371).
//!
//! One row per transaction type, with a count and an amount for today and for
//! the open period. Only the journal-backed rows can be filled from what
//! Figtree stores today; the rest print a true zero rather than a guess.

pub const TITLE: &str = "Daily Register";
pub const MENUS: [&str; 5] = ["File", "Edit", "Go To", "Window", "Help"];
pub const TOOLBAR: [&str; 3] = ["Back", "Forward", "Print"];
pub const HOW_DO_I: &str = "How Do I...";
/// The capture prints a "Daily Register" title above the grid and calls the
/// first heading plainly "Type" (p-371).
pub const GRID_TITLE: &str = "Daily Register";
pub const COLUMNS: [&str; 5] = [
    "Type",
    "Total Transactions",
    "Amount",
    "Total Transactions",
    "Amount",
];
pub const GROUP_HEADINGS: [&str; 2] = ["Daily Register Totals", "Current Period Totals"];
pub const PRINT_LINK: &str = "Print Daily Register";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DailyRegister {
    pub heading: String,
    pub company: String,
    pub rows: Vec<figtree_reports::daily::Row>,
    pub total: figtree_reports::daily::Register,
}

impl DailyRegister {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let day = figtree_core::arap::Date::today();
        let (year, month) = db
            .info()
            .map(|info| (info.current_year, info.current_month))
            .unwrap_or((day.year, day.month));
        let entries = db.journals().unwrap_or_default();
        let mut register = figtree_reports::daily::daily_register(day, (year, month), &entries);
        let rows = std::mem::take(&mut register.rows);
        let company = db.company_name().unwrap_or_default();
        Self {
            heading: weekday_heading(day),
            company,
            rows,
            total: register,
        }
    }

    pub fn row(&self, kind: &str) -> Option<&figtree_reports::daily::Row> {
        self.rows.iter().find(|row| row.kind == kind)
    }
}

/// "Monday, December 07, 2026", the line the window prints above the table.
pub fn weekday_heading(day: figtree_core::arap::Date) -> String {
    const WEEKDAYS: [&str; 7] = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    let index = weekday_index(day.year, day.month, day.day);
    let weekday = WEEKDAYS[index];
    let months = figtree_app_months();
    let month = months[(day.month as usize - 1).min(11)];
    format!("{weekday}, {month} {:02}, {}", day.day, day.year)
}

/// Day 0 is Monday, by Sakamoto's method, so no date crate is needed.
fn weekday_index(year: i32, month: u8, day: u8) -> usize {
    const OFFSETS: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = i64::from(year);
    if month < 3 {
        y -= 1;
    }
    let month = usize::from(month.clamp(1, 12));
    let weekday =
        (y + y / 4 - y / 100 + y / 400 + OFFSETS[month - 1] + i64::from(day) - 1).rem_euclid(7);
    weekday as usize
}

fn figtree_app_months() -> [&'static str; 12] {
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ]
}

pub fn draw_daily_register(ui: &mut egui::Ui, window: &mut DailyRegister) {
    ui.horizontal(|ui| {
        for label in MENUS {
            let _ = ui.button(label);
        }
    });
    ui.horizontal(|ui| {
        let _ = ui.add_enabled(false, egui::Button::new(TOOLBAR[0]));
        let _ = ui.add_enabled(false, egui::Button::new(TOOLBAR[1]));
        let _ = ui.button(TOOLBAR[2]);
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.heading(window.heading.clone());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.heading(TITLE);
        });
    });
    ui.label(window.company.clone());
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.hyperlink(HOW_DO_I);
        });
    });
    // Numbers line up under their right-aligned headings, and the totals row
    // carries the Print link, exactly as the reference does (capture p-371).
    let right = |ui: &mut egui::Ui, text: &str| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(text);
        });
    };
    ui.label(GRID_TITLE);
    egui::Grid::new("daily-register")
        .num_columns(5)
        .striped(true)
        .min_col_width(90.0)
        .show(ui, |ui| {
            ui.strong(COLUMNS[0]);
            ui.strong(GROUP_HEADINGS[0]);
            ui.label("");
            ui.strong(GROUP_HEADINGS[1]);
            ui.label("");
            ui.end_row();
            ui.label("");
            ui.strong(COLUMNS[1]);
            ui.strong(COLUMNS[2]);
            ui.strong(COLUMNS[3]);
            ui.strong(COLUMNS[4]);
            ui.end_row();
            for row in &window.rows {
                ui.label(row.kind);
                right(ui, &row.day_count.to_string());
                right(ui, &row.day_amount.to_string());
                right(ui, &row.period_count.to_string());
                right(ui, &row.period_amount.to_string());
                ui.end_row();
            }
            ui.hyperlink(PRINT_LINK);
            right(ui, &window.total.day_count.to_string());
            right(ui, &window.total.day_amount.to_string());
            right(ui, &window.total.period_count.to_string());
            right(ui, &window.total.period_amount.to_string());
            ui.end_row();
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heading_reads_like_the_reference() {
        let day = figtree_core::arap::Date::parse("2026-12-07").expect("date");
        assert_eq!(weekday_heading(day), "Monday, December 07, 2026");
        let day = figtree_core::arap::Date::parse("12/6/26").expect("date");
        assert_eq!(weekday_heading(day), "Sunday, December 06, 2026");
    }

    #[test]
    fn the_rows_follow_the_captured_order() {
        assert_eq!(figtree_reports::daily::TYPES[8], "Time Tickets");
        assert_eq!(figtree_reports::daily::TYPES[14], "Job Register");
    }
}
