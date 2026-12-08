//! Action Items.
//!
//! Wording, tabs, the filter line and the three columns come from capture p-34.
//! The reference fills the grid from its alert and to-do records; Figtree keeps
//! none yet, so the grid stays empty and the window says so rather than
//! inventing rows.

use figtree_core::arap::Date;

/// The window's own toolbar, left to right (capture p-34).
pub const TOOLBAR: [&str; 9] = [
    "Close", "Print", "Delete", "Recur", "Options", "E-mail", "Event", "Alert", "Help",
];

pub const TABS: [&str; 3] = ["Alerts", "To Do", "Events"];

/// The grid's three headings: the captured header reads "Date Emailed",
/// "Alert For", "Alert Condition". There is no Entries column.
pub const COLUMNS: [&str; 3] = ["Date Emailed", "Alert For", "Alert Condition"];

pub const FILTER_LINE: &str = "Filtered to display event types of no activities, selected A/R transactions, selected A/P transactions, and paychecks.";

pub const FILTER_CHOICES: [&str; 1] = ["All To Do's and Events"];

/// Saturdy, December 5, 2026 as the reference prints the day banner.
pub fn day_banner(date: Date) -> String {
    const WEEKDAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    const MONTHS: [&str; 12] = [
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
    ];
    let month = MONTHS[(date.month.clamp(1, 12) - 1) as usize];
    format!(
        "{}, {} {}, {}",
        WEEKDAYS[weekday(date.year, date.month, date.day)],
        month,
        date.day,
        date.year
    )
}

/// Sakamoto's method: 0 = Sunday, as the array above.
fn weekday(year: i32, month: u8, day: u8) -> usize {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut year = year;
    if month < 3 {
        year -= 1;
    }
    let index = (year + year / 4 - year / 100
        + year / 400
        + OFFSETS[(month.clamp(1, 12) - 1) as usize]
        + day as i32)
        .rem_euclid(7);
    index as usize
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionItemsWindow {
    pub date: String,
    pub tab: usize,
    pub filter: usize,
}

impl Default for ActionItemsWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl ActionItemsWindow {
    pub fn new() -> Self {
        Self {
            date: Date::today().us_long(),
            tab: 0,
            filter: 0,
        }
    }

    /// The banner over the grid, or nothing while the date cannot be read.
    pub fn banner(&self) -> String {
        Date::parse(self.date.trim())
            .map(day_banner)
            .unwrap_or_default()
    }

    /// A date that cannot be read is put back to today when the box loses
    /// focus, as the reference does silently (capture p-567).
    pub fn normalise_date(&mut self) {
        if Date::parse(self.date.trim()).is_err() {
            self.date = Date::today().us_long();
        }
    }

    /// Rows for the chosen tab. Nothing records alerts yet, so every tab is
    /// empty and the window prints no rows.
    pub fn rows(&self) -> Vec<[String; 3]> {
        Vec::new()
    }
}

pub fn draw_action_items(ui: &mut egui::Ui, window: &mut ActionItemsWindow) {
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let _ = ui.button(label);
        }
    });
    ui.horizontal(|ui| {
        ui.label("Date");
        if ui.text_edit_singleline(&mut window.date).lost_focus() {
            window.normalise_date();
        }
        egui::ComboBox::from_id_salt("action-filter")
            .selected_text(FILTER_CHOICES[window.filter.min(FILTER_CHOICES.len() - 1)])
            .show_ui(ui, |ui| {
                for (index, choice) in FILTER_CHOICES.iter().enumerate() {
                    ui.selectable_value(&mut window.filter, index, *choice);
                }
            });
    });
    ui.label(FILTER_LINE);
    // The template's own "nothing filtered out" line (pawlegacy.dll:415).
    if window.filter == 0 {
        ui.label("All event types displayed.");
    }
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut window.tab, index, *tab);
        }
    });
    let banner = window.banner();
    if !banner.is_empty() {
        ui.label(banner);
    }
    egui::Grid::new("action-items")
        .num_columns(COLUMNS.len())
        .min_col_width(90.0)
        .striped(true)
        .show(ui, |ui| {
            // The reference draws a filled heading band above an empty grid
            // (capture p-34).
            for heading in COLUMNS {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width() / COLUMNS.len() as f32, 18.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .rect_filled(rect, 0.0, egui::Color32::from_rgb(0xE8, 0xE8, 0xE8));
                ui.painter().text(
                    rect.left_center() + egui::vec2(4.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    heading,
                    egui::FontId::proportional(13.0),
                    egui::Color32::BLACK,
                );
            }
            ui.end_row();
            for row in window.rows() {
                for cell in row {
                    ui.label(cell);
                }
                ui.end_row();
            }
            if window.rows().is_empty() {
                for _ in 0..6 {
                    for _ in COLUMNS {
                        let _ = ui.allocate_response(egui::vec2(90.0, 18.0), egui::Sense::hover());
                    }
                    ui.end_row();
                }
            }
        });
}

#[test]
fn the_toolbar_and_headings_are_the_captured_ones() {
    // Capture p-34, read row by row: Recur (not Recalculate), and Alert
    // before Help with Event ahead of it.
    assert_eq!(
        TOOLBAR,
        ["Close", "Print", "Delete", "Recur", "Options", "E-mail", "Event", "Alert", "Help"]
    );
    assert_eq!(COLUMNS, ["Date Emailed", "Alert For", "Alert Condition"]);
    assert_eq!(TABS, ["Alerts", "To Do", "Events"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_banner_matches_the_captured_day() {
        let date = Date::parse("12/5/2026").expect("date");
        assert_eq!(day_banner(date), "Saturday, December 5, 2026");
        let christmas = Date::parse("12/25/2026").expect("date");
        assert_eq!(day_banner(christmas), "Friday, December 25, 2026");
    }

    #[test]
    fn every_tab_is_empty_because_nothing_records_alerts_yet() {
        let window = ActionItemsWindow::new();
        assert!(window.rows().is_empty());
        assert_eq!(TABS, ["Alerts", "To Do", "Events"]);
    }
}
