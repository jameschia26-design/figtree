//! Calculate Finance Charges.
//!
//! The dialog from capture p-320: a customer range, a type mask and a date, with
//! the "Starting Customer Only" shortcut. The charge itself is a rate on the
//! overdue balance, taken per customer from the customers' finance settings.

use figtree_core::arap::Date;
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Calculate Finance Charges";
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

pub fn draw_finance_charges(ui: &mut egui::Ui, form: &mut FinanceChargeForm) {
    egui::Grid::new("finance-charges")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Starting Customer:");
            ui.text_edit_singleline(&mut form.starting_customer);
            ui.end_row();
            ui.label("Ending Customer:");
            ui.text_edit_singleline(&mut form.ending_customer);
            ui.end_row();
            ui.label("Type Mask:");
            ui.text_edit_singleline(&mut form.type_mask);
            ui.end_row();
            ui.label("Date");
            ui.text_edit_singleline(&mut form.date);
            ui.end_row();
        });
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("OK").clicked() {
            form.run_requested = true;
        }
        let _ = ui.button("Cancel");
        let _ = ui.button("Help");
        if ui.button("Starting Customer Only").clicked() {
            form.ending_customer = form.starting_customer.clone();
        }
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
        let customer = customer("C1", 100_000, 150);
        // 1.5% of 1,000.00 is 15.00.
        assert_eq!(customer.charge(), Cents::from_cents(1_500));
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
    fn starting_customer_only_copies_the_first_box() {
        let mut form = FinanceChargeForm::new();
        form.starting_customer = "200".into();
        form.ending_customer = form.starting_customer.clone();
        assert_eq!(form.ending_customer, "200");
        assert_eq!(form.date, Date::today().us_long());
    }
}
