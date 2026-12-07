//! A one-off message window with Yes and No, as the reference shows them.
//!
//! The first use is Employee Defaults, which refuses to open until payroll is set
//! up and offers the wizard instead (capture p-285).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FollowUp {
    None,
    PayrollSetup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub text: String,
    pub follow_up: FollowUp,
    pub yes_requested: bool,
    pub no_requested: bool,
}

impl Notice {
    pub fn new(title: &str, text: &str, follow_up: FollowUp) -> Self {
        Self {
            title: title.to_string(),
            text: text.to_string(),
            follow_up,
            yes_requested: false,
            no_requested: false,
        }
    }

    /// The Employee Defaults refusal, word for word from capture p-285.
    pub fn payroll_not_set_up() -> Self {
        Self::new(
            "Figtree Accounting",
            "You cannot open the Employee Defaults screen because the Payroll Setup Wizard is not completed. Would you like to open the Payroll Setup Wizard now?",
            FollowUp::PayrollSetup,
        )
    }
}

impl Default for Notice {
    fn default() -> Self {
        Self::new("Figtree Accounting", "", FollowUp::None)
    }
}

pub fn draw_notice(ui: &mut egui::Ui, notice: &mut Notice) {
    ui.horizontal_top(|ui| {
        ui.label("!");
        ui.label(notice.text.clone());
    });
    ui.horizontal(|ui| {
        if ui.button("Yes").clicked() {
            notice.yes_requested = true;
        }
        if ui.button("No").clicked() {
            notice.no_requested = true;
        }
    });
}
