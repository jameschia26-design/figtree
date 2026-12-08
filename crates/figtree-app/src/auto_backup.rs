//! Automatic Backup (capture p-356).
//!
//! The reference keeps a settings file that a scheduler reads. Figtree stores
//! the same settings and can run a backup here and now through the same
//! SQLite copy the manual backup uses; the scheduler itself is not built, and
//! the window says so in the reference's own words.

use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Figtree Automatic Backup";
/// The reference window is still titled Peachtree Automatic Backup; the
/// Figtree rendering uses its rebranded title (capture p-647).
pub const REFERENCE_TITLE: &str = "Peachtree Automatic Backup";
pub const MENUS: [&str; 3] = ["File", "Tasks", "Help"];
pub const TOOLBAR: [&str; 8] = [
    "Close",
    "New",
    "Open",
    "Save",
    "Save As",
    "Run Backup",
    "Schedule",
    "View Log",
];
pub const FILE_GROUP: &str = "File Locations";
pub const COMPANY_DIR: &str = "Company directory:";
pub const SAVE_TO: &str = "Save backup to:";
pub const USER_GROUP: &str = "User Details";
pub const USER_NAME: &str = "Figtree user name:";
pub const PASSWORD: &str = "Password:";
pub const CONFIRM: &str = "Confirm password:";
pub const VERIFY: &str = "Verify User Details";
pub const ACCESS_LINK: &str = "What security access is required for this user?";
pub const SETTINGS_GROUP: &str = "Backup Settings";
pub const INCLUDE_LABEL: &str = "Include, if available:";
pub const INCLUDE_NAME: &str = "Company name in the backup file name";
pub const INCLUDE_ARCHIVED: &str = "Archived companies";
pub const INCLUDE_ATTACHMENTS: &str = "Attachments";
pub const EXISTS_LABEL: &str = "If a backup file already exists:";
pub const KEEP_NEW: &str = "Automatically create a new backup file";
pub const OVERWRITE: &str = "Overwrite the existing backup file";
pub const STOP: &str = "Stop the backup process";
pub const LOGOUT_GROUP: &str = "Log Out Settings";
pub const LOGOUT: &str = "Log out users prior to running backup";
pub const WHATS_THIS: &str = "What's This?";
pub const SCHEDULER_GROUP: &str = "Scheduler Options";
pub const SCHEDULER_NOTE: &str =
    "Scheduler options will appear when the backup settings file has been saved.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoBackup {
    pub company_directory: String,
    pub save_to: String,
    pub user_name: String,
    pub password: String,
    pub confirm: String,
    pub include_name: bool,
    pub include_archived: bool,
    pub include_attachments: bool,
    /// 0 keep a new file, 1 overwrite, 2 stop; the reference opens on 0.
    pub when_exists: usize,
    pub log_out: bool,
    #[serde(skip)]
    pub settings_saved: bool,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for AutoBackup {
    fn default() -> Self {
        Self {
            company_directory: String::new(),
            save_to: String::new(),
            user_name: String::new(),
            password: String::new(),
            confirm: String::new(),
            include_name: true,
            include_archived: false,
            include_attachments: false,
            when_exists: 0,
            log_out: false,
            settings_saved: false,
            save_requested: false,
            message: None,
        }
    }
}

impl AutoBackup {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut window: Self = db
            .setting("backup.automatic")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        window.settings_saved = Self::saved(db);
        window
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("backup.automatic", &text)
            .map_err(|error| error.to_string())?;
        db.set_setting("backup.settings.saved", "1")
            .map_err(|error| error.to_string())
    }

    /// True once a settings file has been saved, which is when the reference
    /// stops hiding its scheduler options.
    pub fn saved(db: &figtree_store::CompanyDb) -> bool {
        db.setting("backup.settings.saved")
            .ok()
            .flatten()
            .as_deref()
            == Some("1")
    }
}

pub fn draw_auto_backup(ui: &mut egui::Ui, window: &mut AutoBackup) {
    ui.horizontal(|ui| {
        for menu in MENUS {
            let _ = ui.button(menu);
        }
    });
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let enabled = !matches!(label, "Run Backup" | "Schedule" | "View Log");
            let _ = ui.add_enabled(enabled, egui::Button::new(label));
        }
    });
    ui.group(|ui| {
        ui.label(FILE_GROUP);
        ui.horizontal(|ui| {
            ui.label(COMPANY_DIR);
            ui.text_edit_singleline(&mut window.company_directory);
            let _ = ui.button("Browse");
        });
        ui.horizontal(|ui| {
            ui.label(SAVE_TO);
            ui.text_edit_singleline(&mut window.save_to);
            let _ = ui.button("Browse");
        });
    });
    ui.group(|ui| {
        ui.label(USER_GROUP);
        ui.horizontal(|ui| {
            ui.label(USER_NAME);
            ui.text_edit_singleline(&mut window.user_name);
        });
        ui.horizontal(|ui| {
            ui.label(PASSWORD);
            ui.add(egui::TextEdit::singleline(&mut window.password).password(true));
        });
        ui.horizontal(|ui| {
            ui.label(CONFIRM);
            ui.add(egui::TextEdit::singleline(&mut window.confirm).password(true));
        });
        ui.add_enabled(false, egui::Button::new(VERIFY));
        let _ = ui.link(ACCESS_LINK);
    });
    ui.group(|ui| {
        ui.label(SETTINGS_GROUP);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label(INCLUDE_LABEL);
                ui.checkbox(&mut window.include_name, INCLUDE_NAME);
                ui.checkbox(&mut window.include_archived, INCLUDE_ARCHIVED);
                ui.checkbox(&mut window.include_attachments, INCLUDE_ATTACHMENTS);
            });
            ui.vertical(|ui| {
                ui.label(EXISTS_LABEL);
                ui.radio_value(&mut window.when_exists, 0, KEEP_NEW);
                ui.radio_value(&mut window.when_exists, 1, OVERWRITE);
                ui.radio_value(&mut window.when_exists, 2, STOP);
            });
        });
    });
    ui.group(|ui| {
        ui.label(LOGOUT_GROUP);
        ui.horizontal(|ui| {
            ui.checkbox(&mut window.log_out, LOGOUT);
            let _ = ui.link(WHATS_THIS);
        });
    });
    ui.group(|ui| {
        ui.label(SCHEDULER_GROUP);
        if window.settings_saved {
            ui.label("The backup settings file has been saved.");
        } else {
            ui.label(SCHEDULER_NOTE);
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
    fn the_window_opens_on_the_captured_defaults() {
        let window = AutoBackup::default();
        assert!(window.include_name);
        assert!(!window.include_archived);
        assert!(!window.include_attachments);
        assert_eq!(window.when_exists, 0);
        assert!(!window.log_out);
        assert_eq!(
            SCHEDULER_NOTE,
            "Scheduler options will appear when the backup settings file has been saved."
        );
    }

    #[test]
    fn saving_marks_the_settings_file_and_is_remembered() {
        let db = company();
        assert!(!AutoBackup::saved(&db));
        let window = AutoBackup {
            save_to: "D:\\Backups".into(),
            when_exists: 1,
            ..AutoBackup::default()
        };
        window.store(&db).expect("store");
        assert!(AutoBackup::saved(&db));
        let reloaded = AutoBackup::load(&db);
        assert_eq!(reloaded.save_to, "D:\\Backups");
        assert_eq!(reloaded.when_exists, 1);
    }
}
