//! A one-off message window with Yes and No, as the reference shows them.
//!
//! The first use is Employee Defaults, which refuses to open until payroll is set
//! up and offers the wizard instead (capture p-285).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FollowUp {
    None,
    PayrollSetup,
    /// The window index whose unsaved record is being asked about.
    Unsaved(usize),
    /// The budget window whose unsaved figures another budget would replace.
    UnsavedBudget(usize),
    /// The Payments or Receipts window whose typed transaction is unsaved
    /// (capture p-570).
    SettlementUnsaved(usize),
    /// Open Archived Company asked first whether the open company may close.
    OpenArchive,
    /// The tax service prompt's OK opens Payroll Entry (capture p-402).
    PayrollRun,
    /// Opening another company asked whether the open one should stay open.
    KeepOpen,
}

/// The question the reference asks before another company replaces this one
/// (capture p-367).
pub const KEEP_PROMPT: &str = "Do you want to keep %s open?";
/// The payroll tax service prompt (capture p-402), with the vendor's web
/// address and telephone numbers removed.
pub const TAX_SERVICE: &str = "Before processing payroll using the most current payroll formulas, you must enter your tax registration number on the tax service registration window. If you've already purchased this year's payroll tax solutions for Figtree, click on the Register button below to enter your tax registration number.\n\nTo obtain a Figtree tax registration number, contact your Figtree dealer.\n\nTo purchase one of this year's payroll tax solutions for Figtree, contact your Figtree dealer.\n\nTo manually create and maintain payroll formulas go to File/Payroll Formulas/User-Maintained.";

/// The Invalid ID dialog a Recur press raises when the vendor is unknown
/// (capture p-600).
/// The Serial Number refusal a transaction window shows when no serialized
/// line is selected (captures p-571 and p-610).
pub const SERIAL_REFUSAL: &str = "Please select a line that contains a Serialized Stock or Serialized Assembly item before selecting the Serial Number button.";

pub const INVALID_ID_TITLE: &str = "Invalid ID";
/// Print Forms refuses to print with no first check number (capture p-631).
pub const MISSING_CHECK_NUMBER: &str = "First check number is required.";
/// Broadcast refuses an invoice with no lines (capture p-629).
pub const BROADCAST_NEEDS_LINES: &str =
    "You must first enter line item information in order to broadcast an invoice.";
pub const INVALID_CUSTOMER_ID: &str =
    "The Customer ID [%s] does not exist.\n\nSelect Set Up to create this customer record.";
pub const INVALID_VENDOR_ID: &str =
    "The Vendor ID [%s] does not exist.\n\nSelect Set Up to create this vendor record.";

pub const DO_NOT_SHOW: &str = "Do not display this message again.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub text: String,
    pub follow_up: FollowUp,
    pub yes_requested: bool,
    pub no_requested: bool,
    pub ok_requested: bool,
    /// The retired-service dialog carries a "do not show again" tick and one OK
    /// button (capture p-325).
    pub retired: bool,
    pub do_not_show: bool,
    /// Some notices carry a single OK instead of Yes and No.
    pub ok_only: bool,
    /// The retired-service notice also carries a "do not show again" tick,
    /// except when it comes from a menu entry that is gone for good (p-334).
    pub show_tick: bool,
    /// An OK with a Cancel beside it, as the close-company question shows.
    pub cancel: bool,
    /// Yes, No and Cancel, as the keep-company-open question shows (p-367).
    pub three_way: bool,
    /// Yes, No and Cancel with no tick and no Help, as the Payments close
    /// question shows (capture p-574).
    pub yes_no_cancel: bool,
    /// The payroll tax service prompt with Register, OK, Cancel and Help
    /// (capture p-402).
    pub tax_service: bool,
    /// The Invalid ID dialog with Set Up, Cancel and Help (capture p-600).
    pub set_up: bool,
    /// An OK with a Help beside it, as the Serial Number refusal shows.
    pub ok_help: bool,
    pub cancel_requested: bool,
}

impl Notice {
    /// The captions the notice draws, in order (p-574).
    pub fn buttons(&self) -> Vec<String> {
        let text = |labels: &[&str]| labels.iter().map(|l| (*l).to_string()).collect();
        if self.tax_service {
            return text(&["Register", "OK", "Cancel", "Help"]);
        }
        if self.set_up {
            return text(&["Set Up", "Cancel", "Help"]);
        }
        if self.yes_no_cancel {
            return text(&["Yes", "No", "Cancel"]);
        }
        if self.ok_help {
            return text(&["OK", "Help"]);
        }
        if self.ok_only {
            return text(&["OK"]);
        }
        if self.three_way {
            return text(&["Yes", "No", "Cancel", "Help"]);
        }
        text(&["Yes", "No"])
    }

    pub fn new(title: &str, text: &str, follow_up: FollowUp) -> Self {
        Self {
            title: title.to_string(),
            text: text.to_string(),
            follow_up,
            yes_requested: false,
            no_requested: false,
            ok_requested: false,
            retired: false,
            do_not_show: false,
            ok_only: false,
            show_tick: true,
            cancel: false,
            three_way: false,
            yes_no_cancel: false,
            tax_service: false,
            set_up: false,
            ok_help: false,
            cancel_requested: false,
        }
    }

    /// The close-company question the archive picker asks first (File menu,
    /// "This will close the current company.").
    /// An OK alone, with the do-not-show tick and no Cancel.
    pub fn without_cancel(mut self) -> Self {
        self.cancel = false;
        self
    }

    pub fn with_buttons_ok_cancel(mut self) -> Self {
        self.ok_only = true;
        self.cancel = true;
        self.show_tick = true;
        self
    }

    /// Opening another company while one is open (capture p-367).
    pub fn keep_company_open(company: &str) -> Self {
        Self {
            three_way: true,
            ..Self::new(
                "Open Company",
                &KEEP_PROMPT.replacen("%s", company, 1),
                FollowUp::KeepOpen,
            )
        }
    }

    /// Closing a payment that was typed but not saved (captures p-570 and
    /// p-574): Yes, No and Cancel, no tick.
    pub fn settlement_unsaved(window: usize) -> Self {
        Self {
            yes_no_cancel: true,
            ..Self::new(
                "Figtree Accounting",
                "The transaction edited has been changed. Do you want to save it?",
                FollowUp::SettlementUnsaved(window),
            )
        }
    }

    /// Closing a record that was typed but not saved (capture p-340).
    pub fn unsaved_record(window: usize) -> Self {
        Self::new(
            "Figtree Accounting",
            "You have modified the current record and have not saved it. Do you want to save this record first?",
            FollowUp::Unsaved(window),
        )
    }

    /// Payroll Entry before the setup wizard has been run (capture p-326).
    pub fn payroll_not_set_up_run() -> Self {
        Self {
            ok_only: true,
            ..Self::new(
                "Figtree Accounting",
                "You cannot run payroll until you complete the Payroll Set Up Wizard. Click OK to continue setting up payroll.",
                FollowUp::PayrollSetup,
            )
        }
    }

    /// The payroll tax service prompt shown before Payroll Entry opens
    /// (capture p-402).
    /// Print Forms with no first check number (capture p-631).
    pub fn missing_check_number() -> Self {
        Self {
            ok_only: true,
            show_tick: false,
            ..Self::new("Missing Information", MISSING_CHECK_NUMBER, FollowUp::None)
        }
    }

    /// Broadcast with no line items (capture p-629).
    pub fn broadcast_needs_lines() -> Self {
        Self {
            ok_only: true,
            show_tick: false,
            ..Self::new("Figtree Accounting", BROADCAST_NEEDS_LINES, FollowUp::None)
        }
    }

    /// A transaction window's Serial No with no serialized line selected
    /// (captures p-571 and p-610).
    pub fn serial_number_refusal() -> Self {
        Self {
            ok_help: true,
            ..Self::new("Figtree Accounting", SERIAL_REFUSAL, FollowUp::None)
        }
    }

    /// The customer a sales window's Print or E-mail cannot find (captures
    /// p-627 and p-628).
    pub fn invalid_customer_id(id: &str) -> Self {
        Self {
            set_up: true,
            ..Self::new(
                INVALID_ID_TITLE,
                &INVALID_CUSTOMER_ID.replace("%s", id),
                FollowUp::None,
            )
        }
    }

    /// The vendor a purchase window's Recur cannot find (capture p-600).
    pub fn invalid_vendor_id(id: &str) -> Self {
        Self {
            set_up: true,
            ..Self::new(
                INVALID_ID_TITLE,
                &INVALID_VENDOR_ID.replace("%s", id),
                FollowUp::None,
            )
        }
    }

    pub fn tax_service_notice() -> Self {
        Self {
            tax_service: true,
            ..Self::new("Figtree Accounting", TAX_SERVICE, FollowUp::PayrollRun)
        }
    }

    /// The dialog the reference shows for a service it has retired (p-325,
    /// p-334). `tick` is false for entries that have no repeat warning.
    pub fn retired_service() -> Self {
        Self::retired_with_tick(true)
    }

    pub fn retired_service_plain() -> Self {
        Self::retired_with_tick(false)
    }

    fn retired_with_tick(tick: bool) -> Self {
        Self {
            retired: true,
            show_tick: tick,
            ..Self::new(
                "Figtree Accounting",
                "This service is no longer available with this version of Figtree. In order to use this service you must upgrade to the latest version of Figtree. For additional details, select the Services menu, then Obsolescence Information.",
                FollowUp::None,
            )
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
    if notice.retired {
        ui.checkbox(
            &mut notice.do_not_show,
            "Do not display this message again.",
        );
        if ui.button("OK").clicked() {
            notice.ok_requested = true;
        }
        return;
    }
    if notice.ok_help {
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                notice.ok_requested = true;
            }
            let _ = ui.button("Help");
        });
        return;
    }
    if notice.set_up {
        ui.horizontal(|ui| {
            let _ = ui.add_enabled(false, egui::Button::new("Set Up"));
            if ui.button("Cancel").clicked() {
                notice.cancel_requested = true;
            }
            let _ = ui.button("Help");
        });
        return;
    }
    if notice.tax_service {
        ui.horizontal(|ui| {
            let _ = ui.add_enabled(false, egui::Button::new("Register"));
            if ui.button("OK").clicked() {
                notice.ok_requested = true;
            }
            if ui.button("Cancel").clicked() {
                notice.no_requested = true;
            }
            let _ = ui.button("Help");
        });
        ui.checkbox(&mut notice.do_not_show, DO_NOT_SHOW);
        return;
    }
    if notice.three_way {
        ui.horizontal(|ui| {
            if ui.button("Yes").clicked() {
                notice.yes_requested = true;
            }
            if ui.button("No").clicked() {
                notice.no_requested = true;
            }
            if ui.button("Cancel").clicked() {
                notice.cancel_requested = true;
            }
            let _ = ui.button("Help");
        });
        ui.checkbox(&mut notice.do_not_show, DO_NOT_SHOW);
        return;
    }
    if notice.yes_no_cancel {
        ui.horizontal(|ui| {
            if ui.button("Yes").clicked() {
                notice.yes_requested = true;
            }
            if ui.button("No").clicked() {
                notice.no_requested = true;
            }
            if ui.button("Cancel").clicked() {
                notice.cancel_requested = true;
            }
        });
        return;
    }
    if notice.ok_only {
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                notice.ok_requested = true;
            }
            if notice.cancel && ui.button("Cancel").clicked() {
                notice.no_requested = true;
            }
        });
        if notice.cancel {
            ui.checkbox(
                &mut notice.do_not_show,
                "Do not display this message again.",
            );
        }
        return;
    }
    ui.horizontal(|ui| {
        if ui.button("Yes").clicked() {
            notice.yes_requested = true;
        }
        if ui.button("No").clicked() {
            notice.no_requested = true;
        }
    });
}
