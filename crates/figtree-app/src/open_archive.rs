//! Open Archived Company (capture p-365).
//!
//! The reference lists the archives it knows about, and says so plainly when
//! there are none. Opening one read-only is still a gap; picking one here only
//! records the choice.

use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Open Archived Company";
pub const SELECT: &str = "Select an archive from the list.";
pub const OPEN: &str = "Open";
pub const COLUMNS: [&str; 3] = ["Archive Name", "Date Archived", "Directory"];
pub const EMPTY: &str = "<No archived companies found.>";
pub const BUTTONS: [&str; 3] = ["OK", "Close", "Help"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchivedRow {
    pub name: String,
    pub archived: String,
    pub directory: String,
}

#[derive(Debug, Clone, Default)]
pub struct OpenArchive {
    pub rows: Vec<ArchivedRow>,
    pub chosen: usize,
    pub close_requested: bool,
    pub ok_requested: bool,
}

impl OpenArchive {
    /// The archives this company folder holds: every `*.figtree` copy whose
    /// name is not the open company's own file.
    pub fn load(dir: &std::path::Path, current: &str) -> Self {
        let mut rows = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|text| text.to_str()) != Some("figtree") {
                    continue;
                }
                let name = path
                    .file_stem()
                    .and_then(|text| text.to_str())
                    .unwrap_or_default()
                    .to_string();
                if name == current {
                    continue;
                }
                rows.push(ArchivedRow {
                    name,
                    archived: String::new(),
                    directory: dir.display().to_string(),
                });
            }
        }
        rows.sort_by(|left, right| left.name.cmp(&right.name));
        Self {
            rows,
            chosen: 0,
            close_requested: false,
            ok_requested: false,
        }
    }

    /// The line the list shows when it has nothing to list.
    pub fn empty_message(&self) -> Option<&'static str> {
        if self.rows.is_empty() {
            Some(EMPTY)
        } else {
            None
        }
    }

    pub fn chosen_row(&self) -> Option<&ArchivedRow> {
        self.rows.get(self.chosen)
    }
}

pub fn draw_open_archive(ui: &mut egui::Ui, window: &mut OpenArchive) {
    ui.heading(TITLE);
    ui.label(SELECT);
    ui.horizontal(|ui| {
        let _ = ui.button(OPEN);
    });
    egui::Grid::new("open-archive-grid")
        .striped(true)
        .show(ui, |ui| {
            for column in COLUMNS {
                ui.strong(column);
            }
            ui.end_row();
            for (index, row) in window.rows.iter().enumerate() {
                let selected = index == window.chosen;
                if ui.selectable_label(selected, &row.name).clicked() {
                    window.chosen = index;
                }
                ui.label(&row.archived);
                ui.label(&row.directory);
                ui.end_row();
            }
        });
    if let Some(line) = window.empty_message() {
        ui.label(line);
    }
    ui.horizontal(|ui| {
        if ui.button(BUTTONS[0]).clicked() {
            window.ok_requested = true;
        }
        if ui.button(BUTTONS[1]).clicked() {
            window.close_requested = true;
        }
        let _ = ui.button(BUTTONS[2]);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_archive_list_says_so() {
        let window = OpenArchive::default();
        assert_eq!(window.empty_message(), Some(EMPTY));
        assert!(window.chosen_row().is_none());
    }
}
