//! Back Up Company (capture p-349).
//!
//! Figtree backs up by asking SQLite to write a consistent copy of the company
//! file, which is the whole of the data. Archives and attachments are not part
//! of the company file, so those two ticks are shown but do nothing.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Back Up Company";
pub const INTRO: &str = "This process will back up your company data and customized forms.";
pub const REMIND: &str = "Remind me when I have not backed up in";
pub const DAYS_LABEL: &str = "day(s)";
pub const GROUP: &str = "Local Backup Settings";
pub const INCLUDE_NAME: &str = "Include company name in the backup file name";
pub const INCLUDE_ARCHIVES: &str = "Include archives in the backup";
pub const INCLUDE_ATTACHMENTS: &str = "Include attachments in the backup";
pub const ONLINE_LINK: &str = "Protect your data from PC failures. Free Online Backup for 1 year.";
pub const BUTTONS: [&str; 4] = ["Back Up", "Back Up Online", "Close", "Help"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupWindow {
    pub remind: bool,
    pub days: String,
    pub include_name: bool,
    pub include_archives: bool,
    pub include_attachments: bool,
    #[serde(skip)]
    pub back_up_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for BackupWindow {
    fn default() -> Self {
        Self {
            remind: false,
            days: "7".into(),
            include_name: false,
            include_archives: false,
            include_attachments: false,
            back_up_requested: false,
            message: None,
        }
    }
}

impl BackupWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        db.setting("backup.settings")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("backup.settings", &text)
            .map_err(|error| error.to_string())
    }

    /// The name the copy takes inside `dir`. The reference puts the date in
    /// the name; ours adds the time so two backups on one day do not collide.
    pub fn file_name(&self, company: &str, stamp: &str) -> String {
        if self.include_name {
            format!("{company}-{stamp}.figtree")
        } else {
            format!("{stamp}.figtree")
        }
    }

    pub fn back_up(&self, db: &figtree_store::CompanyDb, dir: &Path) -> Result<PathBuf, String> {
        let company = db
            .info()
            .map(|info| info.name)
            .unwrap_or_else(|_| "company".to_string());
        let stamp = stamp();
        let target = dir.join(self.file_name(&company, &stamp));
        db.save_copy(&target).map_err(|error| error.to_string())?;
        Ok(target)
    }
}

/// `YYMMDDHHMM`, so copies sort and never overwrite each other.
fn stamp() -> String {
    let day = figtree_core::arap::Date::today();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|span| span.as_secs())
        .unwrap_or(0);
    let minute = (now / 60) % 60;
    let hour = (now / 3600) % 24;
    format!(
        "{:02}{:02}{:02}{:02}{:02}",
        day.year % 100,
        day.month,
        day.day,
        hour,
        minute
    )
}

pub fn draw_backup(ui: &mut egui::Ui, window: &mut BackupWindow) {
    ui.heading(TITLE);
    ui.label(INTRO);
    ui.horizontal(|ui| {
        ui.checkbox(&mut window.remind, REMIND);
        ui.add(egui::TextEdit::singleline(&mut window.days).desired_width(30.0));
        ui.label(DAYS_LABEL);
    });
    ui.group(|ui| {
        ui.label(GROUP);
        ui.checkbox(&mut window.include_name, INCLUDE_NAME);
        ui.checkbox(&mut window.include_archives, INCLUDE_ARCHIVES);
        ui.add_enabled(
            false,
            egui::Checkbox::new(&mut window.include_attachments, INCLUDE_ATTACHMENTS),
        );
    });
    ui.label(ONLINE_LINK);
    ui.horizontal(|ui| {
        if ui.button(BUTTONS[0]).clicked() {
            window.back_up_requested = true;
        }
        let _ = ui.button(BUTTONS[1]);
        for label in &BUTTONS[2..] {
            let _ = ui.button(*label);
        }
    });
    if let Some(message) = &window.message {
        ui.label(message.clone());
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
    fn the_company_name_goes_in_the_file_name_only_when_ticked() {
        let window = BackupWindow::default();
        assert_eq!(window.file_name("ACME", "2601020304"), "2601020304.figtree");
        let window = BackupWindow {
            include_name: true,
            ..BackupWindow::default()
        };
        assert_eq!(
            window.file_name("ACME", "2601020304"),
            "ACME-2601020304.figtree"
        );
    }

    #[test]
    fn a_backup_lands_in_the_chosen_folder() {
        let db = company();
        let dir = std::env::temp_dir().join(format!("figtree-backup-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let window = BackupWindow::default();
        let path = window.back_up(&db, &dir).expect("backup");
        assert!(path.exists());
        assert_eq!(std::fs::read(&path).map(|bytes| bytes.len() > 0), Ok(true));
        std::fs::remove_dir_all(&dir).ok();
    }
}
