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
#[serde(default)]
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
    /// Finance Charges tab (pawlegacy.dll:417, controls 300-323).
    pub charge_finance_charges: bool,
    pub finance_days: String,
    pub finance_up_to: String,
    pub finance_rate: String,
    pub finance_rate_above: String,
    pub finance_minimum: String,
    pub charge_interest_on_charges: bool,
    pub finance_gl: String,
    pub finance_appears_as: String,
    pub finance_warning: String,
    /// Custom Fields tab labels (controls 9001-9005).
    pub field_labels: [String; 5],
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
            charge_finance_charges: false,
            finance_days: "30".into(),
            finance_up_to: String::new(),
            finance_rate: "0.00".into(),
            finance_rate_above: "0.00".into(),
            finance_minimum: "0.00".into(),
            charge_interest_on_charges: false,
            finance_gl: String::new(),
            finance_appears_as: "Finance Charge".into(),
            finance_warning: String::new(),
            field_labels: Default::default(),
            error: None,
        }
    }
}

/// The vendor defaults window's whole state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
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
    /// Custom Fields tab labels (pawlegacy.dll:416, controls 9001-9005).
    pub field_labels: [String; 5],
    /// 1099 Settings tab (capture p-200).
    pub is_1099_vendor: bool,
    pub box_1099: String,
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
            field_labels: Default::default(),
            is_1099_vendor: false,
            box_1099: "INT Box 7 or MISC Box 7".into(),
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

/// A labelled text field with the account picker the reference puts beside it.
fn field_row(ui: &mut egui::Ui, label: &str, value: &mut String, width: f32) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(value).desired_width(width));
        let _ = ui.small_button("..");
    });
}

/// One of the four aging category rows: "1st Column  [30]  [30 days]".
fn age_row(ui: &mut egui::Ui, heading: &str, days: Option<&mut String>, heading_text: &mut String) {
    ui.horizontal(|ui| {
        ui.label(heading);
        match days {
            Some(days) => {
                ui.add(egui::TextEdit::singleline(days).desired_width(24.0));
            }
            None => {
                ui.add_space(28.0);
            }
        }
        ui.add(egui::TextEdit::singleline(heading_text).desired_width(90.0));
    });
}

/// The custom field labels tab, shared by customers and vendors (pawlegacy.dll
/// 417 and 416, controls 9016-9019).
fn field_labels_tab(
    ui: &mut egui::Ui,
    labels: &mut [String; 5],
    enabled: &mut [bool; 5],
    who: &str,
    one: &str,
) {
    ui.horizontal(|ui| {
        ui.label("Field Labels");
        ui.add_space(80.0);
        ui.label("Enabled");
    });
    for index in 0..5 {
        ui.horizontal(|ui| {
            ui.label(format!("{}.", index + 1));
            ui.add(egui::TextEdit::singleline(&mut labels[index]).desired_width(120.0));
            ui.add_space(20.0);
            ui.checkbox(&mut enabled[index], "");
        });
    }
    ui.label(format!(
        "Custom fields can be used to enter extra information about {who}. \
Use the fields above to label them on all your {one} screens. The enabled \
box must be checked for text to be entered."
    ));
}

/// Draws the customer defaults window.
pub fn draw_customer(ui: &mut egui::Ui, tab: &mut usize, d: &mut CustomerDefaults) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for (index, name) in CUSTOMER_TABS.iter().enumerate() {
                    ui.selectable_value(tab, index, *name);
                }
            });
            ui.add_space(4.0);
            match *tab {
                0 => customer_terms(ui, d),
                1 => {
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Age Invoices by:");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut d.age_by_due_date, false, "Invoice date");
                                ui.radio_value(&mut d.age_by_due_date, true, "Due date");
                            });
                        });
                    });
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Aging Categories");
                            ui.horizontal(|ui| {
                                ui.add_space(60.0);
                                ui.label("# of days");
                                ui.label("Column Heading");
                            });
                            let mut fourth = String::new();
                            let [first, second, third] = &mut d.ageing;
                            age_row(ui, "1st Column", Some(first), &mut String::new());
                            age_row(ui, "2nd Column", Some(second), &mut String::new());
                            age_row(ui, "3rd Column", Some(third), &mut String::new());
                            age_row(ui, "4th Column", None, &mut fourth);
                        });
                    });
                }
                2 => field_labels_tab(
                    ui,
                    &mut d.field_labels,
                    &mut d.custom_fields,
                    "Customers",
                    "Customer",
                ),
                3 => {
                    ui.checkbox(&mut d.charge_finance_charges, "Charge finance charges");
                    ui.horizontal(|ui| {
                        ui.label("On invoices:");
                        ui.add(egui::TextEdit::singleline(&mut d.finance_days).desired_width(24.0));
                        ui.label("days overdue, up to: $");
                        ui.add(
                            egui::TextEdit::singleline(&mut d.finance_up_to).desired_width(70.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Annual interest rate:");
                        ui.add(egui::TextEdit::singleline(&mut d.finance_rate).desired_width(40.0));
                        ui.label("%");
                    });
                    ui.horizontal(|ui| {
                        ui.label("On balances above that:");
                        ui.add(
                            egui::TextEdit::singleline(&mut d.finance_rate_above)
                                .desired_width(40.0),
                        );
                        ui.label("%");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Minimum finance charge: $");
                        ui.add(
                            egui::TextEdit::singleline(&mut d.finance_minimum).desired_width(70.0),
                        );
                    });
                    ui.checkbox(
                        &mut d.charge_interest_on_charges,
                        "Charge interest on finance charges",
                    );
                    field_row(ui, "Finance Charge GL Account:", &mut d.finance_gl, 60.0);
                    ui.horizontal(|ui| {
                        ui.label("Appears on invoices and statements as:");
                        egui::ComboBox::from_id_salt("finance-appears-as")
                            .width(100.0)
                            .selected_text(d.finance_appears_as.clone())
                            .show_ui(ui, |ui| {
                                for caption in ["Finance Charge", "Service Charge", "Late Charge"] {
                                    ui.selectable_value(
                                        &mut d.finance_appears_as,
                                        caption.to_string(),
                                        caption,
                                    );
                                }
                            });
                    });
                    ui.checkbox(
                        &mut d.charge_finance_charges,
                        "Print finance charge warning message as:",
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut d.finance_warning)
                            .desired_width(200.0)
                            .hint_text("Message"),
                    );
                }
                _ => {
                    ui.label("Payment Methods");
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            let mut remove = None;
                            for (index, method) in d.pay_methods.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add(egui::TextEdit::singleline(method).desired_width(120.0));
                                    if ui.small_button("-").clicked() {
                                        remove = Some(index);
                                    }
                                });
                            }
                            if ui.button("Add").clicked() {
                                d.pay_methods.push(String::new());
                            }
                            if let Some(index) = remove {
                                d.pay_methods.remove(index);
                            }
                        });
                    });
                    ui.label(
                        "You may add up to 10 methods of payment that your business accepts. \
This list is available from the sales/invoicing and receipts screens.",
                    );
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Assign Deposit Ticket IDs:");
                            ui.radio_value(&mut d.deposit_ticket_in_receipts, true, "In Receipts");
                            ui.radio_value(
                                &mut d.deposit_ticket_in_receipts,
                                false,
                                "In Select for Deposit",
                            );
                        });
                    });
                }
            }
        });
        ui.vertical(|ui| {
            let _ = ui.add_sized(egui::vec2(60.0, 20.0), egui::Button::new("OK"));
            let _ = ui.add_sized(egui::vec2(60.0, 20.0), egui::Button::new("Cancel"));
            let _ = ui.add_sized(egui::vec2(60.0, 20.0), egui::Button::new("Help"));
        });
    });
    if let Some(error) = &d.error {
        ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error);
    }
}

/// The Terms and Credit tab (capture p-192).
fn customer_terms(ui: &mut egui::Ui, d: &mut CustomerDefaults) {
    ui.group(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Standard Terms");
                ui.add_space(20.0);
                ui.label("Sets Default Terms, Credit Limit, and Credit Status");
            });
            ui.separator();
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    for terms in [
                        Terms::Cod,
                        Terms::Prepaid,
                        Terms::DueInDays,
                        Terms::DueNextMonth,
                        Terms::DueEndOfMonth,
                    ] {
                        ui.radio_value(&mut d.terms, terms, terms_label(terms));
                    }
                });
                ui.add_space(20.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Net due in");
                        ui.add(egui::TextEdit::singleline(&mut d.net_days).desired_width(30.0));
                        ui.label("days");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Discount in");
                        ui.add(
                            egui::TextEdit::singleline(&mut d.discount_days).desired_width(30.0),
                        );
                        ui.label("days");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Discount Percent:");
                        ui.add(
                            egui::TextEdit::singleline(&mut d.discount_percent).desired_width(40.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Credit Limit:");
                        ui.label(d.credit_limit.display());
                    });
                    ui.horizontal(|ui| {
                        ui.label("Credit Status:");
                        egui::ComboBox::from_id_salt("credit-status")
                            .width(120.0)
                            .selected_text(d.credit_status.clone())
                            .show_ui(ui, |ui| {
                                for status in CREDIT_STATUS {
                                    ui.selectable_value(
                                        &mut d.credit_status,
                                        status.to_string(),
                                        status,
                                    );
                                }
                            });
                    });
                });
            });
        });
    });
    ui.label("Sets Default Accounts for new Customer Records, the");
    ui.horizontal(|ui| {
        ui.label("GL Link Accounts");
        ui.label("Sales Account can also be changed in each Customer Record");
    });
    ui.separator();
    ui.group(|ui| {
        ui.vertical(|ui| {
            field_row(ui, "GL Sales Account", &mut d.gl_sales, 60.0);
            field_row(ui, "Discount GL Account", &mut d.gl_discount, 60.0);
        });
    });
}

/// Draws the vendor defaults window (captures p-197..p-200).
pub fn draw_vendor(ui: &mut egui::Ui, tab: &mut usize, d: &mut VendorDefaults) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for (index, name) in VENDOR_TABS.iter().enumerate() {
                    ui.selectable_value(tab, index, *name);
                }
            });
            ui.add_space(4.0);
            match *tab {
                0 => {
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label("Standard Terms");
                                ui.add_space(20.0);
                                ui.label(
                                    "Sets Default Terms for Purchases, Default for Credit Limit",
                                );
                            });
                            ui.separator();
                            ui.horizontal_top(|ui| {
                                ui.vertical(|ui| {
                                    for terms in [
                                        Terms::Cod,
                                        Terms::Prepaid,
                                        Terms::DueInDays,
                                        Terms::DueNextMonth,
                                        Terms::DueEndOfMonth,
                                    ] {
                                        ui.radio_value(&mut d.terms, terms, terms_label(terms));
                                    }
                                });
                                ui.add_space(20.0);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label("Net due in");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut d.net_days)
                                                .desired_width(30.0),
                                        );
                                        ui.label("days");
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Discount in");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut d.discount_days)
                                                .desired_width(30.0),
                                        );
                                        ui.label("days");
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Discount %");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut d.discount_percent)
                                                .desired_width(40.0),
                                        );
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Credit Limit:");
                                        ui.label(d.credit_limit.display());
                                    });
                                });
                            });
                        });
                    });
                    ui.label("Sets Default Accounts for new Vendor Records, the");
                    ui.horizontal(|ui| {
                        ui.label("GL Link Accounts");
                        ui.label("Expense Account can also be changed in each Vendor Record");
                    });
                    ui.separator();
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            field_row(ui, "Expense Account", &mut d.expense_account, 60.0);
                            field_row(ui, "Discount GL Account", &mut d.gl_discount, 60.0);
                        });
                    });
                }
                1 => {
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Age Invoices by:");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut d.age_by_due_date, false, "Invoice date");
                                ui.radio_value(&mut d.age_by_due_date, true, "Due date");
                            });
                        });
                    });
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Aging Categories");
                            ui.horizontal(|ui| {
                                ui.add_space(60.0);
                                ui.label("# of days");
                                ui.label("Column Heading");
                            });
                            let mut fourth = String::new();
                            let [first, second, third] = &mut d.ageing;
                            age_row(ui, "1st Column", Some(first), &mut String::new());
                            age_row(ui, "2nd Column", Some(second), &mut String::new());
                            age_row(ui, "3rd Column", Some(third), &mut String::new());
                            age_row(ui, "4th Column", None, &mut fourth);
                        });
                    });
                }
                2 => field_labels_tab(
                    ui,
                    &mut d.field_labels,
                    &mut d.custom_fields,
                    "Vendors",
                    "Vendor",
                ),
                _ => {
                    ui.checkbox(&mut d.is_1099_vendor, "Vendor is eligible for 1099");
                    field_row(ui, "Account", &mut d.box_1099, 140.0);
                    if ui.button("Reset Default").clicked() {
                        d.box_1099 = "INT Box 7 or MISC Box 7".into();
                    }
                }
            }
        });
        ui.vertical(|ui| {
            let _ = ui.add_sized(egui::vec2(60.0, 20.0), egui::Button::new("OK"));
            let _ = ui.add_sized(egui::vec2(60.0, 20.0), egui::Button::new("Cancel"));
            let _ = ui.add_sized(egui::vec2(60.0, 20.0), egui::Button::new("Help"));
        });
    });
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
