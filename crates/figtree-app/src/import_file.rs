//! The window behind Select Import/Export's Import button.
//!
//! The reference opens the system file picker at this point; Figtree asks for
//! the file in its own small window instead. That difference is declared in the
//! golden, and the window itself is help-derived.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportFile {
    pub template: String,
    pub path: String,
    pub message: Option<String>,
    pub import_requested: bool,
    pub imported: usize,
}

impl ImportFile {
    pub fn title(&self) -> String {
        format!("Import {}", self.template)
    }
}

pub fn draw_import_file(ui: &mut egui::Ui, window: &mut ImportFile) {
    ui.heading(window.title());
    ui.horizontal(|ui| {
        ui.label("File name:");
        ui.text_edit_singleline(&mut window.path);
    });
    if let Some(message) = &window.message {
        ui.label(message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("Import").clicked() {
            window.import_requested = true;
        }
        let _ = ui.button("Cancel");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_names_the_template() {
        let window = ImportFile {
            template: "Chart of Accounts".to_string(),
            ..Default::default()
        };
        assert_eq!(window.title(), "Import Chart of Accounts");
    }
}
