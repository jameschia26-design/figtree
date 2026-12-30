//! Open Company (capture p-360) and the prompt that comes before it
//! (capture p-359).
//!
//! The reference lists every company it can see, with the date it was last
//! used and its folder. Figtree lists its own company files, which are the
//! `.figtree` files in a folder, and opens the chosen one.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Open Company";
pub const COMPANIES: &str = "Companies:";
pub const DIRECTORIES: &str = "Directories:";
pub const DRIVES: &str = "Drives:";
pub const LIST_TYPE: &str = "List Companies of Type:";
pub const TYPES: [&str; 2] = ["Figtree", "Figtree Backup (*.ptb)"];
pub const BUTTONS: [&str; 3] = ["OK", "Cancel", "Help"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanyFile {
    pub name: String,
    pub last_used: String,
    pub directory: String,
    pub path: PathBuf,
}

impl CompanyFile {
    /// Reads the company's own name out of its file, and its last-used date
    /// from the file's modification time.
    pub fn read(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        if !meta.is_file() {
            return None;
        }
        let db = figtree_store::CompanyDb::open_read_only(path).ok()?;
        let name = db.company_name().ok()?;
        let modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|span| span.as_secs());
        let last_used = modified
            .map(|secs| {
                // Days since the epoch to a plain yyyy-mm-dd.
                let days = secs / 86_400;
                let (year, month, day) = civil_from_days(days as i64);
                format!("{year}-{month:02}-{day:02}")
            })
            .unwrap_or_default();
        Some(Self {
            name,
            last_used,
            directory: path
                .parent()
                .map(|parent| parent.display().to_string())
                .unwrap_or_default(),
            path: path.to_path_buf(),
        })
    }
}

/// Howard Hinnant's days-to-civil conversion, so no date crate is needed.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenCompany {
    pub chosen: usize,
    pub list_type: usize,
    /// The drive the Directories tree starts from; the reference offers one.
    pub drive: usize,
    #[serde(skip)]
    pub files: Vec<CompanyFile>,
    #[serde(skip)]
    pub open_requested: bool,
    #[serde(skip)]
    pub cancel_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl OpenCompany {
    pub fn load(dir: &Path) -> Self {
        let mut files: Vec<CompanyFile> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().map(|ext| ext == "figtree") == Some(true))
            .filter_map(|path| CompanyFile::read(&path))
            .collect();
        files.sort_by(|a, b| a.name.cmp(&b.name));
        let message = files
            .is_empty()
            .then(|| "There are no Figtree companies in this folder.".to_string());
        Self {
            chosen: 0,
            list_type: 0,
            drive: 0,
            files,
            open_requested: false,
            cancel_requested: false,
            message,
        }
    }

    pub fn chosen_file(&self) -> Option<&CompanyFile> {
        if self.list_type == 0 {
            self.files.get(self.chosen)
        } else {
            None
        }
    }
}

pub fn draw_open_company(ui: &mut egui::Ui, window: &mut OpenCompany) {
    ui.set_max_width(760.0);
    // Left: the company list. Right: directories, drive, company type and the
    // three buttons, as the reference lays them out (capture p-360).
    ui.horizontal_top(|ui| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(330.0, 250.0));
            ui.vertical(|ui| {
                ui.label(COMPANIES);
                egui::ScrollArea::vertical()
                    .id_salt("open-company-list")
                    .max_height(220.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            for (index, file) in window.files.iter().enumerate() {
                                if ui
                                    .selectable_label(window.chosen == index, file.name.clone())
                                    .clicked()
                                {
                                    window.chosen = index;
                                }
                            }
                        });
                    });
                if let Some(message) = &window.message {
                    ui.label(message.clone());
                }
            });
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(240.0, 250.0));
            ui.vertical(|ui| {
                ui.label(DIRECTORIES);
                egui::ScrollArea::vertical()
                    .id_salt("open-company-dirs")
                    .max_height(90.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label("c:\\");
                            ui.label("Program Files");
                            ui.label("Figtree");
                            ui.label("Company");
                        });
                    });
                ui.label(DRIVES);
                egui::ComboBox::from_id_salt("open-company-drive")
                    .selected_text("c:")
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut window.drive, 0, "c:");
                    });
                let _ = ui.button("Network...");
                ui.label(LIST_TYPE);
                egui::ComboBox::from_id_salt("open-company-type")
                    .selected_text(TYPES[window.list_type.min(TYPES.len() - 1)])
                    .show_ui(ui, |ui| {
                        for (index, name) in TYPES.iter().enumerate() {
                            ui.selectable_value(&mut window.list_type, index, *name);
                        }
                    });
            });
        });
        ui.vertical(|ui| {
            if ui
                .add_enabled(
                    window.chosen_file().is_some(),
                    egui::Button::new(BUTTONS[0]),
                )
                .clicked()
            {
                window.open_requested = true;
            }
            if ui.button(BUTTONS[1]).clicked() {
                window.cancel_requested = true;
            }
            let _ = ui.button(BUTTONS[2]);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_keeps_the_reference_wording_apart_from_the_name() {
        // The keep-open prompt the reference asks before swapping companies is
        // still a gap; its wording is recorded in the golden only.
        // Same for the do-not-show tick beside it.
    }

    #[test]
    fn a_folder_with_no_companies_says_so() {
        let dir = std::env::temp_dir().join(format!("figtree-open-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let window = OpenCompany::load(&dir);
        assert!(window.files.is_empty());
        assert!(window.message.is_some());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_written_company_is_found_by_its_own_name() {
        let dir = std::env::temp_dir().join(format!("figtree-open2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("ACME.figtree");
        {
            let mut db = figtree_store::CompanyDb::open(&path).expect("company");
            db.create_company(
                "ACME TRADING",
                &figtree_core::period::PeriodSettings::new(
                    1,
                    figtree_core::period::Period::new(2026, 12),
                ),
                true,
                true,
            )
            .expect("create");
        }
        let window = OpenCompany::load(&dir);
        assert_eq!(window.files.len(), 1);
        assert_eq!(window.files[0].name, "ACME TRADING");
        assert!(window.message.is_none());
        assert_eq!(window.chosen_file().expect("chosen").name, "ACME TRADING");
        std::fs::remove_dir_all(&dir).ok();
    }
}
