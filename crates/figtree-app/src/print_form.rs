//! Print Forms, the window a check's Print button opens (capture p-575): the
//! form group, the printer group and the six buttons down the right.

pub const TITLE: &str = "Print Forms: Disbursement Checks";

/// The form the fixture's printer setup selects, and the printer itself as the
/// capture shows them.
pub const DEFAULT_FORM: &str = "OCR Multi-PurP AP Continuous";
pub const DEFAULT_PRINTER_NAME: &str = "Figtree E-mail Writer v2";
pub const DEFAULT_PRINTER_TYPE: &str = "Amyuni Document Converter 2.51";
pub const DEFAULT_PRINTER_WHERE: &str = "COM1:";

/// What a print with no working printer answers (capture p-578).
pub const PRINTER_ERROR: &str = "Form printing canceled because of printer error.";

/// The job window's own title and words (capture p-576).
pub const JOB_TITLE: &str = "Print Job: Figtree Accounting";
pub const JOB_FIRST_LINE: &str = "Printing";
pub const JOB_PAGE: &str = "Page";
pub const JOB_PAGE_NUMBER: &str = "1";

/// The little window a print puts up while it runs (capture p-576).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PrintJob {
    pub cancel_requested: bool,
}

impl PrintJob {
    /// The three lines the job window carries.
    pub fn lines(&self) -> [&'static str; 3] {
        [JOB_FIRST_LINE, DEFAULT_FORM, JOB_PAGE]
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.label(JOB_FIRST_LINE);
        ui.label(DEFAULT_FORM);
        ui.horizontal(|ui| {
            ui.label(JOB_PAGE);
            ui.label(JOB_PAGE_NUMBER);
        });
        if ui.button("Cancel").clicked() {
            self.cancel_requested = true;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintForm {
    pub first_check_number: String,
    pub form: String,
    pub copies: String,
    pub replace_item_id: String,
    pub printer_name: String,
    pub printer_type: String,
    pub printer_where: String,
    pub comment: String,
    pub message: Option<String>,
    pub close_requested: bool,
    /// Print was pressed; the shell puts up the job window (capture p-576).
    pub print_requested: bool,
}

impl Default for PrintForm {
    fn default() -> Self {
        Self {
            first_check_number: String::new(),
            form: DEFAULT_FORM.to_string(),
            copies: "1".to_string(),
            replace_item_id: "<Do Not Replace>".to_string(),
            printer_name: DEFAULT_PRINTER_NAME.to_string(),
            printer_type: DEFAULT_PRINTER_TYPE.to_string(),
            printer_where: DEFAULT_PRINTER_WHERE.to_string(),
            comment: String::new(),
            message: None,
            close_requested: false,
            print_requested: false,
        }
    }
}

impl PrintForm {
    /// The buttons down the right, in the capture's order.
    pub const BUTTONS: [&'static str; 6] = [
        "Print",
        "Print Preview",
        "Print Sample",
        "Form Design",
        "Cancel",
        "Help",
    ];

    /// Print puts up the job window; cancelling that answers in the
    /// reference's words (captures p-576 and p-578).
    pub fn print(&mut self) {
        self.print_requested = true;
    }

    /// The job window was cancelled.
    pub fn cancel_job(&mut self) {
        self.print_requested = false;
        self.message = Some(PRINTER_ERROR.to_string());
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("print-form-head")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("First check number:");
                ui.text_edit_singleline(&mut self.first_check_number);
                ui.end_row();
                ui.label("Use this form:");
                ui.text_edit_singleline(&mut self.form);
                let _ = ui.button("Select Form");
                ui.end_row();
                ui.label("Number of copies:");
                ui.text_edit_singleline(&mut self.copies);
                ui.end_row();
                ui.label("Replace Item ID with:");
                ui.text_edit_singleline(&mut self.replace_item_id);
                ui.end_row();
            });
        ui.separator();
        for caption in Self::BUTTONS {
            let enabled = caption != "Form Design";
            if ui
                .add_enabled(enabled, egui::Button::new(caption))
                .clicked()
            {
                match caption {
                    "Print" => self.print(),
                    "Cancel" => self.close_requested = true,
                    _ => {}
                }
            }
        }
        ui.separator();
        egui::Grid::new("print-form-printer")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("Name:");
                ui.label(self.printer_name.clone());
                ui.end_row();
                ui.label("Type:");
                ui.label(self.printer_type.clone());
                ui.end_row();
                ui.label("Where:");
                ui.label(self.printer_where.clone());
                ui.end_row();
                ui.label("Comment:");
                ui.text_edit_singleline(&mut self.comment);
                ui.end_row();
            });
        let _ = ui.button("Printer Setup");
        if let Some(message) = &self.message {
            ui.separator();
            ui.label(message.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_starts_as_the_capture_shows_it() {
        let form = PrintForm::default();
        assert_eq!(form.first_check_number, "");
        assert_eq!(form.form, "OCR Multi-PurP AP Continuous");
        assert_eq!(form.copies, "1");
        assert_eq!(form.replace_item_id, "<Do Not Replace>");
        assert_eq!(form.printer_name, "Figtree E-mail Writer v2");
        assert_eq!(form.printer_where, "COM1:");
        assert_eq!(PrintForm::BUTTONS[0], "Print");
    }

    #[test]
    fn printing_puts_up_the_job_window_and_cancelling_it_says_so() {
        let mut form = PrintForm::default();
        form.print();
        assert!(form.print_requested);
        assert_eq!(form.message, None);
        form.cancel_job();
        assert!(!form.print_requested);
        assert_eq!(form.message.as_deref(), Some(PRINTER_ERROR));
        let job = PrintJob::default();
        assert_eq!(job.lines(), ["Printing", DEFAULT_FORM, "Page"]);
    }
}
