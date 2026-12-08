//! Report Styles.
//!
//! The tab pair, the Style box and the eight section rows with their fonts come
//! straight from capture p-272. A style is a list of sections, each with the
//! tick that shows it and the font it prints in; the standard professional style
//! is the one the reference starts on.

use serde::{Deserialize, Serialize};

pub const TABS: [&str; 2] = ["General", "Style Defaults"];

/// The eight sections and the fonts they print, as capture p-655 shows them in
/// Maintain your report styles (the same list as the report's own Fonts tab).
pub const SECTIONS: [(&str, &str); 8] = [
    ("Report Print Date", "Arial, 8pt, Bold, Black, Western"),
    ("Company Name", "Arial, 12pt, Bold, Black, Western"),
    ("Title 1", "Arial, 11pt, Bold, Black, Western"),
    ("Title 2", "Arial, 11pt, Bold, Black, Western"),
    ("Filter Settings", "Arial, 8pt, Black, Western"),
    ("Field Titles", "Arial, 9pt, Bold, Black, Western"),
    ("Report Data", "Arial, 9pt, Black, Western"),
    ("Report Totals", "Arial, 9pt, Bold, Black, Western"),
];

pub const STANDARD: &str = "<Standard> Professional";

/// The report areas whose default style the second tab lists (capture p-370).
pub const AREAS: [&str; 9] = [
    "Accounts Receivable",
    "Accounts Payable",
    "Payroll",
    "General Ledger",
    "Inventory",
    "Job Reports",
    "Account Reconciliation",
    "Time/Expense Reports",
    "Company Reports",
];

pub const DEFAULTS_LABEL: &str = "Select a default style for standard reports in each report area";

/// The window's own toolbar (capture p-368); Delete waits for a saved style.
pub const TOOLBAR: [&str; 5] = ["Close", "Save", "Delete", "New", "Help"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleRow {
    pub show: bool,
    pub section: String,
    pub font: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportStyle {
    pub name: String,
    pub rows: Vec<StyleRow>,
    #[serde(skip)]
    pub tab: usize,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for ReportStyle {
    fn default() -> Self {
        Self::standard()
    }
}

impl ReportStyle {
    /// The style the reference opens on, with the fonts the capture shows.
    pub fn standard() -> Self {
        Self {
            name: STANDARD.to_string(),
            rows: SECTIONS
                .iter()
                .map(|(section, font)| StyleRow {
                    // The reference starts with the print date hidden.
                    show: *section != "Report Print Date",
                    section: (*section).to_string(),
                    font: (*font).to_string(),
                })
                .collect(),
            tab: 0,
            save_requested: false,
            message: None,
        }
    }

    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut style = ReportStyle::standard();
        if let Ok(Some(text)) = db.setting("report.style") {
            if let Ok(saved) = serde_json::from_str::<ReportStyle>(&text) {
                style.rows = saved.rows;
                style.name = saved.name;
            }
        }
        style.save_requested = false;
        style.message = None;
        style
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("report.style", &text)
            .map_err(|error| error.to_string())
    }

    /// The sections the style prints, in order.
    pub fn shown(&self) -> Vec<&StyleRow> {
        self.rows.iter().filter(|row| row.show).collect()
    }
}

pub fn draw_report_styles(ui: &mut egui::Ui, style: &mut ReportStyle) {
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let enabled = label != "Delete";
            let clicked = ui.add_enabled(enabled, egui::Button::new(label)).clicked();
            if clicked && (label == "Save" || label == "Close") {
                style.save_requested = true;
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut style.tab, index, *tab);
        }
    });
    match style.tab {
        0 => {
            ui.label("Maintain your report styles");
            ui.horizontal(|ui| {
                ui.label("Style:");
                egui::ComboBox::from_id_salt("report-style-name")
                    .selected_text(style.name.clone())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut style.name, STANDARD.to_string(), STANDARD);
                    });
            });
            egui::Grid::new("report-styles")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    for heading in ["Show", "Section", "Font Detail"] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    for row in &mut style.rows {
                        ui.checkbox(&mut row.show, "");
                        ui.label(row.section.clone());
                        ui.label(row.font.clone());
                        ui.end_row();
                    }
                });
        }
        _ => {
            ui.label(DEFAULTS_LABEL);
            egui::Grid::new("report-style-defaults")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Report Area");
                    ui.strong("Default Style");
                    ui.end_row();
                    for area in AREAS {
                        ui.label(area);
                        ui.label(style.name.clone());
                        ui.end_row();
                    }
                });
        }
    }
    if let Some(message) = &style.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_defaults_tab_lists_the_nine_captured_areas() {
        assert_eq!(super::AREAS.len(), 9);
        assert_eq!(super::AREAS[0], "Accounts Receivable");
        assert_eq!(super::AREAS[8], "Company Reports");
    }

    use super::*;

    fn company() -> figtree_store::CompanyDb {
        let mut db = figtree_store::CompanyDb::open_memory().expect("company");
        db.create_company(
            "SYNTHETIC PARITY FIXTURE",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
            true,
            true,
        )
        .expect("create");
        db
    }

    #[test]
    fn the_standard_style_carries_the_captured_sections_and_fonts() {
        let style = ReportStyle::standard();
        assert_eq!(style.name, "<Standard> Professional");
        assert!(!style.rows[0].show, "the print date starts hidden");
        assert_eq!(style.rows.len(), 8);
        assert_eq!(style.rows[0].section, "Report Print Date");
        assert_eq!(style.rows[1].font, "Arial, 12pt, Bold, Black, Western");
        assert_eq!(
            style.shown().len(),
            7,
            "everything but the print date prints"
        );
    }

    #[test]
    fn a_style_survives_being_saved_and_reloaded() {
        let db = company();
        let mut style = ReportStyle::standard();
        style.rows[0].show = false;
        style.rows[1].font = "Arial, 14pt, Bold, Black, Western".into();
        style.store(&db).expect("store");
        let loaded = ReportStyle::load(&db);
        assert!(!loaded.rows[0].show);
        assert_eq!(loaded.rows[1].font, "Arial, 14pt, Bold, Black, Western");
        assert_eq!(loaded.shown().len(), 7);
    }
}
