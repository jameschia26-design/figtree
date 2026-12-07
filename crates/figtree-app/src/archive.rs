//! Archive Company (capture p-358).
//!
//! Archiving writes a separate copy of the company. The reference opens that
//! copy read-only and refuses edits; Figtree writes the copy and records that
//! it is an archive. Opening an archive read-only is not built yet, and the
//! golden says so.

use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Archive Company";
pub const INTRO: &str = "Archiving a company creates a separate copy of your company in a read-only state. You can view transactions and print reports while in an archived company, but you cannot edit or delete existing transactions or add new transactions.";
pub const NOTE: &str = "Note: It is recommended that you run data verification prior to archiving your company to ensure that there are no data errors.";
pub const NAME_LABEL: &str = "Archive Name:";
pub const BUTTONS: [&str; 3] = ["Archive", "Cancel", "Help"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveWindow {
    pub name: String,
    #[serde(skip)]
    pub archive_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for ArchiveWindow {
    fn default() -> Self {
        Self {
            name: Self::default_name(),
            archive_requested: false,
            message: None,
        }
    }
}

impl ArchiveWindow {
    /// The reference opens with `Archive-MMDDYY` for the system date.
    pub fn default_name() -> String {
        let day = figtree_core::arap::Date::today();
        format!(
            "Archive-{:02}{:02}{:02}",
            day.month,
            day.day,
            day.year % 100
        )
    }

    pub fn archive(
        &self,
        db: &figtree_store::CompanyDb,
        dir: &std::path::Path,
    ) -> Result<std::path::PathBuf, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("You must enter an archive name.".to_string());
        }
        let target = dir.join(format!("{name}.figtree"));
        db.save_copy(&target).map_err(|error| error.to_string())?;
        db.set_setting("archive.name", name)
            .map_err(|error| error.to_string())?;
        Ok(target)
    }
}

pub fn draw_archive(ui: &mut egui::Ui, window: &mut ArchiveWindow) {
    ui.heading(TITLE);
    ui.label(INTRO);
    ui.label(NOTE);
    ui.horizontal(|ui| {
        ui.label(NAME_LABEL);
        ui.text_edit_singleline(&mut window.name);
    });
    if let Some(message) = &window.message {
        ui.label(message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button(BUTTONS[0]).clicked() {
            window.archive_requested = true;
        }
        for label in &BUTTONS[1..] {
            let _ = ui.button(*label);
        }
    });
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
    fn the_default_name_carries_the_system_date() {
        let name = ArchiveWindow::default_name();
        assert!(name.starts_with("Archive-"));
        assert_eq!(name.len(), "Archive-120726".len());
    }

    #[test]
    fn archiving_writes_a_copy_and_records_the_name() {
        let db = company();
        let dir = std::env::temp_dir().join(format!("figtree-archive-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let window = ArchiveWindow {
            name: "Archive-TEST".into(),
            ..ArchiveWindow::default()
        };
        let path = window.archive(&db, &dir).expect("archive");
        assert!(path.exists());
        assert_eq!(
            db.setting("archive.name").ok().flatten().as_deref(),
            Some("Archive-TEST")
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_empty_name_is_refused() {
        let db = company();
        let window = ArchiveWindow {
            name: "  ".into(),
            ..ArchiveWindow::default()
        };
        assert_eq!(
            window.archive(&db, std::path::Path::new(".")),
            Err("You must enter an archive name.".to_string())
        );
    }
}
