//! Receipts and Payments: the two windows that settle a customer or a vendor.
//!
//! Wording and field order come from captures p-258 (Receipts) and p-155
//! (Payments). The window shows the party's open documents; money is applied to
//! the oldest first, exactly as the store's `post_settlement` does.

use figtree_core::arap::Date;
use figtree_core::money::Cents;
use figtree_store::subledger::{DocumentKind, Settlement};
use serde::Deserialize;

/// Which of the two tabs the window is showing (capture p-558).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyTab {
    Invoices,
    Expenses,
}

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

/// The toolbar the reference's Payments window carries (capture p-558).
pub const TOOLBAR: [&str; 15] = [
    "Close",
    "New",
    "List",
    "Save",
    "Print",
    "Delete",
    "Recur",
    "Row",
    "Serial No",
    "Detail",
    "Journal",
    "Event",
    "Reports",
    "Attach",
    "Help",
];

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
    /// The reference's two tabs, and the discount account under the grid.
    pub apply_tab: ApplyTab,
    pub discount_account: String,
    /// The head of the reference's window: check number, the payee block and
    /// the memo (capture p-558).
    pub check_number: String,
    /// The Journal button opens Accounting Behind the Screens with its single
    /// Cash Disbursements Journal tab (capture p-624).
    pub journal_requested: bool,
    /// Recur opens Create Recurring Payments, Row opens its Add and Remove
    /// menu, Serial No refuses without a serialized line (captures p-583,
    /// p-609 and p-610 apply to this window too).
    pub recur_requested: bool,
    pub row_menu_open: bool,
    pub serial_requested: bool,
    pub memo: String,
    pub payee_name: String,
    pub address_1: String,
    pub address_2: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub prepayment: bool,
    /// The receipt window's own head: the deposit ticket's number, the receipt
    /// number, how the money came in, and the sales rep and tax under the grid
    /// (capture p-205).
    pub deposit_ticket_id: String,
    pub receipt_number: String,
    pub payment_method: String,
    pub sales_rep: String,
    pub sales_tax: String,
    pub close_requested: bool,
    pub list_requested: bool,
    /// The toolbar's Print opens Print Forms (capture p-575).
    pub print_requested: bool,
    /// The reference greys this tick; e-payments are a switched-off service.
    pub electronic_payment: bool,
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
            journal_requested: false,
            recur_requested: false,
            row_menu_open: false,
            serial_requested: false,
            cash_account,
            open: Vec::new(),
            apply_tab: ApplyTab::Invoices,
            discount_account: "6900".to_string(),
            check_number: String::new(),
            memo: String::new(),
            payee_name: String::new(),
            address_1: String::new(),
            address_2: String::new(),
            city: String::new(),
            state: String::new(),
            zip: String::new(),
            country: String::new(),
            prepayment: false,
            deposit_ticket_id: String::new(),
            receipt_number: String::new(),
            payment_method: "Check".to_string(),
            sales_rep: String::new(),
            sales_tax: "0.00".to_string(),
            close_requested: false,
            list_requested: false,
            print_requested: false,
            electronic_payment: false,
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

/// The amount spelled out to the left of the Dollars box, as the reference
/// prints it (capture p-569: "Five Hundred and 00/100").
pub fn amount_in_words(cents: Cents) -> String {
    const UNITS: [&str; 20] = [
        "Zero",
        "One",
        "Two",
        "Three",
        "Four",
        "Five",
        "Six",
        "Seven",
        "Eight",
        "Nine",
        "Ten",
        "Eleven",
        "Twelve",
        "Thirteen",
        "Fourteen",
        "Fifteen",
        "Sixteen",
        "Seventeen",
        "Eighteen",
        "Nineteen",
    ];
    const TENS: [&str; 10] = [
        "", "", "Twenty", "Thirty", "Forty", "Fifty", "Sixty", "Seventy", "Eighty", "Ninety",
    ];
    fn under_thousand(value: i64) -> String {
        if value == 0 {
            return "Zero".to_string();
        }
        let mut parts: Vec<String> = Vec::new();
        if value >= 100 {
            parts.push(format!("{} Hundred", UNITS[(value / 100) as usize]));
        }
        let rest = value % 100;
        if rest >= 20 {
            let tens = TENS[(rest / 10) as usize].to_string();
            let unit = rest % 10;
            if unit == 0 {
                parts.push(tens);
            } else {
                parts.push(format!("{tens} {}", UNITS[unit as usize]));
            }
        } else if rest > 0 {
            parts.push(UNITS[rest as usize].to_string());
        }
        parts.join(" ")
    }
    let whole = cents.cents() / 100;
    let fraction = cents.cents() % 100;
    let mut words = Vec::new();
    let millions = whole / 1_000_000;
    let thousands = (whole / 1_000) % 1_000;
    let units = whole % 1_000;
    if millions > 0 {
        words.push(format!("{} Million", under_thousand(millions)));
    }
    if thousands > 0 {
        words.push(format!("{} Thousand", under_thousand(thousands)));
    }
    if units > 0 || words.is_empty() {
        words.push(under_thousand(units));
    }
    format!("{} and {:02}/100", words.join(" "), fraction)
}

/// The Receipts window's own layout (capture p-205): the customer's ticket block
/// on the left, the reference and payment method in the middle, the cash account
/// on the right, then the two apply tabs, the revenue grid and its foot.
fn draw_receipt_body(ui: &mut egui::Ui, form: &mut SettlementForm) {
    // Three blocks across, their widths taken from capture p-205: the deposit
    // ticket and address, the reference and amount, the cash account.
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(300.0, 170.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.horizontal(|ui| {
                    ui.label("Deposit ticket ID:");
                    ui.add(
                        egui::TextEdit::singleline(&mut form.deposit_ticket_id)
                            .desired_width(110.0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Customer ID");
                    egui::ComboBox::from_id_salt("receipt-party")
                        .width(150.0)
                        .selected_text(form.party.clone())
                        .show_ui(ui, |ui| {
                            let name = form.party.clone();
                            let _ = ui.selectable_label(true, name);
                        });
                    let _ = ui.small_button("..");
                });
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut form.payee_name)
                            .hint_text("Name")
                            .desired_width(230.0),
                    );
                    for (hint, field) in [
                        ("Address Line 1", &mut form.address_1),
                        ("Address Line 2", &mut form.address_2),
                    ] {
                        ui.add(
                            egui::TextEdit::singleline(field)
                                .hint_text(hint)
                                .desired_width(230.0),
                        );
                    }
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut form.city)
                                .hint_text("City")
                                .desired_width(90.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut form.state)
                                .hint_text("St")
                                .desired_width(30.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut form.zip)
                                .hint_text("Zip")
                                .desired_width(60.0),
                        );
                    });
                    ui.add(
                        egui::TextEdit::singleline(&mut form.country)
                            .hint_text("Country")
                            .desired_width(230.0),
                    );
                });
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(215.0, 170.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                for (label, field, width) in [
                    ("Reference:", &mut form.reference, 130.0),
                    ("Receipt number:", &mut form.receipt_number, 130.0),
                    ("Date:", &mut form.date, 110.0),
                ] {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(egui::TextEdit::singleline(field).desired_width(width));
                            ui.label(label);
                        });
                    });
                }
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(
                                Cents::from_str_amount(form.amount.trim())
                                    .unwrap_or(Cents::ZERO)
                                    .display(),
                            )
                            .strong(),
                        );
                        ui.label("Receipt amount:");
                    });
                });
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("receipt-method")
                            .width(120.0)
                            .selected_text(form.payment_method.clone())
                            .show_ui(ui, |ui| {
                                for name in ["Check", "Cash", "Credit card"] {
                                    if ui.selectable_label(false, name).clicked() {
                                        form.payment_method = name.to_string();
                                    }
                                }
                            });
                        ui.label("Payment method:");
                    });
                });
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let mut ticked = false;
                        let _ = ui.checkbox(&mut ticked, "Use credit card swipe");
                        let _ = ui.button("Process Credit Card");
                    });
                });
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(185.0, 170.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_width(160.0);
                    ui.horizontal(|ui| {
                        ui.label("Cash account");
                        egui::ComboBox::from_id_salt("receipt-cash-account")
                            .width(120.0)
                            .selected_text(form.cash_account.clone())
                            .show_ui(ui, |ui| {
                                let name = form.cash_account.clone();
                                let _ = ui.selectable_label(true, name);
                            });
                    });
                    ui.add_space(40.0);
                    ui.label("Cash account balance");
                    ui.label("Uncalculated");
                });
            },
        );
    });
    ui.separator();
    let applied = Cents::from_str_amount(form.amount.trim()).unwrap_or(Cents::ZERO);
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut form.apply_tab,
            ApplyTab::Invoices,
            format!("Apply to Invoices: {}", applied.display()),
        );
        ui.selectable_value(
            &mut form.apply_tab,
            ApplyTab::Expenses,
            "Apply to Revenues: 0.00".to_string(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.checkbox(&mut form.prepayment, "Prepayment");
        });
    });
    // The grid scrolls sideways inside the window instead of widening it, as the
    // reference's grid stays inside its frame (capture p-205).
    egui::ScrollArea::horizontal()
        .id_salt("receipt-grid")
        .max_width(700.0)
        .show(ui, |ui| {
            if form.apply_tab == ApplyTab::Invoices {
                egui::Grid::new("receipt-open")
                    .num_columns(7)
                    .striped(true)
                    .show(ui, |ui| {
                        for heading in [
                            "Invoice",
                            "Date Due",
                            "Amount Due",
                            "Description",
                            "Discount",
                            "Amount Paid",
                            "Pay",
                        ] {
                            ui.strong(heading);
                        }
                        ui.end_row();
                        for document in &form.open {
                            ui.label(document.number.clone());
                            ui.label(document.due.clone());
                            ui.label(document.outstanding.display());
                            ui.label(String::new());
                            ui.label(String::new());
                            ui.label(document.outstanding.display());
                            ui.label("");
                            ui.end_row();
                        }
                    });
            } else {
                // The revenues grid carries the item and its price (capture p-205).
                egui::Grid::new("receipt-revenues")
                    .num_columns(7)
                    .striped(true)
                    .show(ui, |ui| {
                        for heading in [
                            "Quantity",
                            "Item",
                            "Description",
                            "Unit Price",
                            "Tax",
                            "Amount",
                            "Job",
                        ] {
                            ui.strong(heading);
                        }
                        ui.end_row();
                        for _ in 1..=3 {
                            for _ in 0..7 {
                                let mut blank = String::new();
                                ui.add(egui::TextEdit::singleline(&mut blank).desired_width(60.0));
                            }
                            ui.end_row();
                        }
                    });
            }
        });
    ui.horizontal(|ui| {
        ui.label("Sales rep:");
        ui.add(egui::TextEdit::singleline(&mut form.sales_rep).desired_width(110.0));
        let _ = ui.small_button("Q");
        // The foot's right side carries the tax rate and its amount
        // (capture p-205).
        // Two labels share the words "Sales tax": the tax code's box and the
        // amount it works out to (capture p-205).
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(form.sales_tax.clone());
            ui.label("Sales tax:");
            ui.add(
                egui::TextEdit::singleline(&mut form.sales_tax)
                    .desired_width(90.0)
                    .id(egui::Id::new("receipt-sales-tax-code")),
            );
            ui.label("Sales tax:");
        });
    });
    if let Some(error) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error.clone());
    }
    // The reference's grid area is taller than the rows it holds, so the window
    // keeps its captured height (p-205) instead of shrinking to the content.
    ui.allocate_space(egui::vec2(0.0, 110.0));
}

pub fn draw_settlement(ui: &mut egui::Ui, form: &mut SettlementForm) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            // Attach alone is greyed on this window (capture p-623).
            let enabled = !matches!(caption, "Attach");
            if ui
                .add_enabled(enabled, egui::Button::new(caption))
                .clicked()
            {
                match caption {
                    "Close" => form.close_requested = true,
                    "Save" => form.save_requested = true,
                    "List" => form.list_requested = true,
                    "Print" => form.print_requested = true,
                    "New" => *form = SettlementForm::new(form.kind, form.cash_account.clone()),
                    "Recur" => form.recur_requested = true,
                    "Row" => form.row_menu_open = !form.row_menu_open,
                    "Serial No" => form.serial_requested = true,
                    "Journal" => form.journal_requested = true,
                    _ => {}
                }
            }
        }
    });
    if form.kind == Kind::Receipt {
        draw_receipt_body(ui, form);
        return;
    }
    // Payments face the window as a check: the vendor and payee on the left, the
    // cash account box on the right (capture p-623).
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(585.0, 175.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.add_enabled_ui(false, |ui| {
                    ui.checkbox(&mut form.electronic_payment, "Electronic payment");
                });
                ui.horizontal(|ui| {
                    ui.label("Vendor ID");
                    egui::ComboBox::from_id_salt("payment-vendor")
                        .width(16.0)
                        .selected_text("")
                        .show_ui(ui, |_ui| {});
                    ui.add(egui::TextEdit::singleline(&mut form.party).desired_width(170.0));
                    let _ = ui.button("..");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut form.check_number).desired_width(70.0),
                        );
                        ui.label("Check number:");
                    });
                });
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut form.amount).desired_width(90.0));
                        ui.label("$");
                        ui.label(amount_in_words(
                            Cents::from_str_amount(form.amount.trim()).unwrap_or(Cents::ZERO),
                        ));
                        ui.label("Dollars");
                        ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(80.0));
                        ui.label("Date:");
                    });
                });
                ui.horizontal_top(|ui| {
                    ui.label("Pay to the\norder of:");
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("payment-mail-to")
                                    .width(120.0)
                                    .selected_text("Mail To")
                                    .show_ui(ui, |ui| {
                                        let _ = ui.selectable_label(true, "Mail To");
                                    });
                            });
                            for (hint, field) in [
                                ("Name", &mut form.payee_name),
                                ("Address Line 1", &mut form.address_1),
                                ("Address Line 2", &mut form.address_2),
                            ] {
                                ui.add(
                                    egui::TextEdit::singleline(field)
                                        .hint_text(hint)
                                        .desired_width(190.0),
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
                                    .desired_width(190.0),
                            );
                        });
                    });
                    ui.vertical(|ui| {
                        ui.add_space(48.0);
                        ui.horizontal(|ui| {
                            ui.label("Memo:");
                            ui.add(egui::TextEdit::singleline(&mut form.memo).desired_width(230.0));
                        });
                    });
                });
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(210.0, 175.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.label("Cash account");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(&form.cash_account_number);
                            let _ = ui.button("..");
                        });
                        ui.label(&form.cash_account);
                    });
                });
                ui.add_space(40.0);
                ui.label("Cash account balance");
                ui.label("Uncalculated");
            },
        );
    });
    ui.separator();
    let applied = Cents::from_str_amount(form.amount.trim()).unwrap_or(Cents::ZERO);
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut form.apply_tab,
            ApplyTab::Invoices,
            format!("Apply to Invoices: {}", applied.display()),
        );
        ui.selectable_value(
            &mut form.apply_tab,
            ApplyTab::Expenses,
            "Apply to Expenses: 0.00".to_string(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.checkbox(&mut form.prepayment, "Prepayment");
        });
    });
    if form.apply_tab == ApplyTab::Invoices {
        egui::Grid::new("settlement-open")
            .num_columns(7)
            .striped(true)
            .show(ui, |ui| {
                for heading in [
                    "Invoice",
                    "Date Due",
                    "Amount Due",
                    "Description",
                    "Discount",
                    "Amount Paid",
                    "Pay",
                ] {
                    ui.strong(heading);
                }
                ui.end_row();
                for document in &form.open {
                    ui.label(document.number.clone());
                    ui.label(document.due.clone());
                    ui.label(document.outstanding.display());
                    ui.label(String::new());
                    ui.label(String::new());
                    ui.label(document.outstanding.display());
                    ui.label("");
                    ui.end_row();
                }
            });
    } else {
        egui::Grid::new("settlement-expenses")
            .num_columns(7)
            .striped(true)
            .show(ui, |ui| {
                for heading in [
                    "Quantity",
                    "Item",
                    "Description",
                    "GL Account",
                    "Unit Price",
                    "Amount",
                    "Job",
                ] {
                    ui.strong(heading);
                }
                ui.end_row();
            });
    }
    ui.horizontal(|ui| {
        ui.label("Discount account");
        ui.text_edit_singleline(&mut form.discount_account);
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
    fn the_head_of_the_window_starts_empty_as_the_capture_shows() {
        let form = super::SettlementForm::new(super::Kind::Payment, "Checking Account".into());
        assert_eq!(form.check_number, "");
        assert_eq!(form.memo, "");
        assert!(!form.prepayment);
        assert!(!form.electronic_payment);
        assert_eq!(form.discount_account, "6900");
    }

    #[test]
    fn the_dollar_amount_is_written_out_as_the_reference_writes_it() {
        use figtree_core::money::Cents;
        assert_eq!(
            super::amount_in_words(Cents::from_cents(50_000)),
            "Five Hundred and 00/100"
        );
        assert_eq!(
            super::amount_in_words(Cents::from_cents(123_456)),
            "One Thousand Two Hundred Thirty Four and 56/100"
        );
        assert_eq!(super::amount_in_words(Cents::ZERO), "Zero and 00/100");
    }

    #[test]
    fn the_two_windows_label_the_party_differently() {
        assert_eq!(Kind::Receipt.party_label(), "Customer ID");
        assert_eq!(Kind::Payment.party_label(), "Vendor ID");
        assert_eq!(Kind::Receipt.title(), "Receipts");
        assert_eq!(Kind::Payment.title(), "Payments");
    }
}
