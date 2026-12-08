//! Write Checks: one cheque, debited to an expense account and credited to cash.
//!
//! Field order and wording come from capture p-189. The cheque posts as an
//! ordinary balanced journal through the store, so it lands in the account
//! register and the cash disbursements journal like any other payment.

use figtree_core::arap::Date;
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckForm {
    pub vendor: String,
    pub check_number: String,
    pub date: String,
    pub dollars: String,
    pub cash_account: String,
    pub cash_account_number: String,
    pub payee_name: String,
    pub address1: String,
    pub address2: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub memo: String,
    pub expense_account: String,
    pub description: String,
    pub job: String,
    pub save_requested: bool,
    /// The toolbar's Print and Close (captures p-575 and p-576).
    pub print_requested: bool,
    pub close_requested: bool,
    /// The toolbar's List opens the Write Checks List (capture p-582) and its
    /// Journal the Accounting Behind the Screens window (p-584).
    pub list_requested: bool,
    pub journal_requested: bool,
    /// The toolbar's Recur opens Create Recurring Payments (capture p-583).
    pub recur_requested: bool,
    pub message: Option<String>,
}

impl CheckForm {
    pub fn new(cash_account_number: String, cash_account: String) -> Self {
        Self {
            vendor: String::new(),
            check_number: String::new(),
            date: Date::today().us_long(),
            dollars: String::new(),
            cash_account_number,
            cash_account,
            payee_name: String::new(),
            address1: String::new(),
            address2: String::new(),
            city: String::new(),
            state: String::new(),
            zip: String::new(),
            country: String::new(),
            memo: String::new(),
            expense_account: String::new(),
            description: String::new(),
            job: String::new(),
            save_requested: false,
            print_requested: false,
            close_requested: false,
            list_requested: false,
            journal_requested: false,
            recur_requested: false,
            message: None,
        }
    }

    pub fn amount(&self) -> Result<Cents, String> {
        if self.dollars.trim().is_empty() {
            return Err("You must enter a value in the Dollars field before continuing.".into());
        }
        let amount = Cents::from_str_amount(self.dollars.trim())
            .map_err(|_| "The amount is not a valid number.".to_string())?;
        if amount <= Cents::ZERO {
            return Err("The amount must be greater than zero.".into());
        }
        Ok(amount)
    }

    /// The journal a saved cheque posts, or the refusal that stops it.
    pub fn entry(&self, period: figtree_core::period::Period) -> Result<JournalEntry, String> {
        let amount = self.amount()?;
        if self.expense_account.trim().is_empty() {
            return Err(
                "You must enter a value in the Expense Account field before continuing."
                    .to_string(),
            );
        }
        if self.cash_account_number.trim().is_empty() {
            return Err("Please select a cash account to use for this transaction.".into());
        }
        let date = Date::parse(self.date.trim()).map_err(|_| "Invalid date".to_string())?;
        let payee = if self.payee_name.trim().is_empty() {
            self.vendor.trim().to_string()
        } else {
            self.payee_name.trim().to_string()
        };
        let description = if self.description.trim().is_empty() {
            self.memo.clone()
        } else {
            self.description.trim().to_string()
        };
        Ok(JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: format!("{:02}/{:02}/{:02}", date.month, date.day, date.year % 100),
            period,
            reference: self.check_number.trim().to_string(),
            description: if description.is_empty() {
                format!("Check {}", self.check_number.trim())
            } else {
                description
            },
            reversing: false,
            rows: vec![
                JournalRow::debit(self.expense_account.trim(), &payee, amount),
                JournalRow::credit(&self.cash_account_number, &payee, amount),
            ],
            posted: true,
        })
    }
}

/// The toolbar the reference's Write Checks window carries (capture p-575).
pub const TOOLBAR: [&str; 12] = [
    "Close", "New", "List", "Save", "Print", "Delete", "Recur", "Journal", "Event", "Reports",
    "Attach", "Help",
];

pub fn draw_write_check(ui: &mut egui::Ui, form: &mut CheckForm) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            let enabled = !matches!(caption, "Recur" | "Attach");
            if ui
                .add_enabled(enabled, egui::Button::new(caption))
                .clicked()
            {
                match caption {
                    "Close" => form.close_requested = true,
                    "Save" => form.save_requested = true,
                    "Print" => form.print_requested = true,
                    "List" => form.list_requested = true,
                    "Journal" => form.journal_requested = true,
                    "Recur" => form.recur_requested = true,
                    "New" => {
                        *form = CheckForm::new(
                            form.cash_account_number.clone(),
                            form.cash_account.clone(),
                        )
                    }
                    _ => {}
                }
            }
        }
    });
    egui::Grid::new("check-head").num_columns(2).show(ui, |ui| {
        ui.label("Check number");
        ui.text_edit_singleline(&mut form.check_number);
        ui.end_row();
        ui.label("Vendor ID");
        ui.text_edit_singleline(&mut form.vendor);
        ui.end_row();
        ui.label("Date");
        ui.text_edit_singleline(&mut form.date);
        ui.end_row();
        ui.label("Dollars $");
        ui.text_edit_singleline(&mut form.dollars);
        ui.end_row();
        ui.label("Cash account");
        ui.label(format!(
            "{} {}",
            form.cash_account_number, form.cash_account
        ));
        ui.end_row();
    });
    ui.group(|ui| {
        ui.label("Pay to the order of");
        for (label, field) in [
            ("Name", &mut form.payee_name),
            ("Address Line 1", &mut form.address1),
            ("Address Line 2", &mut form.address2),
            ("City", &mut form.city),
            ("State", &mut form.state),
            ("Zip", &mut form.zip),
            ("Country", &mut form.country),
        ] {
            ui.horizontal(|ui| {
                ui.label(label);
                ui.text_edit_singleline(field);
            });
        }
    });
    ui.horizontal(|ui| {
        ui.label("Memo");
        ui.text_edit_singleline(&mut form.memo);
    });
    egui::Grid::new("check-expense")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Expense account");
            ui.text_edit_singleline(&mut form.expense_account);
            ui.end_row();
            ui.label("Description");
            ui.text_edit_singleline(&mut form.description);
            ui.end_row();
            ui.label("Job");
            ui.text_edit_singleline(&mut form.job);
            ui.end_row();
        });
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        form.save_requested = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::period::Period;

    fn form() -> CheckForm {
        let mut form = CheckForm::new("1020".into(), "Checking Account".into());
        form.check_number = "1001".into();
        form.date = "12/20/26".into();
        form.dollars = "500.00".into();
        form.expense_account = "5000".into();
        form.payee_name = "Synthetic Vendor One".into();
        form
    }

    #[test]
    fn a_cheque_debits_the_expense_and_credits_cash() {
        let entry = form().entry(Period::new(2026, 12)).expect("entry");
        assert_eq!(entry.rows.len(), 2);
        assert_eq!(entry.rows[0].account, "5000");
        assert_eq!(
            entry.rows[0].debit,
            Cents::from_str_amount("500.00").unwrap()
        );
        assert_eq!(entry.rows[1].account, "1020");
        assert_eq!(
            entry.rows[1].credit,
            Cents::from_str_amount("500.00").unwrap()
        );
        assert_eq!(entry.reference, "1001");
        assert_eq!(entry.date, "12/20/26");
    }

    #[test]
    fn a_cheque_without_an_expense_account_is_refused() {
        let mut form = form();
        form.expense_account.clear();
        assert_eq!(
            form.entry(Period::new(2026, 12)),
            Err(
                "You must enter a value in the Expense Account field before continuing."
                    .to_string()
            )
        );
    }

    #[test]
    fn a_bad_date_and_a_zero_amount_are_refused() {
        let mut bad_date = form();
        bad_date.date = "not a date".into();
        assert_eq!(
            bad_date.entry(Period::new(2026, 12)),
            Err("Invalid date".to_string())
        );
        let mut zero = form();
        zero.dollars = "0.00".into();
        assert_eq!(
            zero.amount(),
            Err("The amount must be greater than zero.".to_string())
        );
    }
}
