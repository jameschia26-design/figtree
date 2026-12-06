//! Maintain > Default Information > Customers and Vendors.
//!
//! The tabs, wording and starting values come from the reference's own windows
//! (captures p-192..p-200): Customer Defaults has five tabs, Vendor Defaults
//! four, and both start on "Due in number of days" with the net days, discount,
//! credit limit and ledger accounts the captures show.

use figtree_core::money::Cents;
use figtree_store::CompanyDb;
use serde::{Deserialize, Serialize};

pub const CUSTOMER_TABS: [&str; 5] = [
    "Terms and Credit",
    "Account Aging",
    "Custom Fields",
    "Finance Charges",
    "Pay Methods",
];
pub const VENDOR_TABS: [&str; 4] = [
    "Payment Terms",
    "Account Aging",
    "Custom Fields",
    "1099 Settings",
];
pub const CREDIT_STATUS: [&str; 3] = ["Notify Over Limit", "Hold Over Limit Invoices", "Warn Only"];
pub const PAY_METHODS: [&str; 6] = ["Cash", "Check", "VISA", "MasterCard", "AMEX", "Discover"];

/// Which terms a new customer or vendor starts with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terms {
    #[default]
    DueInDays,
    Cod,
    Prepaid,
    DueNextMonth,
    DueEndOfMonth,
}

/// The customer defaults window's whole state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerDefaults {
    pub terms: Terms,
    pub net_days: String,
    pub discount_days: String,
    pub discount_percent: String,
    pub credit_limit: Cents,
    pub credit_status: String,
    pub gl_sales: String,
    pub gl_discount: String,
    pub age_by_due_date: bool,
    pub ageing: [String; 3],
    pub custom_fields: [bool; 5],
    pub pay_methods: Vec<String>,
    pub deposit_ticket_in_receipts: bool,
    #[serde(skip)]
    pub error: Option<String>,
}

impl Default for CustomerDefaults {
    fn default() -> Self {
        Self {
            terms: Terms::DueInDays,
            net_days: "30".into(),
            discount_days: "10".into(),
            discount_percent: "0.00".into(),
            credit_limit: Cents::from_cents(250_000),
            credit_status: "Notify Over Limit".into(),
            gl_sales: "4000".into(),
            gl_discount: "4900".into(),
            age_by_due_date: true,
            ageing: ["30".into(), "60".into(), "90".into()],
            custom_fields: [true, true, true, true, false],
            pay_methods: PAY_METHODS.iter().map(|m| m.to_string()).collect(),
            deposit_ticket_in_receipts: false,
            error: None,
        }
    }
}

/// The vendor defaults window's whole state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VendorDefaults {
    pub terms: Terms,
    pub net_days: String,
    pub discount_days: String,
    pub discount_percent: String,
    pub credit_limit: Cents,
    pub expense_account: String,
    pub gl_discount: String,
    pub age_by_due_date: bool,
    pub ageing: [String; 3],
    pub custom_fields: [bool; 5],
    #[serde(skip)]
    pub error: Option<String>,
}

impl Default for VendorDefaults {
    fn default() -> Self {
        Self {
            terms: Terms::DueInDays,
            net_days: "30".into(),
            discount_days: "0".into(),
            discount_percent: "0.00".into(),
            credit_limit: Cents::from_cents(500_000),
            expense_account: String::new(),
            gl_discount: "6300".into(),
            age_by_due_date: true,
            ageing: ["30".into(), "60".into(), "90".into()],
            custom_fields: [true, true, true, true, false],
            error: None,
        }
    }
}

/// Terms wording as the reference prints it ("Due in number of days").
pub fn terms_label(terms: Terms) -> &'static str {
    match terms {
        Terms::DueInDays => "Due in number of days",
        Terms::Cod => "C.O.D.",
        Terms::Prepaid => "Prepaid",
        Terms::DueNextMonth => "Due on day of next month",
        Terms::DueEndOfMonth => "Due at end of month",
    }
}

fn key(vendor: bool) -> &'static str {
    if vendor {
        "party.defaults.vendor"
    } else {
        "party.defaults.customer"
    }
}

pub fn load_customer(db: &CompanyDb) -> CustomerDefaults {
    db.setting(key(false))
        .ok()
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn load_vendor(db: &CompanyDb) -> VendorDefaults {
    db.setting(key(true))
        .ok()
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_customer(db: &CompanyDb, defaults: &mut CustomerDefaults) -> bool {
    if defaults.gl_sales.trim().is_empty() {
        defaults.error = Some("The sales account cannot be blank.".into());
        return false;
    }
    defaults.error = None;
    let text = serde_json::to_string(defaults).unwrap_or_default();
    db.set_setting(key(false), &text).is_ok()
}

pub fn save_vendor(db: &CompanyDb, defaults: &mut VendorDefaults) -> bool {
    defaults.error = None;
    let text = serde_json::to_string(defaults).unwrap_or_default();
    db.set_setting(key(true), &text).is_ok()
}

/// Draws the customer defaults window.
pub fn draw_customer(ui: &mut egui::Ui, tab: &mut usize, d: &mut CustomerDefaults) {
    ui.horizontal(|ui| {
        for (index, name) in CUSTOMER_TABS.iter().enumerate() {
            ui.selectable_value(tab, index, *name);
        }
    });
    ui.separator();
    match tab {
        0 => {
            for terms in [
                Terms::Cod,
                Terms::Prepaid,
                Terms::DueInDays,
                Terms::DueNextMonth,
                Terms::DueEndOfMonth,
            ] {
                ui.radio_value(&mut d.terms, terms, terms_label(terms));
            }
            ui.horizontal(|ui| {
                ui.label("Net due in");
                ui.add(egui::TextEdit::singleline(&mut d.net_days).desired_width(40.0));
                ui.label("days, discount in");
                ui.add(egui::TextEdit::singleline(&mut d.discount_days).desired_width(40.0));
                ui.label("days");
            });
            ui.horizontal(|ui| {
                ui.label("Discount Percent");
                ui.add(egui::TextEdit::singleline(&mut d.discount_percent).desired_width(60.0));
                ui.label("Credit Limit");
                ui.label(d.credit_limit.display());
            });
            ui.horizontal(|ui| {
                ui.label("Credit Status");
                egui::ComboBox::from_id_salt("credit-status")
                    .selected_text(d.credit_status.as_str())
                    .show_ui(ui, |ui| {
                        for status in CREDIT_STATUS {
                            ui.selectable_value(&mut d.credit_status, status.to_string(), status);
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("GL Sales Account");
                ui.add(egui::TextEdit::singleline(&mut d.gl_sales).desired_width(60.0));
                ui.label("Discount GL Account");
                ui.add(egui::TextEdit::singleline(&mut d.gl_discount).desired_width(60.0));
            });
        }
        1 => {
            ui.checkbox(&mut d.age_by_due_date, "Age invoices by due date");
            for (index, days) in d.ageing.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}", index + 1));
                    ui.add(egui::TextEdit::singleline(days).desired_width(40.0));
                });
            }
        }
        2 => {
            for (index, enabled) in d.custom_fields.iter_mut().enumerate() {
                ui.checkbox(enabled, format!("{}", index + 1));
            }
        }
        3 => {
            ui.label("Charge finance charges");
            ui.label("Overdue invoices are subject to late charges.");
        }
        _ => {
            for method in &d.pay_methods {
                ui.label(method.as_str());
            }
            ui.checkbox(&mut d.deposit_ticket_in_receipts, "In Receipts");
        }
    }
    if let Some(error) = &d.error {
        ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error);
    }
}

/// Draws the vendor defaults window.
pub fn draw_vendor(ui: &mut egui::Ui, tab: &mut usize, d: &mut VendorDefaults) {
    ui.horizontal(|ui| {
        for (index, name) in VENDOR_TABS.iter().enumerate() {
            ui.selectable_value(tab, index, *name);
        }
    });
    ui.separator();
    match tab {
        0 => {
            for terms in [
                Terms::Cod,
                Terms::Prepaid,
                Terms::DueInDays,
                Terms::DueNextMonth,
                Terms::DueEndOfMonth,
            ] {
                ui.radio_value(&mut d.terms, terms, terms_label(terms));
            }
            ui.horizontal(|ui| {
                ui.label("Net due in");
                ui.add(egui::TextEdit::singleline(&mut d.net_days).desired_width(40.0));
                ui.label("days, discount in");
                ui.add(egui::TextEdit::singleline(&mut d.discount_days).desired_width(40.0));
                ui.label("days");
            });
            ui.horizontal(|ui| {
                ui.label("Discount %");
                ui.add(egui::TextEdit::singleline(&mut d.discount_percent).desired_width(60.0));
                ui.label("Credit Limit");
                ui.label(d.credit_limit.display());
            });
            ui.horizontal(|ui| {
                ui.label("Expense Account");
                ui.add(egui::TextEdit::singleline(&mut d.expense_account).desired_width(80.0));
                ui.label("Discount GL Account");
                ui.add(egui::TextEdit::singleline(&mut d.gl_discount).desired_width(60.0));
            });
        }
        1 => {
            ui.checkbox(&mut d.age_by_due_date, "Age invoices by due date");
            for (index, days) in d.ageing.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}", index + 1));
                    ui.add(egui::TextEdit::singleline(days).desired_width(40.0));
                });
            }
        }
        2 => {
            for (index, enabled) in d.custom_fields.iter_mut().enumerate() {
                ui.checkbox(enabled, format!("{}", index + 1));
            }
        }
        _ => {
            ui.label("Account");
            ui.label("INT Box 7 or MISC Box 7");
        }
    }
    if let Some(error) = &d.error {
        ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_customer_window_starts_where_the_reference_starts() {
        let d = CustomerDefaults::default();
        assert_eq!(d.terms, Terms::DueInDays);
        assert_eq!(d.net_days, "30");
        assert_eq!(d.discount_days, "10");
        assert_eq!(d.credit_limit.display(), "2,500.00");
        assert_eq!(d.credit_status, "Notify Over Limit");
        assert_eq!(d.gl_sales, "4000");
        assert_eq!(d.gl_discount, "4900");
        assert_eq!(d.ageing, ["30", "60", "90"]);
        assert_eq!(d.pay_methods.len(), 6);
        assert_eq!(CUSTOMER_TABS.len(), 5);
    }

    #[test]
    fn the_vendor_window_starts_where_the_reference_starts() {
        let d = VendorDefaults::default();
        assert_eq!(d.net_days, "30");
        assert_eq!(d.discount_days, "0");
        assert_eq!(d.credit_limit.display(), "5,000.00");
        assert!(d.expense_account.is_empty());
        assert_eq!(d.gl_discount, "6300");
        assert_eq!(VENDOR_TABS.len(), 4);
    }

    #[test]
    fn defaults_round_trip_through_the_company_file() {
        let db = CompanyDb::open_memory().unwrap();
        let mut customer = load_customer(&db);
        customer.net_days = "45".into();
        assert!(save_customer(&db, &mut customer));
        assert_eq!(load_customer(&db).net_days, "45");
        let mut vendor = load_vendor(&db);
        vendor.credit_limit = Cents::from_cents(100_000);
        assert!(save_vendor(&db, &mut vendor));
        assert_eq!(load_vendor(&db).credit_limit.display(), "1,000.00");
    }

    #[test]
    fn a_blank_sales_account_is_refused() {
        let db = CompanyDb::open_memory().unwrap();
        let mut customer = CustomerDefaults::default();
        customer.gl_sales.clear();
        assert!(!save_customer(&db, &mut customer));
        assert_eq!(
            customer.error.as_deref(),
            Some("The sales account cannot be blank.")
        );
    }
}
