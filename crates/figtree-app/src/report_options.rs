//! The report Options window (capture p-127, `<Standard> Balance Sheet`).
//!
//! Every stock report opens the same window, titled with the report's own name;
//! the fields below are the ones the captured window shows. The Time Frame
//! choices beyond Current Period are help-derived.

use serde::{Deserialize, Serialize};

pub const TAB: &str = "Options";
pub const TIME_FRAME: &str = "Time Frame:";
pub const TIME_FRAMES: [&str; 5] = [
    "Current Period",
    "Period to Date",
    "Current Year",
    "Year to Date",
    "Custom",
];
pub const FROM: &str = "From:";
pub const TO: &str = "To:";
pub const PAGE_NUMBERS: &str = "Print Page Numbers";
pub const ZERO_AMOUNTS: &str = "Show Zero Amounts";
pub const ALL_CAPS: &str = "Print All Words Capitalized";
pub const CENTER: &str = "Center on Page";
pub const RIGHT_MARGIN: &str = "Right Margin:";
pub const LEFT_MARGIN: &str = "Left Margin:";
pub const INCHES: &str = "Inches";
pub const COPIES: &str = "Number Of Copies:";
pub const BUTTONS: [&str; 3] = ["OK", "Cancel", "Help"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportOptions {
    /// The report's name, which is also the window's title.
    pub report: String,
    pub time_frame: usize,
    pub from: String,
    pub to: String,
    pub page_numbers: bool,
    pub zero_amounts: bool,
    pub all_caps: bool,
    pub center: bool,
    pub right_margin: String,
    pub left_margin: String,
    pub copies: String,
    #[serde(skip)]
    pub ok_requested: bool,
}

impl ReportOptions {
    /// The window as the reference opens it: Current Period, both margins a
    /// quarter inch, one copy, and every tick clear.
    pub fn for_report(report: &str, from: &str, to: &str) -> Self {
        Self {
            report: report.to_string(),
            time_frame: 0,
            from: from.to_string(),
            to: to.to_string(),
            page_numbers: false,
            zero_amounts: false,
            all_caps: false,
            center: false,
            right_margin: "0.250".into(),
            left_margin: "0.250".into(),
            copies: "1".into(),
            ok_requested: false,
        }
    }
}

pub fn draw_options(ui: &mut egui::Ui, window: &mut ReportOptions) {
    ui.label(TAB);
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(TIME_FRAME);
        egui::ComboBox::from_id_salt("report-time-frame")
            .selected_text(TIME_FRAMES[window.time_frame.min(TIME_FRAMES.len() - 1)])
            .show_ui(ui, |ui| {
                for (index, name) in TIME_FRAMES.iter().enumerate() {
                    ui.selectable_value(&mut window.time_frame, index, *name);
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(FROM);
        ui.text_edit_singleline(&mut window.from);
        ui.label(TO);
        ui.text_edit_singleline(&mut window.to);
    });
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.checkbox(&mut window.page_numbers, PAGE_NUMBERS);
            ui.checkbox(&mut window.zero_amounts, ZERO_AMOUNTS);
            ui.checkbox(&mut window.all_caps, ALL_CAPS);
            ui.checkbox(&mut window.center, CENTER);
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RIGHT_MARGIN);
                ui.add(egui::TextEdit::singleline(&mut window.right_margin).desired_width(60.0));
                ui.label(INCHES);
            });
            ui.horizontal(|ui| {
                ui.label(LEFT_MARGIN);
                ui.add(egui::TextEdit::singleline(&mut window.left_margin).desired_width(60.0));
                ui.label(INCHES);
            });
            ui.horizontal(|ui| {
                ui.label(COPIES);
                ui.add(egui::TextEdit::singleline(&mut window.copies).desired_width(40.0));
            });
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
    fn the_window_opens_on_current_period_with_quarter_inch_margins() {
        let window = ReportOptions::for_report(
            "<Standard> Balance Sheet",
            "Period 12, (12/1/26)",
            "Period 12, (12/31/26)",
        );
        assert_eq!(window.report, "<Standard> Balance Sheet");
        assert_eq!(window.time_frame, 0);
        assert_eq!(TIME_FRAMES[0], "Current Period");
        assert_eq!(window.right_margin, "0.250");
        assert_eq!(window.left_margin, "0.250");
        assert_eq!(window.copies, "1");
        assert!(!window.page_numbers && !window.zero_amounts && !window.all_caps && !window.center);
    }
}
