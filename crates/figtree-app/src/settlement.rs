//! Receipts and Payments: the two windows that settle a customer or a vendor.
//!
//! Wording and field order come from captures p-258 (Receipts) and p-155
//! (Payments). The window shows the party's open documents; money is applied to
//! the oldest first, exactly as the store's `post_settlement` does.

use figtree_core::arap::Date;
use figtree_core::money::Cents;
use figtree_store::subledger::{DocumentKind, Settlement};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Kind {
    Receipt,
    Payment,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Receipt => "Receipts",
            Self::Payment => "Payments",
        }
    }

    pub fn party_label(self) -> &'static str {
        match self {
            Self::Receipt => "Customer ID",
            Self::Payment => "Vendor ID",
        }
    }

    pub fn settlement(self) -> Settlement {
        match self {
            Self::Receipt => Settlement::Receipt,
            Self::Payment => Settlement::Payment,
        }
    }

    pub fn document_kind(self) -> DocumentKind {
        match self {
            Self::Receipt => DocumentKind::Invoice,
            Self::Payment => DocumentKind::Bill,
        }
    }
}

/// One open document the window lists while the money is being applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenDocument {
    pub number: String,
    pub date: String,
    pub due: String,
    pub outstanding: Cents,
}

#[derive(Debug, Clone)]
pub struct SettlementForm {
    pub kind: Kind,
    pub party: String,
    pub reference: String,
    pub date: String,
    pub amount: String,
    /// The cash account description the window shows, and its account number.
    pub cash_account: String,
    pub cash_account_number: String,
    pub open: Vec<OpenDocument>,
    pub error: Option<String>,
    pub save_requested: bool,
    pub cancel_requested: bool,
}

impl SettlementForm {
    pub fn new(kind: Kind, cash_account: String) -> Self {
        Self {
            kind,
            party: String::new(),
            reference: String::new(),
            date: Date::today().us_long(),
            amount: String::new(),
            cash_account_number: String::new(),
            cash_account,
            open: Vec::new(),
            error: None,
            save_requested: false,
            cancel_requested: false,
        }
    }

    /// The amount as money, or a refusal in the reference's own words.
    pub fn parsed_amount(&self) -> Result<Cents, String> {
        if self.amount.trim().is_empty() {
            return Err("You must enter a value in the Amount field before continuing.".into());
        }
        let amount = Cents::from_str_amount(self.amount.trim())
            .map_err(|_| "The amount is not a valid number.".to_string())?;
        if amount <= Cents::ZERO {
            return Err("The amount must be greater than zero.".into());
        }
        Ok(amount)
    }

    /// What `post_settlement` will apply, oldest first, for the window to show.
    pub fn preview(&self, amount: Cents) -> Vec<(String, Cents)> {
        let mut left = amount;
        let mut out = Vec::new();
        for document in &self.open {
            if left <= Cents::ZERO {
                break;
            }
            let take = left.min(document.outstanding);
            out.push((document.number.clone(), take));
            left -= take;
        }
        out
    }
}

pub fn draw_settlement(ui: &mut egui::Ui, form: &mut SettlementForm) {
    egui::Grid::new("settlement-head")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label(form.kind.party_label());
            ui.text_edit_singleline(&mut form.party);
            ui.end_row();
            ui.label("Reference");
            ui.text_edit_singleline(&mut form.reference);
            ui.end_row();
            ui.label("Date");
            ui.text_edit_singleline(&mut form.date);
            ui.end_row();
            ui.label("Amount");
            ui.text_edit_singleline(&mut form.amount);
            ui.end_row();
            ui.label("Cash account");
            ui.label(form.cash_account.clone());
            ui.end_row();
        });
    ui.separator();
    ui.label("Apply to Invoices");
    egui::Grid::new("settlement-open")
        .num_columns(4)
        .show(ui, |ui| {
            for heading in ["Invoice", "Date", "Date Due", "Amount Due"] {
                ui.strong(heading);
            }
            ui.end_row();
            for document in &form.open {
                ui.label(document.number.clone());
                ui.label(document.date.clone());
                ui.label(document.due.clone());
                ui.label(document.outstanding.display());
                ui.end_row();
            }
        });
    if let Some(error) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), error);
    }
    ui.horizontal(|ui| {
        if ui.button("Save").clicked() {
            form.save_requested = true;
        }
        if ui.button("Close").clicked() {
            form.cancel_requested = true;
        }
    });
}

/// The "Select a Cash Account" prompt the reference raises before Receipts and
/// Payments (capture p-255).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashPrompt {
    pub kind: Kind,
    pub accounts: Vec<(String, String)>,
    pub chosen: usize,
    pub ok_requested: bool,
    pub cancel_requested: bool,
    /// Payroll Entry asks the same question before it opens (capture p-403).
    pub payroll: bool,
}

impl CashPrompt {
    pub fn new(kind: Kind, accounts: Vec<(String, String)>) -> Self {
        Self {
            kind,
            accounts,
            chosen: 0,
            ok_requested: false,
            cancel_requested: false,
            payroll: false,
        }
    }

    /// The prompt Payroll Entry raises (capture p-403).
    pub fn for_payroll(accounts: Vec<(String, String)>) -> Self {
        Self {
            payroll: true,
            ..Self::new(Kind::Receipt, accounts)
        }
    }

    pub fn selected(&self) -> Option<&(String, String)> {
        self.accounts.get(self.chosen)
    }

    /// The reference's own sentence, word for word.
    pub fn instruction() -> &'static str {
        "Please select a cash account to use for this transaction."
    }
}

pub fn draw_cash_prompt(ui: &mut egui::Ui, prompt: &mut CashPrompt) {
    ui.label(CashPrompt::instruction());
    let names: Vec<String> = prompt
        .accounts
        .iter()
        .map(|(_, description)| description.clone())
        .collect();
    let current = prompt
        .accounts
        .get(prompt.chosen)
        .map(|(_, description)| description.clone())
        .unwrap_or_default();
    egui::ComboBox::from_id_salt("cash-account")
        .selected_text(current)
        .show_ui(ui, |ui| {
            for (index, name) in names.iter().enumerate() {
                if ui
                    .selectable_label(prompt.chosen == index, name.as_str())
                    .clicked()
                {
                    prompt.chosen = index;
                }
            }
        });
    ui.horizontal(|ui| {
        if ui.button("OK").clicked() {
            prompt.ok_requested = true;
        }
        if ui.button("Cancel").clicked() {
            prompt.cancel_requested = true;
        }
        if ui.button("Help").clicked() {
            // The reference opens its help file; ours has none to open.
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> SettlementForm {
        let mut form = SettlementForm::new(Kind::Receipt, "Checking Account".into());
        form.amount = "1,000.00".into();
        form.open = vec![
            OpenDocument {
                number: "INV-1".into(),
                date: "12/6/26".into(),
                due: "1/5/27".into(),
                outstanding: Cents::from_cents(100_000),
            },
            OpenDocument {
                number: "INV-2".into(),
                date: "12/8/26".into(),
                due: "1/7/27".into(),
                outstanding: Cents::from_cents(100_000),
            },
        ];
        form
    }

    #[test]
    fn a_receipt_applies_the_oldest_invoice_first() {
        let form = form();
        let applied = form.preview(Cents::from_cents(120_000));
        assert_eq!(applied.len(), 2);
        assert_eq!(applied[0].0, "INV-1");
        assert_eq!(applied[0].1, Cents::from_cents(100_000));
        assert_eq!(applied[1].1, Cents::from_cents(20_000));
    }

    #[test]
    fn an_empty_amount_is_refused_in_the_reference_wording() {
        let mut form = form();
        form.amount.clear();
        assert_eq!(
            form.parsed_amount(),
            Err("You must enter a value in the Amount field before continuing.".into())
        );
    }

    #[test]
    fn the_cash_prompt_words_match_the_reference() {
        let prompt = CashPrompt::new(
            Kind::Receipt,
            vec![
                ("1010".into(), "Cash on Hand".into()),
                ("1020".into(), "Checking Account".into()),
            ],
        );
        assert_eq!(
            CashPrompt::instruction(),
            "Please select a cash account to use for this transaction."
        );
        assert_eq!(prompt.selected().map(|(n, _)| n.as_str()), Some("1010"));
    }

    #[test]
    fn the_two_windows_label_the_party_differently() {
        assert_eq!(Kind::Receipt.party_label(), "Customer ID");
        assert_eq!(Kind::Payment.party_label(), "Vendor ID");
        assert_eq!(Kind::Receipt.title(), "Receipts");
        assert_eq!(Kind::Payment.title(), "Payments");
    }
}
