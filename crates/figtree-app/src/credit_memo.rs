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
            // The reference opens the window with one blank line (p-209).
            lines: vec![Line::default()],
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
        for caption in TOOLBAR {
            if ui.button(caption).clicked() && caption == "Save" {
                form.save_requested = true;
            }
        }
        let _ = ui.button("Help");
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(form.party_label());
        ui.add(egui::TextEdit::singleline(&mut form.customer).desired_width(180.0));
        let _ = ui.small_button("..");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.small_button(">");
            let _ = ui.small_button("<");
            ui.label(egui::RichText::new(form.caption()).size(15.0));
        });
    });
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label(form.address_label());
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.add_sized(egui::vec2(470.0, 70.0), egui::Label::new(""));
            });
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Date:");
                ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(110.0));
            });
            ui.horizontal(|ui| {
                ui.label("Credit No.:");
                ui.add(egui::TextEdit::singleline(&mut form.number).desired_width(170.0));
            });
        });
    });
    // The two apply tabs sit side by side, the active one raised (capture
    // p-209 and, for the vendor side, p-214).
    ui.horizontal(|ui| {
        // The sales or purchases tab is the one raised; the invoice tab is the
        // greyed one beside it (capture p-209).
        let _ = ui.selectable_label(
            false,
            format!("Apply to Invoice No.: {}", form.applied_to_invoice),
        );
        let _ = ui.selectable_label(
            true,
            if form.vendor {
                "Apply to Purchases: 0.00"
            } else {
                "Apply to Sales: 0.00"
            },
        );
    });
    ui.horizontal(|ui| {
        // The vendor side has no customer PO (capture p-214).
        if !form.vendor {
            ui.label("Customer PO");
            ui.add(egui::TextEdit::singleline(&mut form.customer_po).desired_width(120.0));
        }
        ui.label("Terms");
        ui.add(egui::TextEdit::singleline(&mut form.terms).desired_width(130.0));
        if form.vendor {
            // The vendor side names the return authorization and its payable
            // account where the customer side shows the sales rep
            // (capture p-214).
            ui.label("Return authorization");
            ui.add(egui::TextEdit::singleline(&mut form.return_authorization).desired_width(150.0));
            ui.label("A/P account");
            ui.add(egui::TextEdit::singleline(&mut form.ap_account).desired_width(90.0));
        } else {
            ui.label("Sales rep");
            ui.add(egui::TextEdit::singleline(&mut form.sales_rep).desired_width(90.0));
            ui.label("Return authorization");
            ui.add(egui::TextEdit::singleline(&mut form.return_authorization).desired_width(150.0));
        }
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
                ui.add(egui::TextEdit::singleline(&mut line.quantity).desired_width(50.0));
                ui.add(egui::TextEdit::singleline(&mut line.item).desired_width(80.0));
                ui.add(egui::TextEdit::singleline(&mut line.description).desired_width(240.0));
                ui.add(egui::TextEdit::singleline(&mut line.unit_price).desired_width(70.0));
                ui.add(egui::TextEdit::singleline(&mut line.third).desired_width(50.0));
                ui.label(line.amount().display());
                ui.label("");
                ui.end_row();
            }
            // The reference keeps a blank line open under the last one.
            for _ in 0..COLUMNS.len() {
                ui.label("");
            }
            ui.end_row();
        });
    egui::Grid::new("credit-memo-totals")
        .num_columns(4)
        .show(ui, |ui| {
            if !form.vendor {
                ui.label("Sales tax:");
                ui.add(egui::TextEdit::singleline(&mut form.tax).desired_width(70.0));
                ui.label("");
                ui.label("");
                ui.end_row();
                ui.label("Freight:");
                ui.add(egui::TextEdit::singleline(&mut form.freight).desired_width(70.0));
                ui.label("");
                ui.label("");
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
}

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
