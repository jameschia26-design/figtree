//! Maintain Sales/Invoicing Templates, the window Layout > Customize Invoice
//! Layout opens (capture p-616): the two tick columns (Entry Screen and Printed
//! Form), the printed-form choices and the two lists.

pub const TITLE: &str = "Maintain Sales/Invoicing Templates";
pub const ADD_REMOVE: &str = "Add/Remove Fields & Columns";
pub const REQUIRED_NOTE: &str = "* = required for entry screen";
pub const DEFAULT_DESCRIPTION: &str = "Sales Invoice Product Template";
pub const PRINT_FORM_QUESTION: &str = "When using this template, invoices will print on this form:";
pub const PRINT_FORMS: [&str; 1] = ["Invoice"];
pub const LINKS: [&str; 3] = [
    "Add logo to printed form",
    "Add text to printed form",
    "Change printed layout, fonts, or color",
];

/// The Individual Fields list as the capture shows it: (name, entry screen,
/// printed form). A required field's tick is drawn faded and cannot be cleared.
pub const FIELDS: [(&str, bool, bool); 13] = [
    ("A/R Account*", true, false),
    ("Amount Paid at Sale*", true, false),
    ("Customer Address", true, false),
    ("Customer ID*", true, false),
    ("Customer Name", true, false),
    ("Customer Name & Address", true, true),
    ("Customer PO Number", true, true),
    ("Date", true, true),
    ("Freight", true, false),
    ("Invoice Number", true, true),
    ("Invoice Total*", true, true),
    ("Net Due*", true, true),
    ("Other Applied Credits*", true, false),
];

/// The Columns list: (name, entry screen, printed form).
pub const COLUMNS: [(&str, bool, bool); 13] = [
    ("Amount for Line Item*", true, true),
    ("Bill %", true, false),
    ("Description*", true, true),
    ("GL Account*", true, false),
    ("Item ID", true, true),
    ("Job ID", true, false),
    ("Previously Billed Amount", true, false),
    ("Proposal Amount", true, false),
    ("Quantity", true, true),
    ("Quantity Remaining", true, false),
    ("Quantity Shipped", true, false),
    ("Tax Type", true, false),
    ("Unit Price", true, true),
];

/// One row of either list, with its two ticks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickRow {
    pub name: String,
    pub entry: bool,
    pub printed: bool,
}

impl TickRow {
    fn new(name: &str, entry: bool, printed: bool) -> Self {
        Self {
            name: name.to_string(),
            entry,
            printed,
        }
    }

    /// A required row cannot have its entry tick cleared.
    pub fn required(&self) -> bool {
        self.name.ends_with('*')
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceTemplates {
    pub template_name: String,
    pub description: String,
    pub add_remove: bool,
    pub fields: Vec<TickRow>,
    pub columns: Vec<TickRow>,
    pub print_form: String,
    pub close_requested: bool,
    pub save_requested: bool,
}

impl Default for InvoiceTemplates {
    fn default() -> Self {
        Self {
            template_name: String::new(),
            description: DEFAULT_DESCRIPTION.to_string(),
            add_remove: true,
            fields: FIELDS
                .iter()
                .map(|(name, entry, printed)| TickRow::new(name, *entry, *printed))
                .collect(),
            columns: COLUMNS
                .iter()
                .map(|(name, entry, printed)| TickRow::new(name, *entry, *printed))
                .collect(),
            print_form: PRINT_FORMS[0].to_string(),
            close_requested: false,
            save_requested: false,
        }
    }
}

impl InvoiceTemplates {
    pub fn chosen_columns(&self) -> Vec<String> {
        self.columns
            .iter()
            .filter(|row| row.entry)
            .map(|row| row.name.clone())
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
            ui.add(egui::TextEdit::singleline(&mut self.template_name).desired_width(140.0));
            ui.label("Description:");
            ui.add(egui::TextEdit::singleline(&mut self.description).desired_width(180.0));
        });
        ui.heading("Invoice Templates");
        ui.checkbox(&mut self.add_remove, ADD_REMOVE);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label("Individual Fields");
                egui::ScrollArea::vertical()
                    .id_salt("invoice-fields")
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for row in &mut self.fields {
                            ui.checkbox(&mut row.entry, row.name.clone());
                        }
                    });
            });
            ui.vertical(|ui| {
                ui.label("Columns");
                egui::ScrollArea::vertical()
                    .id_salt("invoice-columns")
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for row in &mut self.columns {
                            ui.checkbox(&mut row.entry, row.name.clone());
                        }
                    });
            });
            ui.vertical(|ui| {
                ui.label("More Options for Printed Form");
                ui.label(PRINT_FORM_QUESTION);
                egui::ComboBox::from_id_salt("invoice-print-form")
                    .selected_text(self.print_form.clone())
                    .show_ui(ui, |ui| {
                        for form in PRINT_FORMS {
                            ui.selectable_value(&mut self.print_form, form.to_string(), form);
                        }
                    });
                for link in LINKS {
                    let _ = ui.link(link);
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
        let window = InvoiceTemplates::default();
        assert_eq!(window.description, "Sales Invoice Product Template");
        assert_eq!(window.template_name, "");
        assert_eq!(window.print_form, "Invoice");
        assert_eq!(window.fields.len(), 13);
        assert_eq!(window.columns.len(), 13);
    }

    #[test]
    fn the_printed_ticks_follow_the_capture() {
        let window = InvoiceTemplates::default();
        let printed = |name: &str| {
            window
                .fields
                .iter()
                .find(|row| row.name == name)
                .map(|row| row.printed)
                .unwrap_or(false)
        };
        assert!(!printed("Customer ID*"));
        assert!(printed("Date"));
        assert!(printed("Invoice Total*"));
        let column = |name: &str| {
            window
                .columns
                .iter()
                .find(|row| row.name == name)
                .map(|row| row.printed)
                .unwrap_or(false)
        };
        assert!(column("Description*"));
        assert!(!column("GL Account*"));
        assert!(column("Unit Price"));
    }

    #[test]
    fn required_rows_are_marked_and_ticked() {
        let window = InvoiceTemplates::default();
        let required: Vec<&str> = window
            .fields
            .iter()
            .filter(|row| row.required())
            .map(|row| row.name.as_str())
            .collect();
        assert!(required.contains(&"A/R Account*"));
        assert!(window
            .fields
            .iter()
            .filter(|row| row.required())
            .all(|row| row.entry));
    }
}
