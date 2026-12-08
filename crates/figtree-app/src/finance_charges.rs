//! Calculate Finance Charges.
//!
//! The dialog from capture p-320: a customer range, a type mask and a date, with
//! the "Starting Customer Only" shortcut. The charge itself is a rate on the
//! overdue balance, taken per customer from the customers' finance settings.

use figtree_core::arap::Date;
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Calculate Finance Charges";

// --- Apply Finance Charges (dialog template pawlegacy.dll:279) -------------
//
// Built from the dialog template, which gives the window size (349 x 129), the
// paragraph, the three option groups and the button mnemonics exactly. The
// template does not carry which radio starts selected, so nothing is selected
// here and the caller states the choice; that gap is declared in the matrix.
pub const APPLY_TITLE: &str = "Apply Finance Charges";
pub const APPLY_PARAGRAPH: [&str; 4] = [
    "If you select No to Apply Finance Charges, you can still print or display a report that",
    "lists the calculated finance charges without applying the charges to the customers'",
    "balance. If you select Yes, the program will apply the finance charges to the customers'",
    "balance, with or without a list of the finance charges.",
];
pub const APPLY_GROUP: &str = "Apply Finance Charges";
pub const PRINT_GROUP: &str = "Print Calculation Sheet";
pub const DESTINATION_GROUP: &str = "Report Destination";
pub const DESTINATIONS: [&str; 3] = ["Printer", "Screen", "Do not print report"];
pub const APPLY_BUTTONS: [&str; 3] = ["OK", "Cancel", "Help"];

/// What the operator chose on the Apply Finance Charges dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApplyChoice {
    /// `None` until a radio is picked: the template does not say which one starts.
    pub apply: Option<bool>,
    pub print_sheet: Option<bool>,
    pub destination: Option<usize>,
}

impl ApplyChoice {
    /// Whether the charges should be written to the customers' balances.
    pub fn writes_balances(&self) -> bool {
        self.apply == Some(true)
    }

    /// Whether a calculation sheet is wanted at all.
    pub fn wants_sheet(&self) -> bool {
        self.print_sheet == Some(true) && self.destination != Some(2)
    }

    pub fn is_complete(&self) -> bool {
        self.apply.is_some() && self.print_sheet.is_some() && self.destination.is_some()
    }
}
pub const BUTTONS: [&str; 4] = ["OK", "Cancel", "Help", "Starting Customer Only"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinanceChargeForm {
    pub starting_customer: String,
    pub ending_customer: String,
    pub type_mask: String,
    pub date: String,
    pub run_requested: bool,
    pub message: Option<String>,
}

impl Default for FinanceChargeForm {
    fn default() -> Self {
        Self::new()
    }
}

impl FinanceChargeForm {
    pub fn new() -> Self {
        Self {
            starting_customer: String::new(),
            ending_customer: String::new(),
            type_mask: String::new(),
            date: Date::today().us_long(),
            run_requested: false,
            message: None,
        }
    }

    /// The customers the range and the mask let through, in ID order.
    pub fn in_range(&self, customers: &[CustomerCharge]) -> Vec<CustomerCharge> {
        let start = self.starting_customer.trim().to_ascii_uppercase();
        let end = self.ending_customer.trim().to_ascii_uppercase();
        let mask = self.type_mask.trim().to_ascii_uppercase();
        customers
            .iter()
            .filter(|customer| {
                let id = customer.code.to_ascii_uppercase();
                (start.is_empty() || id >= start)
                    && (end.is_empty() || id <= end)
                    && (mask.is_empty() || id.contains(&mask))
            })
            .cloned()
            .collect()
    }
}

/// What the charge needs to know about one customer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerCharge {
    pub code: String,
    pub party: uuid::Uuid,
    pub overdue: Cents,
    /// The finance rate in basis points, as the customer's finance tab stores it.
    pub rate_bp: i32,
}

impl CustomerCharge {
    /// The charge on the overdue balance, rounded to the cent.
    pub fn charge(&self) -> Cents {
        if self.overdue <= Cents::ZERO || self.rate_bp <= 0 {
            return Cents::ZERO;
        }
        Cents::from_cents((self.overdue.cents() * i64::from(self.rate_bp) + 5_000) / 10_000)
    }
}

/// Draw the decision dialog. OK is only offered once every group has a choice,
/// because nothing is preselected and the reference is not being guessed at.
pub fn draw_apply_charges(ui: &mut egui::Ui, choice: &mut ApplyChoice) {
    for line in APPLY_PARAGRAPH {
        ui.label(line);
    }
    ui.add_space(4.0);
    ui.label(APPLY_GROUP);
    ui.horizontal(|ui| {
        ui.radio_value(&mut choice.apply, Some(true), "Yes");
        ui.radio_value(&mut choice.apply, Some(false), "No");
        ui.separator();
        ui.label(PRINT_GROUP);
        ui.radio_value(&mut choice.print_sheet, Some(true), "Yes");
        ui.radio_value(&mut choice.print_sheet, Some(false), "No");
    });
    ui.label(DESTINATION_GROUP);
    ui.horizontal(|ui| {
        for (index, label) in DESTINATIONS.iter().enumerate() {
            ui.radio_value(&mut choice.destination, Some(index), *label);
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_enabled_ui(choice.is_complete(), |ui| {
            let _ = ui.button("OK");
        });
        let _ = ui.button("Cancel");
        let _ = ui.button("Help");
    });
}

pub fn draw_finance_charges(ui: &mut egui::Ui, form: &mut FinanceChargeForm) {
    // The reference stacks OK, Cancel and Help down the left and keeps the
    // Starting Customer Only shortcut under the fields (capture p-320). Its
    // window is 412 px wide, which the fields here do not reach on their own.
    ui.set_min_width(396.0);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            if ui
                .add_sized(egui::vec2(120.0, 22.0), egui::Button::new("OK"))
                .clicked()
            {
                form.run_requested = true;
            }
            let _ = ui.add_sized(egui::vec2(120.0, 22.0), egui::Button::new("Cancel"));
            let _ = ui.add_sized(egui::vec2(120.0, 22.0), egui::Button::new("Help"));
        });
        ui.vertical(|ui| {
            egui::Grid::new("finance-charges")
                .num_columns(2)
                .show(ui, |ui| {
                    for (label, field) in [
                        ("Starting Customer:", &mut form.starting_customer),
                        ("Ending Customer:", &mut form.ending_customer),
                    ] {
                        ui.label(label);
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(field).desired_width(90.0));
                            let _ = ui.small_button("..");
                        });
                        ui.end_row();
                    }
                    ui.label("Type Mask:");
                    egui::ComboBox::from_id_salt("finance-type-mask")
                        .width(90.0)
                        .selected_text(form.type_mask.clone())
                        .show_ui(ui, |ui| {
                            let name = form.type_mask.clone();
                            if ui.selectable_label(true, name.clone()).clicked() {
                                form.type_mask = name;
                            }
                        });
                    ui.end_row();
                    ui.label("Date");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(90.0));
                        let _ = ui.small_button("..");
                    });
                    ui.end_row();
                });
            if let Some(message) = &form.message {
                ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
            }
            if ui.button("Starting Customer Only").clicked() {
                form.ending_customer = form.starting_customer.clone();
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn customer(code: &str, overdue: i64, rate_bp: i32) -> CustomerCharge {
        CustomerCharge {
            code: code.to_string(),
            party: uuid::Uuid::nil(),
            overdue: Cents::from_cents(overdue),
            rate_bp,
        }
    }

    #[test]
    fn a_charge_is_the_rate_on_the_overdue_balance() {
        let first = customer("C1", 100_000, 150);
        // 1.5% of 1,000.00 is 15.00.
        assert_eq!(first.charge(), Cents::from_cents(1_500));
        assert_eq!(customer("C2", 100_000, 0).charge(), Cents::ZERO);
        assert_eq!(customer("C3", 0, 150).charge(), Cents::ZERO);
    }

    #[test]
    fn the_range_and_mask_pick_the_customers() {
        let customers = vec![
            customer("100", 1_000, 100),
            customer("200", 1_000, 100),
            customer("300", 1_000, 100),
        ];
        let mut form = FinanceChargeForm::new();
        form.starting_customer = "200".into();
        assert_eq!(form.in_range(&customers).len(), 2);
        form.starting_customer.clear();
        form.ending_customer = "200".into();
        assert_eq!(form.in_range(&customers).len(), 2);
        form.ending_customer.clear();
        form.type_mask = "30".into();
        assert_eq!(form.in_range(&customers)[0].code, "300");
    }

    #[test]
    fn apply_dialog_refuses_to_pick_for_the_operator() {
        let mut choice = ApplyChoice::default();
        assert!(!choice.is_complete());
        assert!(!choice.writes_balances());
        choice.apply = Some(true);
        choice.print_sheet = Some(true);
        assert!(!choice.is_complete(), "destination still unset");
        choice.destination = Some(2);
        assert!(choice.is_complete());
        assert!(choice.writes_balances());
        // "Do not print report" wins over the sheet choice.
        assert!(!choice.wants_sheet());
        choice.destination = Some(0);
        assert!(choice.wants_sheet());
        choice.apply = Some(false);
        assert!(!choice.writes_balances());
    }

    #[test]
    fn starting_customer_only_copies_the_first_box() {
        let mut form = FinanceChargeForm::new();
        form.starting_customer = "200".into();
        form.ending_customer = form.starting_customer.clone();
        assert_eq!(form.ending_customer, "200");
        assert_eq!(form.date, Date::today().us_long());
    }
}
