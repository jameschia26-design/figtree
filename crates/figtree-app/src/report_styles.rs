//! Report Styles.
//!
//! The tab pair, the Style box and the eight section rows with their fonts come
//! straight from capture p-272. A style is a list of sections, each with the
//! tick that shows it and the font it prints in; the standard professional style
//! is the one the reference starts on.

use serde::{Deserialize, Serialize};

pub const TABS: [&str; 2] = ["General", "Style Defaults"];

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

pub const STANDARD: &str = "<Standard>·Professional";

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
                    show: true,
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
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut style.tab, index, *tab);
        }
    });
    match style.tab {
        0 => {
            ui.label("Maintain your report styles");
            ui.horizontal(|ui| {
                ui.label("Style:");
                ui.label(style.name.clone());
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
            ui.label("The style defaults are not built yet.");
        }
    }
    if let Some(message) = &style.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        style.save_requested = true;
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(style.name, "<Standard>·Professional");
        assert_eq!(style.rows.len(), 8);
        assert_eq!(style.rows[0].section, "Report Print Date");
        assert_eq!(style.rows[1].font, "Arial, 12pt, Bold, Black, Western");
        assert_eq!(style.shown().len(), 8);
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
