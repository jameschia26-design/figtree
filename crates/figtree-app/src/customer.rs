//! Maintain Customers/Prospects: the six tabs and their fields, in the
//! reference's order (`spec/screens/maintain-customers.json`).
use std::collections::BTreeMap;

use figtree_core::arap::{Party, Terms};
use figtree_core::money::Cents;

pub const VENDOR_TABS: [&str; 4] = ["General", "Addresses", "History", "Purchase Info"];

/// Vendor text fields per tab (capture p-156 … p-159).
pub fn vendor_fields(tab: usize) -> &'static [&'static str] {
    match tab {
        0 => &[
            "Contact:",
            "Account Number:",
            "Mailing Address:",
            "City, ST, Zip:",
            "Country:",
            "Vendor Type:",
            "1099 Type:",
            "*Expense Account:",
            "Telephone 1:",
            "Telephone 2:",
            "Fax:",
            "E-mail:",
            "Web Site:",
            "1. Office Manager",
            "2. Account Rep",
            "3. Special Note",
        ],
        1 => &["Mailing Address:", "Copy Mailing Address to:"],
        2 => &[
            "Vendor Since:",
            "Last Invoice Date:",
            "Last Invoice Amount:",
            "Last Payment Date:",
            "Last Payment Amount:",
        ],
        _ => &[
            "Purchase Rep:",
            "Tax ID Number:",
            "Ship Via:",
            "Use default terms:",
        ],
    }
}

pub const TABS: [&str; 6] = [
    "General",
    "Contacts",
    "Addresses",
    "History",
    "Sales Info",
    "Payment & Credit",
];

/// Toolbar captions, left to right (capture p-148).
pub const TOOLBAR: [&str; 12] = [
    "Close",
    "New",
    "List",
    "Save",
    "Save & New",
    "Delete",
    "Change ID",
    "Event",
    "Log",
    "Letters",
    "Reports",
    "Attachments",
];

/// Text fields per tab, labelled exactly as the reference labels them.
pub fn tab_fields(tab: usize) -> &'static [&'static str] {
    match tab {
        0 => &[
            "Bill to contact:",
            "Account number:",
            "Billing address:",
            "City, ST, Zip:",
            "Country:",
            "Sales tax:",
            "Customer type:",
            "Telephone 1:",
            "Telephone 2:",
            "Fax:",
            "E-mail:",
            "Web site:",
            "1. Second Contact",
            "2. Reference",
            "3. Mailing List?",
            "4. Multiple Sites?",
        ],
        1 => &[
            "Select a contact:",
            "Contact name: Title:",
            "First:",
            "MI:",
            "Last:",
            "Suffix:",
            "Company name:",
            "Job title:",
            "Telephone 1:",
            "Telephone 2:",
            "Fax:",
            "E-mail:",
            "Gender:",
            "Address:",
            "Notes:",
        ],
        2 => &[
            "Billing address:",
            "Billing sales tax:",
            "Copy billing address to:",
        ],
        3 => &[
            "Customer since:",
            "Last invoice date:",
            "Last invoice amount:",
            "Last payment date:",
            "Last payment amount:",
            "Avg days to pay invoices:",
            "Last statement date:",
        ],
        4 => &[
            "Sales rep:",
            "*GL sales account:",
            "Open PO number:",
            "Ship via:",
            "Resale number:",
            "Pricing level:",
        ],
        _ => &[
            "Cardholder's name:",
            "Address:",
            "City, ST, Zip:",
            "Country:",
            "Credit card number:",
            "Expiration date:",
            "Use default terms:",
            "Payment method:",
            "Cash account:",
        ],
    }
}

/// The vendor Addresses tab's grid (capture p-157).
pub const REMIT_COLUMNS: [&str; 8] = [
    "Remit to",
    "Recipient",
    "Address Line 1",
    "Address Line 2",
    "City",
    "ST",
    "Zip Code",
    "Country",
];

/// The vendor History tab's grid (capture p-158).
pub const VENDOR_HISTORY_COLUMNS: [&str; 3] = ["Period", "Payments", "Purchases"];

/// The Addresses tab's grid (capture p-639).
pub const ADDRESS_COLUMNS: [&str; 8] = [
    "Ship To",
    "Address Line 1",
    "Address Line 2",
    "City",
    "ST",
    "Zip Code",
    "Country",
    "Sales Tax",
];

/// The History tab's period grid, newest first (capture p-151).
pub const HISTORY_COLUMNS: [&str; 3] = ["Period", "Sales", "Receipts"];

/// The field keys the Terms and Credit block edits: net days, discount days,
/// discount percent.
pub const TERMS_FIELDS: [&str; 3] = ["Net days:", "Discount days:", "Discount percent:"];

/// The customer being edited. Text is kept as typed so nothing is lost while a
/// figure is still being entered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CustomerForm {
    /// The stored record this window edits; none while a new one is typed.
    pub record_id: Option<uuid::Uuid>,
    /// The Addresses tab offers eleven numbered rows (capture p-639).
    pub address_rows: usize,
    /// Form Options on Sales Info: paper form first (capture p-641).
    pub batch_paper_form: bool,
    pub e_mail_sales_rep: bool,
    pub replace_item_id: bool,
    /// 0 = UPC/SKU, 1 = part number.
    pub replace_kind: usize,
    /// Receipt Settings on Payment & Credit (capture p-635).
    pub receipt_from_last: bool,
    pub id: String,
    pub name: String,
    pub prospect: bool,
    pub inactive: bool,
    pub tab: usize,
    /// A vendor window carries four tabs and its own field set.
    pub vendor: bool,
    pub fields: BTreeMap<String, String>,
    pub checks: Vec<String>,
    pub error: Option<String>,
    /// Set by the toolbar; the shell acts on it and clears it.
    pub save_requested: bool,
    pub close_requested: bool,
}

impl CustomerForm {
    pub fn empty() -> Self {
        Self {
            address_rows: 11,
            batch_paper_form: true,
            receipt_from_last: true,
            ..Self::default()
        }
    }

    /// The customer ID is the only required field, marked with an asterisk in
    /// the reference.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            self.err("You must enter a value in the Customer ID field before continuing.")?;
        }
        if self.name.trim().is_empty() {
            self.err("You must enter a Customer Name.")?;
        }
        self.typed_terms()?;
        Ok(())
    }

    fn err(&self, message: &str) -> Result<(), String> {
        Err(message.to_string())
    }

    /// Tab captions for this window's kind.
    pub fn tabs(&self) -> Vec<&'static str> {
        if self.vendor {
            VENDOR_TABS.to_vec()
        } else {
            TABS.to_vec()
        }
    }

    /// Field captions for the selected tab.
    pub fn fields(&self) -> &'static [&'static str] {
        if self.vendor {
            vendor_fields(self.tab)
        } else {
            tab_fields(self.tab)
        }
    }

    pub fn field(&self, label: &str) -> &str {
        self.fields.get(label).map(String::as_str).unwrap_or("")
    }

    pub fn set_field(&mut self, label: &str, value: impl Into<String>) {
        self.fields.insert(label.to_string(), value.into());
    }

    /// The terms in the Terms and Credit block, or none when it is blank. A
    /// typed zero is an answer; a blank never is.
    pub fn typed_terms(&self) -> Result<Option<Terms>, String> {
        let texts = TERMS_FIELDS.map(|label| self.field(label).trim().trim_end_matches('%').trim());
        if texts.iter().all(|text| text.is_empty()) {
            return Ok(None);
        }
        let number = |index: usize, max: i64| {
            texts[index]
                .parse::<i64>()
                .ok()
                .filter(|value| (0..=max).contains(value))
                .ok_or_else(|| {
                    let label = TERMS_FIELDS[index].trim_end_matches(':');
                    format!("{label} must be a whole number from 0 to {max}.")
                })
        };
        let discount = |index: usize, max: i64| {
            if texts[index].is_empty() {
                Ok(0)
            } else {
                number(index, max)
            }
        };
        let net_days = number(0, 9999)?;
        Ok(Some(Terms::with_discount(
            discount(1, 9999)?,
            discount(2, 100)?,
            net_days,
        )))
    }

    /// The record our store keeps for this customer. Blank terms on a new
    /// record are the reference's default, net 30.
    pub fn to_party(&self) -> Party {
        let terms = self.typed_terms().ok().flatten().unwrap_or(Terms::net(30));
        let mut party = Party::new(self.name.trim(), terms);
        if let Ok(limit) = Cents::from_str_amount(self.field("Credit limit:")) {
            party.credit_limit = Some(limit);
        }
        party
    }
}

/// One right-aligned label and its field, as the reference's General tab lines
/// its two columns up (capture p-148).
fn labeled_field(ui: &mut egui::Ui, form: &mut CustomerForm, label: &str, width: f32) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut value = form.field(label).to_string();
            let id = ui.make_persistent_id(("customer-field", label));
            let edit = egui::TextEdit::singleline(&mut value)
                .desired_width(width)
                .id(id);
            if ui.add(edit).changed() {
                form.set_field(label, value);
            }
            ui.label(label);
        });
    });
}

/// The three editable terms lines of the Terms and Credit block. A stored
/// record whose terms are unknown shows them blank, with no default hinted.
fn draw_terms(ui: &mut egui::Ui, form: &mut CustomerForm) {
    let lines = if form.vendor {
        [
            ("Net due in", "days"),
            ("Discount in", "days"),
            ("Discount Percent:", "%"),
        ]
    } else {
        [
            ("Net due in", "days"),
            ("Discount:", "days"),
            ("Discount percent:", "%"),
        ]
    };
    let hints = if form.record_id.is_none() {
        ["30", "0", "0"]
    } else {
        [""; 3]
    };
    for ((field, hint), (before, after)) in TERMS_FIELDS.into_iter().zip(hints).zip(lines) {
        ui.horizontal(|ui| {
            let label = ui.label(before);
            let mut value = form.field(field).to_string();
            let edit = egui::TextEdit::singleline(&mut value)
                .desired_width(40.0)
                .hint_text(hint);
            if ui.add(edit).labelled_by(label.id).changed() {
                form.set_field(field, value);
            }
            ui.label(after);
        });
    }
}

/// The vendor form's Address Defaults box (capture p-157).
fn draw_vendor_address_defaults(ui: &mut egui::Ui) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        // The frame keeps its parent's horizontal layout, so the box stacks its
        // own rows (capture p-157).
        ui.vertical(|ui| {
            ui.set_min_width(330.0);
            ui.label("Address Defaults");
            ui.label("Select default addresses for the following transactions:");
            for label in ["Payments:", "Purchase Orders:", "Shipments:"] {
                ui.horizontal(|ui| {
                    ui.add_sized(egui::vec2(110.0, 20.0), egui::Label::new(label));
                    egui::ComboBox::from_id_salt(("vendor-address-default", label))
                        .width(140.0)
                        .selected_text("Mailing Address")
                        .show_ui(ui, |ui| {
                            let _ = ui.selectable_label(true, "Mailing Address");
                        });
                });
            }
        });
    });
}

/// The General tab's own layout: labels and fields in two columns, then the
/// Customizable Fields box (capture p-148).
fn draw_general(ui: &mut egui::Ui, form: &mut CustomerForm) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(330.0, 190.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                labeled_field(ui, form, "Bill to contact:", 170.0);
                labeled_field(ui, form, "Account number:", 170.0);
                labeled_field(ui, form, "Billing address:", 170.0);
                // City, ST and Zip share one row of three fields.
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (label, width) in [("Zip:", 55.0), ("ST:", 28.0), ("City:", 60.0)] {
                            let mut value = form.field(label).to_string();
                            let id = ui.make_persistent_id(("customer-field", label));
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut value)
                                        .desired_width(width)
                                        .id(id),
                                )
                                .changed()
                            {
                                form.set_field(label, value);
                            }
                        }
                        ui.label("City, ST, Zip:");
                    });
                });
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let country = form.field("Country:").to_string();
                        egui::ComboBox::from_id_salt("customer-country")
                            .width(140.0)
                            .selected_text(country)
                            .show_ui(ui, |ui| {
                                for name in ["United States", "Singapore", "Malaysia"] {
                                    if ui.selectable_label(false, name).clicked() {
                                        form.set_field("Country:", name);
                                    }
                                }
                            });
                        ui.label("Country:");
                    });
                });
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let rate = form.field("Sales tax:").to_string();
                        egui::ComboBox::from_id_salt("customer-sales-tax")
                            .width(140.0)
                            .selected_text(rate)
                            .show_ui(ui, |ui| {
                                for name in ["Tax 1", "Tax 2", "Non-taxable"] {
                                    if ui.selectable_label(false, name).clicked() {
                                        form.set_field("Sales tax:", name);
                                    }
                                }
                            });
                        ui.label("Sales tax:");
                    });
                });
                let _ = ui.button("Copy to Ship Address");
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(300.0, 190.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                // Customer type's label sits above its combo.
                ui.label("Customer type:");
                egui::ComboBox::from_id_salt("customer-type")
                    .width(140.0)
                    .selected_text(form.field("Customer type:").to_string())
                    .show_ui(ui, |ui| {
                        for name in ["Customer", "Prospect"] {
                            if ui.selectable_label(false, name).clicked() {
                                form.set_field("Customer type:", name);
                            }
                        }
                    });
                for label in [
                    "Telephone 1:",
                    "Telephone 2:",
                    "Fax:",
                    "E-mail:",
                    "Web site:",
                ] {
                    labeled_field(ui, form, label, 160.0);
                }
            },
        );
    });
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label("Customizable Fields");
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(300.0, 110.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    for label in ["1. Second Contact", "2. Reference", "3. Mailing List?"] {
                        labeled_field(ui, form, label, 180.0);
                    }
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(300.0, 110.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    labeled_field(ui, form, "4. Multiple Sites?", 180.0);
                    // The fifth field is empty and greyed in the capture.
                    ui.horizontal(|ui| {
                        ui.add_enabled(
                            false,
                            egui::TextEdit::singleline(&mut String::new()).desired_width(180.0),
                        );
                        ui.label("5.");
                    });
                },
            );
        });
        let _ = ui.link("Customize these fields for your business.");
    });
}

/// The vendor form's General tab: two columns, then the Customizable Fields box
/// with its last two fields greyed (capture p-156).
fn draw_vendor_general(ui: &mut egui::Ui, form: &mut CustomerForm) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(330.0, 190.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                labeled_field(ui, form, "Contact:", 180.0);
                labeled_field(ui, form, "Account Number:", 180.0);
                labeled_field(ui, form, "Mailing Address:", 180.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (label, width) in [("Zip:", 55.0), ("ST:", 28.0), ("City:", 60.0)] {
                            let mut value = form.field(label).to_string();
                            let id = ui.make_persistent_id(("vendor-field", label));
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut value)
                                        .desired_width(width)
                                        .id(id),
                                )
                                .changed()
                            {
                                form.set_field(label, value);
                            }
                        }
                        ui.label("City, ST, Zip:");
                    });
                });
                labeled_field(ui, form, "Country:", 140.0);
                let _ = ui.button("Copy to Remit To Address 1");
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(300.0, 190.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                for (label, choices) in [
                    ("Vendor Type:", &["", "Supplier", "Subcontractor"][..]),
                    ("1099 Type:", &["None", "Interest", "Dividends"][..]),
                    ("*Expense Account:", &["", "Accounts Payable"][..]),
                ] {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            egui::ComboBox::from_id_salt(("vendor-combo", label))
                                .width(140.0)
                                .selected_text(form.field(label).to_string())
                                .show_ui(ui, |ui| {
                                    for name in choices {
                                        if ui.selectable_label(false, *name).clicked() {
                                            form.set_field(label, *name);
                                        }
                                    }
                                });
                            ui.label(label);
                        });
                    });
                }
                for label in [
                    "Telephone 1:",
                    "Telephone 2:",
                    "Fax:",
                    "E-mail:",
                    "Web Site:",
                ] {
                    labeled_field(ui, form, label, 160.0);
                }
            },
        );
    });
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label("Customizable Fields");
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(300.0, 110.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    for label in ["1. Office Manager", "2. Account Rep", "3. Special Note"] {
                        labeled_field(ui, form, label, 180.0);
                    }
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(300.0, 110.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    // The fourth and fifth fields are empty and greyed.
                    for n in ["4.", "5."] {
                        ui.horizontal(|ui| {
                            ui.add_enabled(
                                false,
                                egui::TextEdit::singleline(&mut String::new()).desired_width(180.0),
                            );
                            ui.label(n);
                        });
                    }
                },
            );
        });
        let _ = ui.link("Customize these fields for your business.");
    });
}

pub fn draw_customer(ui: &mut egui::Ui, form: &mut CustomerForm) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            let enabled = !matches!(
                caption,
                "Change ID" | "Event" | "Log" | "Letters" | "Attachments"
            );
            if ui
                .add_enabled(enabled, egui::Button::new(caption))
                .clicked()
            {
                match caption {
                    "Close" => form.close_requested = true,
                    "Save" | "Save & New" => form.save_requested = true,
                    "New" => *form = CustomerForm::empty(),
                    _ => {}
                }
            }
        }
    });
    ui.separator();
    // The reference prints the form's name above the tab strip, right-aligned
    // (capture p-148).
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(if form.vendor {
                    "Maintain Vendors"
                } else {
                    "Maintain Customers"
                })
                .size(14.0),
            );
        });
    });
    ui.horizontal(|ui| {
        ui.label(if form.vendor {
            "*Vendor ID:"
        } else {
            "*Customer ID:"
        });
        ui.add(egui::TextEdit::singleline(&mut form.id).desired_width(140.0));
        let _ = ui.button("◀");
        let _ = ui.button("▶");
    });
    // Name sits on its own row in the capture, its label right-aligned.
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(320.0));
            ui.label("Name:");
        });
    });
    ui.separator();
    ui.horizontal(|ui| {
        // Only a customer can be a prospect; the vendor form has no such box
        // (capture p-156).
        if !form.vendor {
            ui.checkbox(&mut form.prospect, "Prospect");
        }
        ui.checkbox(&mut form.inactive, "Inactive");
    });
    ui.separator();
    ui.horizontal(|ui| {
        let tabs = if form.vendor {
            VENDOR_TABS.to_vec()
        } else {
            TABS.to_vec()
        };
        for (index, tab) in tabs.iter().enumerate() {
            if ui.selectable_label(form.tab == index, *tab).clicked() {
                form.tab = index;
            }
        }
    });
    ui.separator();
    if form.vendor && form.tab == 1 {
        // The mailing address sits on the left with the Address Defaults box
        // beside it, then the copy row, then the remit-to grid (p-157).
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label("Mailing Address:");
                let mut mailing = form.field("Mailing Address:").to_string();
                if ui
                    .add(egui::TextEdit::singleline(&mut mailing).desired_width(220.0))
                    .changed()
                {
                    form.set_field("Mailing Address:", mailing);
                }
            });
            draw_vendor_address_defaults(ui);
        });
        ui.horizontal(|ui| {
            ui.label("Copy Mailing Address to:");
            egui::ComboBox::from_id_salt("copy-mailing-to")
                .selected_text("Remit to Address 1")
                .show_ui(ui, |ui| {
                    let _ = ui.selectable_label(true, "Remit to Address 1");
                });
            let _ = ui.button("Copy");
        });
        egui::ScrollArea::both()
            .id_salt("remit")
            .max_height(220.0)
            .show(ui, |ui| {
                egui::Grid::new("remit-grid").show(ui, |ui| {
                    for column in REMIT_COLUMNS {
                        ui.strong(column);
                    }
                    ui.end_row();
                    for row in 1..=form.address_rows {
                        ui.label(row.to_string());
                        for _ in 1..REMIT_COLUMNS.len() {
                            let mut blank = String::new();
                            ui.add(egui::TextEdit::singleline(&mut blank).desired_width(70.0));
                        }
                        ui.end_row();
                    }
                });
            });
    }
    if form.vendor && form.tab == 2 {
        egui::Grid::new("vendor-history").show(ui, |ui| {
            for column in VENDOR_HISTORY_COLUMNS {
                ui.strong(column);
            }
            ui.end_row();
        });
    }
    if form.vendor && form.tab == 3 {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Purchase Defaults");
            let _ = ui.link("Customize the ship methods");
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Form Options");
            ui.horizontal(|ui| {
                ui.label("Batch Delivery Method:");
                ui.radio_value(&mut form.batch_paper_form, true, "Paper form");
                ui.radio_value(&mut form.batch_paper_form, false, "E-mail");
            });
            ui.checkbox(
                &mut form.e_mail_sales_rep,
                "E-mail purchase rep when using batch processing to send forms",
            );
            ui.horizontal(|ui| {
                ui.checkbox(&mut form.replace_item_id, "Replace Item ID with:");
                ui.radio_value(&mut form.replace_kind, 0, "UPC/SKU");
                ui.radio_value(&mut form.replace_kind, 1, "Part number");
            });
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Terms and Credit");
            ui.label("Use default terms");
            draw_terms(ui, form);
            ui.label("Credit Limit: $5,000.00");
        });
    }
    if form.tab == 2 {
        // The billing address and its tax sit above the copy row, which sits
        // above the grid (capture p-150).
        ui.horizontal(|ui| {
            ui.label("Billing address:");
            let mut billing = form.field("Billing address:").to_string();
            if ui
                .add(egui::TextEdit::singleline(&mut billing).desired_width(240.0))
                .changed()
            {
                form.set_field("Billing address:", billing);
            }
            ui.label("Billing sales tax:");
            let mut tax = form.field("Billing sales tax:").to_string();
            if ui
                .add(egui::TextEdit::singleline(&mut tax).desired_width(120.0))
                .changed()
            {
                form.set_field("Billing sales tax:", tax);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Copy billing address to:");
            egui::ComboBox::from_id_salt("copy-billing-to")
                .selected_text("Ship to Address 1")
                .show_ui(ui, |ui| {
                    let _ = ui.selectable_value(&mut 0, 0, "Ship to Address 1");
                });
            let _ = ui.button("Copy");
        });
        egui::ScrollArea::both()
            .id_salt("addresses")
            .max_height(220.0)
            .show(ui, |ui| {
                egui::Grid::new("address-grid").show(ui, |ui| {
                    for column in ADDRESS_COLUMNS {
                        ui.strong(column);
                    }
                    ui.end_row();
                    for row in 1..=form.address_rows {
                        ui.label(row.to_string());
                        for _ in 1..ADDRESS_COLUMNS.len() {
                            let mut blank = String::new();
                            ui.add(egui::TextEdit::singleline(&mut blank).desired_width(70.0));
                        }
                        ui.end_row();
                    }
                });
            });
    }
    if form.tab == 3 {
        egui::Grid::new("history").show(ui, |ui| {
            for column in HISTORY_COLUMNS {
                ui.strong(column);
            }
            ui.end_row();
        });
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        if !form.vendor && form.tab == 0 {
            draw_general(ui, form);
        } else if form.vendor && form.tab == 0 {
            draw_vendor_general(ui, form);
        } else {
            // These tabs draw their own fields above.
            let drawn_here = (!form.vendor && form.tab == 2) || (form.vendor && form.tab == 1);
            for label in form.fields().iter().filter(|_| !drawn_here) {
                ui.horizontal(|ui| {
                    ui.label(*label);
                    let mut value = form.fields.get(*label).cloned().unwrap_or_default();
                    if ui
                        .add(egui::TextEdit::singleline(&mut value).desired_width(200.0))
                        .changed()
                    {
                        form.fields.insert(label.to_string(), value);
                    }
                });
            }
        }
        if !form.vendor && form.tab == 3 {
            // The history grid's own button (capture p-640).
            let _ = ui.button("Customer Beginning Balances");
        }
        if form.vendor && form.tab == 2 {
            let _ = ui.button("Vendor Beginning Balances");
        }
        if !form.vendor && form.tab == 4 {
            ui.separator();
            ui.label("Form Options");
            ui.horizontal(|ui| {
                ui.label("Batch delivery method:");
                ui.radio_value(&mut form.batch_paper_form, true, "Paper form");
                ui.radio_value(&mut form.batch_paper_form, false, "E-mail");
            });
            ui.checkbox(
                &mut form.e_mail_sales_rep,
                "E-mail sales rep when using batch processing to send forms",
            );
            ui.horizontal(|ui| {
                ui.checkbox(&mut form.replace_item_id, "Replace item ID with:");
                ui.radio_value(&mut form.replace_kind, 0, "UPC/SKU");
                ui.radio_value(&mut form.replace_kind, 1, "Part number");
            });
            let _ = ui.link("Customize the ship methods");
            let _ = ui.link("Customize the price levels");
        }
        if !form.vendor && form.tab == 5 {
            ui.separator();
            draw_terms(ui, form);
            for line in [
                "Credit limit: $2,500.00",
                "Credit status: Notify over limit",
            ] {
                ui.label(line);
            }
            ui.separator();
            ui.label("Receipt Settings");
            ui.checkbox(
                &mut form.receipt_from_last,
                "Use payment method and cash account from last saved receipt.",
            );
            ui.add_enabled_ui(false, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Payment method:");
                    egui::ComboBox::from_id_salt("receipt-method")
                        .selected_text("1000.00")
                        .show_ui(ui, |ui| {
                            let _ = ui.selectable_label(true, "1000.00");
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("Cash account:");
                    egui::ComboBox::from_id_salt("receipt-cash")
                        .selected_text("1020")
                        .show_ui(ui, |ui| {
                            let _ = ui.selectable_label(true, "1020");
                        });
                });
            });
        }
        if let Some(error) = &form.error {
            ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_addresses_tab_matches_the_capture() {
        assert_eq!(ADDRESS_COLUMNS.len(), 8);
        let form = CustomerForm::empty();
        assert_eq!(form.address_rows, 11);
    }

    #[test]
    fn the_sales_info_defaults_are_the_captured_ones() {
        let form = CustomerForm::empty();
        assert!(form.batch_paper_form);
        assert!(!form.e_mail_sales_rep);
        assert!(!form.replace_item_id);
        assert_eq!(form.replace_kind, 0);
    }

    #[test]
    fn the_vendor_tabs_match_their_captures() {
        assert_eq!(REMIT_COLUMNS.len(), 8);
        assert_eq!(VENDOR_HISTORY_COLUMNS, ["Period", "Payments", "Purchases"]);
        assert_eq!(VENDOR_TABS.len(), 4);
        assert!(!vendor_fields(1).contains(&"Payments:"));
    }

    #[test]
    fn every_tab_keeps_the_reference_order() {
        assert_eq!(TABS.len(), 6);
        assert_eq!(TABS[0], "General");
        assert_eq!(TABS[5], "Payment & Credit");
        for tab in 0..TABS.len() {
            assert!(!tab_fields(tab).is_empty(), "tab {tab} has no fields");
        }
        assert_eq!(tab_fields(0)[0], "Bill to contact:");
        assert_eq!(tab_fields(0).len(), 16);
        assert_eq!(tab_fields(2)[2], "Copy billing address to:");
    }

    #[test]
    fn an_id_is_required_before_a_customer_is_saved() {
        let mut form = CustomerForm::empty();
        assert!(form.validate().is_err());
        form.id = "SYN001".into();
        form.name = "Synthetic Buyer".into();
        assert!(form.validate().is_ok());
        let party = form.to_party();
        assert_eq!(party.name, "Synthetic Buyer");
        assert_eq!(party.terms.net_days, 30);
    }

    #[test]
    fn terms_are_typed_not_guessed() {
        let mut form = CustomerForm::empty();
        assert_eq!(form.typed_terms(), Ok(None));
        form.set_field("Net days:", "0");
        assert_eq!(form.typed_terms(), Ok(Some(Terms::net(0))));
        form.set_field("Discount days:", "10");
        form.set_field("Discount percent:", "2%");
        form.set_field("Net days:", "45");
        assert_eq!(
            form.typed_terms(),
            Ok(Some(Terms::with_discount(10, 2, 45)))
        );
        for bad in ["", "soon", "-1", "1.5"] {
            form.set_field("Net days:", bad);
            assert!(form.typed_terms().is_err(), "{bad:?} was accepted");
        }
    }

    #[test]
    fn the_terms_block_can_be_typed_into_for_customers_and_vendors() {
        use egui_kittest::{kittest::Queryable, Harness};
        for (vendor, tab) in [(false, 5), (true, 3)] {
            let form = CustomerForm {
                vendor,
                tab,
                record_id: Some(uuid::Uuid::new_v4()),
                ..CustomerForm::empty()
            };
            let mut harness = Harness::builder()
                .with_size(egui::vec2(900.0, 900.0))
                .build_ui_state(|ui, form: &mut CustomerForm| draw_customer(ui, form), form);
            harness.run();
            harness.get_by_label("Net due in").focus();
            harness.run();
            harness.get_by_label("Net due in").type_text("45");
            harness.run();
            assert_eq!(harness.state().field("Net days:"), "45");
        }
    }

    #[test]
    fn a_credit_limit_is_kept_in_cents() {
        let mut form = CustomerForm::empty();
        form.id = "SYN002".into();
        form.name = "Synthetic Buyer".into();
        form.set_field("Credit limit:", "2,500.00");
        assert_eq!(
            form.to_party().credit_limit,
            Some(Cents::from_cents(250_000))
        );
    }
}
