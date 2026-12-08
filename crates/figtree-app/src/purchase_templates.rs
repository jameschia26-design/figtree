//! Maintain Purchase Templates, the window Layout > Customize Purchase Layout
//! opens (capture p-613): a template name and description, the
//! Add/Remove Fields & Columns tick, and the two field lists with their ticks.

pub const TITLE: &str = "Maintain Purchase Templates";
pub const ADD_REMOVE: &str = "Add/Remove Fields & Columns";
pub const REQUIRED_NOTE: &str = "* = required";
pub const DEFAULT_TEMPLATE: &str = "Custom Purchase";
pub const DEFAULT_DESCRIPTION: &str = "Purchases Standard Template";

/// The Individual Fields list in the order the capture shows it. The pair is
/// (name, ticked).
pub const FIELDS: [(&str, bool); 14] = [
    ("A/P Account*", true),
    ("Amount Paid at Purchase*", true),
    ("Customer ID", false),
    ("Customer Invoice No.", false),
    ("Customer Sales Order No.", false),
    ("Date", false),
    ("Invoice No.*", false),
    ("Invoice Total*", false),
    ("Net Due*", false),
    ("Other Payments & Credits*", false),
    ("Remit To Address", false),
    ("Ship To Address", false),
    ("Ship Via", false),
    ("Terms", false),
];

/// The Columns list; every column starts ticked (capture p-613).
pub const COLUMNS: [&str; 9] = [
    "Amount for Line Item*",
    "Description*",
    "GL Account*",
    "Item ID",
    "Job ID",
    "Quantity Ordered",
    "Quantity Received",
    "Quantity Remaining",
    "Unit Price",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseTemplates {
    pub template_name: String,
    pub description: String,
    pub add_remove: bool,
    pub fields: Vec<(String, bool)>,
    pub columns: Vec<(String, bool)>,
    pub close_requested: bool,
    pub save_requested: bool,
}

impl Default for PurchaseTemplates {
    fn default() -> Self {
        Self {
            template_name: DEFAULT_TEMPLATE.to_string(),
            description: DEFAULT_DESCRIPTION.to_string(),
            // The capture shows the tick set.
            add_remove: true,
            fields: FIELDS
                .iter()
                .map(|(name, ticked)| ((*name).to_string(), *ticked))
                .collect(),
            columns: COLUMNS
                .iter()
                .map(|name| ((*name).to_string(), true))
                .collect(),
            close_requested: false,
            save_requested: false,
        }
    }
}

impl PurchaseTemplates {
    /// The columns a save keeps, which the table reads back as its layout.
    pub fn chosen_columns(&self) -> Vec<String> {
        self.columns
            .iter()
            .filter(|(_, ticked)| *ticked)
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Close").clicked() {
                self.close_requested = true;
            }
            if ui.button("Save").clicked() {
                self.save_requested = true;
            }
            let _ = ui.button("Delete");
            let _ = ui.button("New");
            let _ = ui.button("Help");
        });
        ui.horizontal(|ui| {
            ui.label("*Template name:");
            egui::ComboBox::from_id_salt("purchase-template")
                .selected_text(self.template_name.clone())
                .show_ui(ui, |ui| {
                    let name = self.template_name.clone();
                    ui.selectable_value(&mut self.template_name, name.clone(), name);
                });
            ui.label("Description:");
            ui.add(egui::TextEdit::singleline(&mut self.description).desired_width(180.0));
        });
        ui.heading("Purchase Templates");
        ui.checkbox(&mut self.add_remove, ADD_REMOVE);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label("Individual Fields");
                egui::ScrollArea::vertical()
                    .id_salt("purchase-fields")
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for (name, ticked) in &mut self.fields {
                            ui.checkbox(ticked, name.clone());
                        }
                    });
            });
            ui.vertical(|ui| {
                ui.label("Columns");
                for (name, ticked) in &mut self.columns {
                    ui.checkbox(ticked, name.clone());
                }
            });
        });
        ui.label(REQUIRED_NOTE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_on_the_captured_template() {
        let window = PurchaseTemplates::default();
        assert_eq!(window.template_name, "Custom Purchase");
        assert_eq!(window.description, "Purchases Standard Template");
        assert!(window.add_remove);
        assert_eq!(window.fields.len(), 14);
        assert_eq!(window.fields[0], ("A/P Account*".to_string(), true));
        assert_eq!(
            window.fields[1],
            ("Amount Paid at Purchase*".to_string(), true)
        );
        assert!(!window.fields[2].1);
    }

    #[test]
    fn every_column_starts_ticked() {
        let window = PurchaseTemplates::default();
        assert_eq!(window.columns.len(), 9);
        assert!(window.columns.iter().all(|(_, ticked)| *ticked));
        assert_eq!(window.chosen_columns().len(), 9);
    }

    #[test]
    fn the_required_columns_are_marked() {
        let required: Vec<&str> = COLUMNS
            .iter()
            .copied()
            .filter(|name| name.ends_with('*'))
            .collect();
        assert_eq!(
            required,
            ["Amount for Line Item*", "Description*", "GL Account*"]
        );
    }
}
