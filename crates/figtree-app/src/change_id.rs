//! Change Customer ID (and its vendor sibling).
//!
//! The dialog shows the current ID greyed above the box for the new one, with
//! OK, Cancel and Help (capture p-263). Nothing else on the record changes: the
//! ID is what the reports print and what the operator types in every window.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeIdForm {
    /// "Customer" or "Vendor": the reference titles the dialog with the record's
    /// own kind.
    pub kind: String,
    pub current: String,
    pub new_id: String,
    pub error: Option<String>,
}

impl ChangeIdForm {
    pub fn new(kind: &str, current: &str) -> Self {
        Self {
            kind: kind.to_string(),
            current: current.to_string(),
            new_id: current.to_string(),
            error: None,
        }
    }

    pub fn title(&self) -> String {
        format!("Change {} ID", self.kind)
    }

    pub fn field_label(&self) -> String {
        format!("Enter New {} ID:", self.kind)
    }

    pub fn current_label(&self) -> String {
        format!("Current {} ID:", self.kind)
    }

    /// The reference refuses a blank ID; the same words guard a repeat.
    pub fn validate(&self) -> Result<(), String> {
        let new = self.new_id.trim();
        if new.is_empty() {
            return Err(format!(
                "You must enter a value in the {} field before continuing.",
                self.field_label().trim_end_matches(':')
            ));
        }
        if new.eq_ignore_ascii_case(self.current.trim()) {
            return Err(format!(
                "The {} ID {new} is the same as the current one.",
                self.kind
            ));
        }
        Ok(())
    }
}

pub fn draw_change_id(ui: &mut egui::Ui, form: &mut ChangeIdForm) {
    egui::Grid::new("change-id").num_columns(2).show(ui, |ui| {
        ui.label(form.current_label());
        ui.label(form.current.clone());
        ui.end_row();
        ui.label(form.field_label());
        ui.text_edit_singleline(&mut form.new_id);
        ui.end_row();
    });
    if let Some(message) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    let _ = ui.button("OK");
    let _ = ui.button("Cancel");
    let _ = ui.button("Help");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialog_names_the_record_kind_in_its_wording() {
        let form = ChangeIdForm::new("Customer", "SYN-C1");
        assert_eq!(form.title(), "Change Customer ID");
        assert_eq!(form.current_label(), "Current Customer ID:");
        assert_eq!(form.field_label(), "Enter New Customer ID:");
        assert_eq!(form.new_id, "SYN-C1");
        let vendor = ChangeIdForm::new("Vendor", "SYN-V1");
        assert_eq!(vendor.title(), "Change Vendor ID");
    }

    #[test]
    fn a_blank_or_unchanged_id_is_refused() {
        let mut form = ChangeIdForm::new("Customer", "SYN-C1");
        form.new_id = "  ".into();
        assert_eq!(
            form.validate(),
            Err(
                "You must enter a value in the Enter New Customer ID field before continuing."
                    .to_string()
            )
        );
        form.new_id = "syn-c1".into();
        assert!(form.validate().is_err());
        form.new_id = "SYN-C2".into();
        assert!(form.validate().is_ok());
    }
}
