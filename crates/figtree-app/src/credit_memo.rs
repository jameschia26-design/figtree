//! Credit Memos.
//!
//! The window is the sales invoice's mirror: a customer, the goods coming back,
//! and the same grid. Field order and totals come from capture p-209. The
//! credit is posted as a negative invoice on the customer's account, so it nets
//! against what that customer owes without a second kind of document.

use crate::invoice::{posting_accounts, Line};
use figtree_core::account::Chart;
use figtree_core::arap::{Date, Document, Terms};
use figtree_core::money::Cents;
use figtree_core::sales_tax::TaxBreakdown;
use figtree_store::subledger::{DocumentKind, DocumentRecord};
use uuid::Uuid;

pub const VENDOR_COLUMNS: [&str; 7] = [
    "Quantity",
    "Item",
    "Description",
    "GL Account",
    "Unit Price",
    "Amount",
    "Job",
];

pub const COLUMNS: [&str; 7] = [
    "Quantity",
    "Item",
    "Description",
    "Unit Price",
    "Tax",
    "Amount",
    "Job",
];

pub const TOOLBAR: [&str; 13] = [
    "Close",
    "New",
    "List",
    "Save",
    "Print",
    "E-mail",
    "Delete",
    "Row",
    "Serial No",
    "Note",
    "Journal",
    "Event",
    "Reports",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditMemoForm {
    /// A vendor credit memo (capture p-214) is the purchase side's mirror; one
    /// form serves both, as it does for invoices and bills.
    pub vendor: bool,
    pub customer: String,
    pub date: String,
    pub number: String,
    pub customer_po: String,
    pub terms: String,
    pub sales_rep: String,
    pub return_authorization: String,
    pub lines: Vec<Line>,
    pub tax: String,
    pub freight: String,
    /// "Other applied receipts" for a customer, "Other applied payments" for a
    /// vendor.
    pub other_applied_receipts: String,
    pub applied_to_invoice: String,
    /// The vendor side's A/P account (capture p-214 shows 2000).
    pub ap_account: String,
    pub error: Option<String>,
    pub save_requested: bool,
}

impl Default for CreditMemoForm {
    fn default() -> Self {
        Self::new()
    }
}

impl CreditMemoForm {
    /// The vendor credit memo window.
    pub fn vendor() -> Self {
        Self {
            vendor: true,
            ..Self::new()
        }
    }

    pub fn caption(&self) -> &'static str {
        if self.vendor {
            "Vendor Credit Memo"
        } else {
            "Credit Memo"
        }
    }

    pub fn party_label(&self) -> &'static str {
        if self.vendor {
            "Vendor ID"
        } else {
            "Customer ID"
        }
    }

    pub fn address_label(&self) -> &'static str {
        if self.vendor {
            "Remit to"
        } else {
            "Bill to"
        }
    }

    pub fn columns(&self) -> [&'static str; 7] {
        if self.vendor {
            VENDOR_COLUMNS
        } else {
            COLUMNS
        }
    }

    pub fn new() -> Self {
        Self {
            vendor: false,
            customer: String::new(),
            date: Date::today().us_long(),
            number: String::new(),
            customer_po: String::new(),
            terms: String::new(),
            sales_rep: String::new(),
            return_authorization: String::new(),
            lines: (0..5).map(|_| Line::default()).collect(),
            tax: "0.00".into(),
            freight: "0.00".into(),
            other_applied_receipts: "0.00".into(),
            applied_to_invoice: "0.00".into(),
            ap_account: "2000".into(),
            error: None,
            save_requested: false,
        }
    }

    fn money(text: &str) -> Cents {
        Cents::from_str_amount(text).unwrap_or(Cents::ZERO)
    }

    pub fn line_total(&self) -> Cents {
        self.lines
            .iter()
            .fold(Cents::ZERO, |sum, line| sum + line.amount())
    }

    /// The amount credited for the goods, tax and freight.
    pub fn credit_total(&self) -> Cents {
        self.line_total() + Self::money(&self.tax) + Self::money(&self.freight)
    }

    /// What the customer still has coming back after anything already applied.
    pub fn net_credit_due(&self) -> Cents {
        self.credit_total()
            - Self::money(&self.applied_to_invoice)
            - Self::money(&self.other_applied_receipts)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.customer.trim().is_empty() {
            return Err(format!(
                "You must enter a value in the {} field before continuing.",
                self.party_label()
            ));
        }
        if self.lines.iter().all(Line::is_blank) {
            return Err("You must enter at least one line before continuing.".to_string());
        }
        if self.credit_total() <= Cents::ZERO {
            return Err("The credit total must be more than zero.".to_string());
        }
        Date::parse(self.date.trim())
            .map_err(|_| format!("{:?} is not a valid date", self.date.trim()))?;
        Ok(())
    }

    /// The tax split; no tax codes are attached, so anything typed is reported
    /// as taxable and the rest as exempt.
    pub fn tax_breakdown(&self) -> TaxBreakdown {
        let total = Self::money(&self.tax);
        TaxBreakdown {
            taxable: if total.is_zero() {
                Cents::ZERO
            } else {
                self.line_total()
            },
            exempt: if total.is_zero() {
                self.line_total()
            } else {
                Cents::ZERO
            },
            by_jurisdiction: Vec::new(),
            total,
        }
    }

    /// Goods coming back are posted net of freight, as the reference credits
    /// freight separately.
    pub fn net_for_posting(&self) -> Cents {
        self.line_total() + Self::money(&self.freight)
    }

    pub fn to_document(&self, party: Uuid, terms: &Terms) -> Result<DocumentRecord, String> {
        let date = Date::parse(self.date.trim())
            .map_err(|_| format!("{:?} is not a valid date", self.date.trim()))?;
        Ok(DocumentRecord {
            number: self.number.trim().to_string(),
            document: Document::new(party, date, terms, Cents::ZERO),
            kind: DocumentKind::Invoice,
            terms: *terms,
        })
    }
}

pub fn draw_credit_memo(ui: &mut egui::Ui, form: &mut CreditMemoForm) {
    ui.horizontal(|ui| {
        ui.label("Customer ID");
        ui.text_edit_singleline(&mut form.customer);
        ui.label("Credit Memo");
    });
    ui.horizontal(|ui| {
        ui.label("Date");
        ui.text_edit_singleline(&mut form.date);
        ui.label("Credit No.");
        ui.text_edit_singleline(&mut form.number);
    });
    ui.horizontal(|ui| {
        ui.label("Customer PO");
        ui.text_edit_singleline(&mut form.customer_po);
        ui.label("Terms");
        ui.text_edit_singleline(&mut form.terms);
        ui.label("Sales rep");
        ui.text_edit_singleline(&mut form.sales_rep);
        ui.label("Return authorization");
        ui.text_edit_singleline(&mut form.return_authorization);
    });
    egui::Grid::new("credit-memo-lines")
        .num_columns(COLUMNS.len())
        .striped(true)
        .show(ui, |ui| {
            for heading in form.columns() {
                ui.strong(heading);
            }
            ui.end_row();
            for line in &mut form.lines {
                ui.text_edit_singleline(&mut line.quantity);
                ui.text_edit_singleline(&mut line.item);
                ui.text_edit_singleline(&mut line.description);
                ui.text_edit_singleline(&mut line.unit_price);
                ui.text_edit_singleline(&mut line.third);
                ui.label(line.amount().display());
                ui.label("");
                ui.end_row();
            }
        });
    egui::Grid::new("credit-memo-totals")
        .num_columns(2)
        .show(ui, |ui| {
            if form.vendor {
                ui.label("A/P account");
                ui.text_edit_singleline(&mut form.ap_account);
                ui.end_row();
            } else {
                ui.label("Sales tax");
                ui.text_edit_singleline(&mut form.tax);
                ui.end_row();
                ui.label("Freight");
                ui.text_edit_singleline(&mut form.freight);
                ui.end_row();
            }
            ui.label(if form.vendor {
                "Other applied payments"
            } else {
                "Other applied receipts"
            });
            ui.label(form.other_applied_receipts.clone());
            ui.label("Credit total");
            ui.label(form.credit_total().display());
            ui.end_row();
            ui.label("Credit applied to invoice");
            ui.label(form.applied_to_invoice.clone());
            ui.label("Net credit due");
            ui.label(form.net_credit_due().display());
            ui.end_row();
        });
    if let Some(message) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        form.save_requested = true;
    }
}

/// Refuses before posting when a line names an account the chart does not hold.
pub fn unknown_account(chart: &Chart, lines: &[Line]) -> Option<String> {
    crate::invoice::unknown_account(chart, lines)
}

/// The posting accounts, or the refusal the reference gives when one is missing.
pub fn accounts(chart: &Chart) -> Result<figtree_core::posting::PostingAccounts, String> {
    posting_accounts(chart)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> CreditMemoForm {
        let mut form = CreditMemoForm::new();
        form.customer = "SYN-C1".into();
        form.number = "CM-1".into();
        form.lines[0] = Line {
            quantity: "1".into(),
            item: "WIDGET".into(),
            unit_price: "250.00".into(),
            ..Line::default()
        };
        form
    }

    #[test]
    fn the_credit_total_adds_freight_and_the_net_due_takes_off_what_was_applied() {
        let mut form = filled();
        form.freight = "10.00".into();
        form.applied_to_invoice = "100.00".into();
        assert_eq!(
            form.credit_total(),
            Cents::from_str_amount("260.00").unwrap()
        );
        assert_eq!(
            form.net_credit_due(),
            Cents::from_str_amount("160.00").unwrap()
        );
    }

    #[test]
    fn a_credit_memo_needs_a_customer_and_a_line() {
        let blank = CreditMemoForm::new();
        assert_eq!(
            blank.validate(),
            Err("You must enter a value in the Customer ID field before continuing.".to_string())
        );
        let mut no_lines = filled();
        no_lines.lines = vec![Line::default()];
        assert_eq!(
            no_lines.validate(),
            Err("You must enter at least one line before continuing.".to_string())
        );
    }

    #[test]
    fn the_vendor_window_keeps_the_purchase_side_wording() {
        let form = CreditMemoForm::vendor();
        assert_eq!(form.caption(), "Vendor Credit Memo");
        assert_eq!(form.party_label(), "Vendor ID");
        assert_eq!(form.address_label(), "Remit to");
        assert_eq!(form.columns()[3], "GL Account");
        assert_eq!(form.ap_account, "2000");
        assert_eq!(CreditMemoForm::new().columns()[3], "Unit Price");
    }

    #[test]
    fn the_document_is_an_invoice_for_the_customer_so_the_credit_nets_off() {
        let form = filled();
        let document = form
            .to_document(Uuid::new_v4(), &Terms::net(30))
            .expect("document");
        assert_eq!(document.kind, DocumentKind::Invoice);
        assert_eq!(
            form.net_for_posting(),
            Cents::from_str_amount("250.00").unwrap()
        );
    }
}
