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
    /// The open company's name, printed across the top (capture p-189).
    pub company: String,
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
            company: String::new(),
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
        self.dated_entry(|_| Ok(period)).map(|(entry, _)| entry)
    }

    pub(crate) fn dated_entry(
        &self,
        period_for: impl FnOnce(Date) -> Result<figtree_core::period::Period, String>,
    ) -> Result<(JournalEntry, Date), String> {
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
        let entry = JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: format!("{:02}/{:02}/{:02}", date.month, date.day, date.year % 100),
            period: period_for(date)?,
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
        };
        Ok((entry, date))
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
            let enabled = caption != "Attach";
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
    ui.separator();
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.small_button(">");
            let _ = ui.small_button("<");
            ui.label(egui::RichText::new("Payment").size(15.0));
        });
    });
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(430.0, 140.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.checkbox(&mut false, "Electronic payment");
                ui.horizontal(|ui| {
                    ui.add_space(60.0);
                    ui.strong(form.company.clone());
                });
                ui.horizontal(|ui| {
                    ui.label("Vendor ID:");
                    ui.add(egui::TextEdit::singleline(&mut form.vendor).desired_width(190.0));
                    let _ = ui.small_button("..");
                });
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut form.dollars).desired_width(90.0));
                        ui.label("$");
                        ui.label("Dollars");
                    });
                });
            },
        );
        ui.add_space(10.0);
        ui.allocate_ui_with_layout(
            egui::vec2(330.0, 140.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.horizontal(|ui| {
                    ui.label("Check number:");
                    ui.add(egui::TextEdit::singleline(&mut form.check_number).desired_width(110.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Date:");
                    ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label("Cash account:");
                    ui.add(
                        egui::TextEdit::singleline(&mut form.cash_account_number)
                            .desired_width(90.0),
                    );
                    let _ = ui.small_button("..");
                });
                ui.horizontal(|ui| {
                    ui.add_space(60.0);
                    ui.label(form.cash_account.clone());
                });
                ui.horizontal(|ui| {
                    ui.label("Cash account balance");
                    let _ = ui.add_enabled(
                        false,
                        egui::TextEdit::singleline(&mut "Uncalculated".to_string())
                            .desired_width(100.0),
                    );
                });
            },
        );
    });
    ui.separator();
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label("Pay to the\norder of");
        });
        ui.vertical(|ui| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(300.0);
                ui.vertical(|ui| {
                    egui::ComboBox::from_id_salt("check-mail-to")
                        .width(200.0)
                        .selected_text("Mail To")
                        .show_ui(ui, |ui| {
                            let _ = ui.selectable_label(true, "Mail To");
                        });
                    for (hint, field) in [
                        ("Name", &mut form.payee_name),
                        ("Address Line 1", &mut form.address1),
                        ("Address Line 2", &mut form.address2),
                    ] {
                        ui.add(
                            egui::TextEdit::singleline(field)
                                .hint_text(hint)
                                .desired_width(200.0),
                        );
                    }
                    ui.horizontal(|ui| {
                        for (hint, field, width) in [
                            ("City", &mut form.city, 90.0),
                            ("St", &mut form.state, 26.0),
                            ("Zip", &mut form.zip, 56.0),
                        ] {
                            ui.add(
                                egui::TextEdit::singleline(field)
                                    .hint_text(hint)
                                    .desired_width(width),
                            );
                        }
                    });
                    ui.add(
                        egui::TextEdit::singleline(&mut form.country)
                            .hint_text("Country")
                            .desired_width(200.0),
                    );
                });
            });
        });
        ui.vertical(|ui| {
            ui.add_space(90.0);
            ui.horizontal(|ui| {
                ui.label("Memo:");
                ui.add(egui::TextEdit::singleline(&mut form.memo).desired_width(190.0));
            });
        });
    });
    ui.horizontal(|ui| {
        ui.label("Expense account:");
        ui.add(egui::TextEdit::singleline(&mut form.expense_account).desired_width(110.0));
        let _ = ui.small_button("..");
        ui.label("Split");
        ui.add_space(30.0);
        ui.label("Description:");
        ui.add(egui::TextEdit::singleline(&mut form.description).desired_width(180.0));
        ui.add_space(20.0);
        ui.label("Job:");
        ui.add(egui::TextEdit::singleline(&mut form.job).desired_width(100.0));
        let _ = ui.small_button("..");
    });
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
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
