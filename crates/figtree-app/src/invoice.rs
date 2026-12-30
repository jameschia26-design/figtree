//! Sales invoice and purchase windows. Columns, captions and totals follow the
//! captured reference (`spec/screens/sales-invoice.json`, `purchase-invoice.json`).
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{Date, Document, Terms};
use figtree_core::money::Cents;
use figtree_core::posting::PostingAccounts;
use figtree_core::sales_tax::TaxBreakdown;
use figtree_store::subledger::{DocumentKind, DocumentRecord};
use uuid::Uuid;

/// The two windows differ in a handful of columns and buttons; one model serves
/// both, as the reference does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Sales,
    Purchase,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Kind::Sales => "Sales/Invoicing",
            Kind::Purchase => "Purchases/Receive Inventory",
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Kind::Sales => "Invoice",
            Kind::Purchase => "Purchase",
        }
    }

    pub fn banner(self) -> &'static str {
        match self {
            Kind::Sales => "Apply to Sales: 0.00",
            Kind::Purchase => "Apply to Purchases: 0.00",
        }
    }

    pub fn toolbar(self) -> Vec<&'static str> {
        match self {
            Kind::Sales => vec![
                "Close",
                "New",
                "List",
                "Save",
                "Print",
                "E-mail",
                "Delete",
                "Recur",
                "Broadcast",
                "Row",
                "Serial No",
                "Note",
                "Journal",
                "Event",
                "Layout",
                "Reports",
                "Attach",
                "Help",
            ],
            Kind::Purchase => vec![
                "Close",
                "New",
                "List",
                "Save",
                "Delete",
                "Recur",
                "Row",
                "Serial No",
                "Note",
                "Journal",
                "Event",
                "Layout",
                "Reports",
                "Attach",
                "Help",
            ],
        }
    }

    /// The line grid: the invoice collects Tax where the purchase collects a GL
    /// account (capture p-160 against p-161).
    pub fn columns(self) -> Vec<&'static str> {
        match self {
            Kind::Sales => vec![
                "Quantity",
                "Item",
                "Description",
                "Unit Price",
                "Tax",
                "Amount",
                "Job",
            ],
            Kind::Purchase => vec![
                "Quantity",
                "Item",
                "Description",
                "GL Account",
                "Unit Price",
                "Amount",
                "Job",
            ],
        }
    }
}

/// One line of the grid. Every number stays as typed text until it can be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    pub quantity: String,
    pub item: String,
    pub description: String,
    pub unit_price: String,
    pub third: String,
}

impl Line {
    fn qty(&self) -> i64 {
        parse_units(&self.quantity).unwrap_or(0)
    }

    fn price(&self) -> Cents {
        Cents::from_str_amount(&self.unit_price).unwrap_or(Cents::ZERO)
    }

    /// Quantity times unit price, in cents. A quantity with decimals is read as
    /// hundredths, the way the grid shows it.
    pub fn amount(&self) -> Cents {
        Cents::from_cents(self.qty().saturating_mul(self.price().cents()) / 100)
    }

    pub fn is_blank(&self) -> bool {
        self.item.trim().is_empty()
            && self.description.trim().is_empty()
            && self.quantity.trim().is_empty()
            && self.unit_price.trim().is_empty()
    }
}

fn parse_units(text: &str) -> Option<i64> {
    let cleaned: String = text.chars().filter(|c| *c != ',').collect();
    let (whole, fraction) = match cleaned.split_once('.') {
        Some((w, f)) => (w, f),
        None => (cleaned.as_str(), ""),
    };
    let whole: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let mut fraction = fraction.to_string();
    fraction.truncate(2);
    while fraction.len() < 2 {
        fraction.push('0');
    }
    Some(whole * 100 + fraction.parse::<i64>().ok()?)
}

/// Header and lines of one invoice or purchase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceForm {
    pub kind: Kind,
    pub party: String,
    pub date: String,
    pub number: String,
    pub customer_po: String,
    /// The purchase window's own two order references (capture p-161).
    pub customer_so: String,
    pub customer_invoice: String,
    pub ship_via: String,
    pub ship_date: String,
    pub terms: String,
    pub sales_rep: String,
    pub ap_account: String,
    /// The Ship To box beside the bill-to name (capture p-657).
    pub ship_to: String,
    /// The Ship To button asks for the address editor (IDDLG_SOSHIPTO).
    pub ship_to_requested: bool,
    pub ship_address1: String,
    pub ship_address2: String,
    pub ship_city: String,
    pub ship_state: String,
    pub ship_zip: String,
    pub ship_country: String,
    pub drop_ship: bool,
    pub waiting_on_bill: bool,
    pub lines: Vec<Line>,
    pub tax: String,
    pub freight: String,
    pub other_credits: String,
    pub paid: String,
    pub error: Option<String>,
    pub save_requested: bool,
    /// The List button was pressed; the shell opens the matching list window.
    pub list_requested: bool,
    /// The Journal button opens Accounting Behind the Screens (p-589) and Note
    /// opens its window (p-588).
    pub journal_requested: bool,
    pub note_requested: bool,
    /// The Event button opens Create Event (capture p-591).
    pub event_requested: bool,
    /// The Recur button opens Create Recurring Purchases or Payments
    /// (captures p-601 and p-583).
    pub recur_requested: bool,
    /// The Serial No button refuses when no serialized line is selected
    /// (captures p-571 and p-610).
    pub serial_requested: bool,
    /// Print and E-mail both want the customer first (captures p-627 and
    /// p-628).
    pub print_requested: bool,
    pub email_requested: bool,
    /// Broadcast wants line items first (capture p-629).
    pub broadcast_requested: bool,
    /// The Terms lookup opens Terms Information (capture p-636).
    pub terms_lookup_requested: bool,
    /// The Row button's little menu: Add and Remove (capture p-609).
    pub row_menu_open: bool,
    /// The Layout button's menu: a ticked Predefined Standard and Customize
    /// Purchase Layout (capture p-612).
    pub layout_menu_open: bool,
    pub customize_layout_requested: bool,
    /// The Reports menu (capture p-611) and the entry chosen from it.
    pub reports_menu_open: bool,
    pub report_chosen: Option<String>,
    pub close_requested: bool,
}

impl Default for InvoiceForm {
    fn default() -> Self {
        Self::new(Kind::Sales)
    }
}

impl InvoiceForm {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            party: String::new(),
            date: figtree_core::arap::Date::today().us_long(),
            number: String::new(),
            customer_po: String::new(),
            customer_so: String::new(),
            customer_invoice: String::new(),
            ship_via: "Airborne".into(),
            ship_date: String::new(),
            terms: String::new(),
            sales_rep: String::new(),
            ap_account: "2000".into(),
            ship_to: String::new(),
            ship_to_requested: false,
            ship_address1: String::new(),
            ship_address2: String::new(),
            ship_city: String::new(),
            ship_state: String::new(),
            ship_zip: String::new(),
            ship_country: String::new(),
            drop_ship: false,
            waiting_on_bill: false,
            // The reference opens on one line (capture p-160).
            lines: vec![Line::default()],
            tax: String::new(),
            freight: String::new(),
            other_credits: String::new(),
            paid: String::new(),
            error: None,
            save_requested: false,
            list_requested: false,
            journal_requested: false,
            note_requested: false,
            event_requested: false,
            recur_requested: false,
            serial_requested: false,
            print_requested: false,
            email_requested: false,
            broadcast_requested: false,
            terms_lookup_requested: false,
            row_menu_open: false,
            layout_menu_open: false,
            customize_layout_requested: false,
            reports_menu_open: false,
            report_chosen: None,
            close_requested: false,
        }
    }

    fn money(text: &str) -> Cents {
        Cents::from_str_amount(text).unwrap_or(Cents::ZERO)
    }

    pub fn line_total(&self) -> Cents {
        self.lines
            .iter()
            .filter(|l| !l.is_blank())
            .fold(Cents::ZERO, |sum, l| sum + l.amount())
    }

    /// Invoice total as the footer shows it: lines plus tax and freight, less
    /// other applied credits.
    pub fn invoice_total(&self) -> Cents {
        self.line_total() + Self::money(&self.tax) + Self::money(&self.freight)
            - Self::money(&self.other_credits)
    }

    pub fn net_due(&self) -> Cents {
        self.invoice_total() - Self::money(&self.paid)
    }

    /// A window cannot be saved without a party and at least one line.
    pub fn validate(&self) -> Result<(), String> {
        let party = if self.kind == Kind::Sales {
            "Customer ID"
        } else {
            "Vendor ID"
        };
        if self.party.trim().is_empty() {
            return Err(format!(
                "You must enter a value in the {party} field before continuing."
            ));
        }
        if self.lines.iter().all(Line::is_blank) {
            return Err("You must enter at least one line before continuing.".to_string());
        }
        if self.date.trim().is_empty() {
            return Err("You must enter a value in the Date field before continuing.".to_string());
        }
        Ok(())
    }
}

/// Draws the window in the reference's arrangement: toolbar, party block, the
/// two header rows, the line grid and the footer totals.
impl InvoiceForm {
    /// The Ship To box's Copy button: the bill-to name goes into the ship-to box
    /// when it is empty (capture p-657 shows the two side by side).
    pub fn copy_ship_to(&mut self) {
        if self.ship_to.trim().is_empty() {
            self.ship_to = self.party.clone();
        }
    }

    /// The Row menu's Add: one more blank line (capture p-609).
    pub fn add_row(&mut self) {
        self.lines.push(Line::default());
    }

    /// The Row menu's Remove: the last line goes.
    pub fn remove_row(&mut self) {
        self.lines.pop();
    }
}

/// The Reports menu a sales window carries (capture p-626).
pub const SALES_REPORTS: [&str; 6] = [
    "Customer Transaction History",
    "Customer Ledgers",
    "Items Sold to Customers",
    "Job Ledger",
    "Serial Number History Report",
    "Unbilled Job Expense",
];

/// The Reports menu a purchase window carries (capture p-611).
pub const PURCHASE_REPORTS: [&str; 6] = [
    "Buyer Report",
    "Inventory Stock Status Report",
    "Items Purchased from Vendors",
    "Job Ledger",
    "Vendor Ledgers",
    "Vendor Transaction History",
];

pub fn draw_invoice(ui: &mut egui::Ui, form: &mut InvoiceForm) {
    ui.horizontal(|ui| {
        for caption in form.kind.toolbar() {
            // The reference greys Attach alone (capture p-598); Note, Event,
            // Serial No and Layout all answer.
            let enabled = !matches!(caption, "Attach");
            if ui
                .add_enabled(enabled, egui::Button::new(caption))
                .clicked()
            {
                match caption {
                    "Close" => form.close_requested = true,
                    "Save" => form.save_requested = true,
                    "New" => *form = InvoiceForm::new(form.kind),
                    "List" => form.list_requested = true,
                    "Journal" => form.journal_requested = true,
                    "Note" => form.note_requested = true,
                    "Event" => form.event_requested = true,
                    "Recur" => form.recur_requested = true,
                    "Serial No" => form.serial_requested = true,
                    "Print" => form.print_requested = true,
                    "E-mail" => form.email_requested = true,
                    "Broadcast" => form.broadcast_requested = true,
                    "Row" => form.row_menu_open = !form.row_menu_open,
                    "Layout" => form.layout_menu_open = !form.layout_menu_open,
                    "Reports" => form.reports_menu_open = !form.reports_menu_open,
                    _ => {}
                }
            }
        }
    });
    if form.reports_menu_open {
        let reports = if form.kind == Kind::Purchase {
            &PURCHASE_REPORTS[..]
        } else {
            &SALES_REPORTS[..]
        };
        ui.horizontal_wrapped(|ui| {
            for name in reports.iter().copied() {
                if ui.button(name).clicked() {
                    form.report_chosen = Some(name.to_string());
                    form.reports_menu_open = false;
                }
            }
        });
    }
    if form.layout_menu_open {
        ui.horizontal(|ui| {
            if form.kind == Kind::Purchase {
                ui.label("Predefined Standard");
            } else {
                // A sales window offers three ready layouts (capture p-615).
                for layout in ["Predefined>Product", "Predefined>Service", "Professional"] {
                    let _ = ui.button(layout);
                }
            }
            let customize = if form.kind == Kind::Purchase {
                "Customize Purchase Layout"
            } else {
                "Customize Invoice Layout"
            };
            if ui.button(customize).clicked() {
                form.customize_layout_requested = true;
                form.layout_menu_open = false;
            }
        });
    }
    if form.row_menu_open {
        ui.horizontal(|ui| {
            if ui.button("Add").clicked() {
                form.add_row();
                form.row_menu_open = false;
            }
            if ui.button("Remove").clicked() {
                form.remove_row();
                form.row_menu_open = false;
            }
        });
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.small_button(">");
            let _ = ui.small_button("<");
            ui.label(egui::RichText::new(form.kind.caption()).size(15.0));
        });
    });
    ui.horizontal(|ui| {
        let party = if form.kind == Kind::Sales {
            "Customer ID:"
        } else {
            "Vendor ID:"
        };
        ui.label(party);
        ui.add(egui::TextEdit::singleline(&mut form.party).desired_width(120.0));
        ui.separator();
        ui.label("Date:");
        ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(80.0));
        ui.label("Invoice No.");
        ui.add(egui::TextEdit::singleline(&mut form.number).desired_width(90.0));
    });
    // The reference keeps Drop ship (and, on a purchase, Waiting on bill) in
    // the right-hand column (captures p-160 and p-161).
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.checkbox(&mut form.drop_ship, "Drop ship");
            if form.kind == Kind::Purchase {
                ui.checkbox(&mut form.waiting_on_bill, "Waiting on bill");
            }
        });
    });
    // A purchase prints its own header order: the two customer references,
    // then Terms, Ship via and the A/P account (capture p-161).
    ui.horizontal(|ui| {
        if form.kind == Kind::Sales {
            ui.label("Customer PO");
            ui.add(egui::TextEdit::singleline(&mut form.customer_po).desired_width(80.0));
            ui.label("Ship via");
            ui.add(egui::TextEdit::singleline(&mut form.ship_via).desired_width(90.0));
            ui.label("Terms");
            ui.add(egui::TextEdit::singleline(&mut form.terms).desired_width(70.0));
            ui.label("Sales rep");
            ui.add(egui::TextEdit::singleline(&mut form.sales_rep).desired_width(90.0));
        } else {
            ui.label("Customer SO No.");
            ui.add(egui::TextEdit::singleline(&mut form.customer_so).desired_width(80.0));
            ui.label("Customer Invoice No.");
            ui.add(egui::TextEdit::singleline(&mut form.customer_invoice).desired_width(80.0));
            ui.label("Terms");
            ui.add(egui::TextEdit::singleline(&mut form.terms).desired_width(60.0));
            ui.label("Ship via");
            ui.add(egui::TextEdit::singleline(&mut form.ship_via).desired_width(80.0));
            ui.label("A/P account");
            ui.add(egui::TextEdit::singleline(&mut form.ap_account).desired_width(60.0));
        }
    });
    // Bill to sits at the left with Copy beneath it; Ship to is its own boxed
    // block on the right (capture p-160).
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label(if form.kind == Kind::Sales {
                "Bill to:"
            } else {
                "Remit to:"
            });
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.add_sized(egui::vec2(270.0, 86.0), egui::Label::new(""));
            });
            if ui.button("Copy").clicked() {
                form.copy_ship_to();
            }
        });
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Ship To:");
                if ui.small_button("..").clicked() {
                    form.ship_to_requested = true;
                }
            });
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut form.ship_to).desired_width(150.0));
                });
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut form.ship_address1).desired_width(150.0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut form.ship_address2).desired_width(150.0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut form.ship_city).desired_width(90.0));
                    ui.add(egui::TextEdit::singleline(&mut form.ship_state).desired_width(30.0));
                    ui.add(egui::TextEdit::singleline(&mut form.ship_zip).desired_width(60.0));
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut form.ship_country).desired_width(150.0));
                });
            });
        });
    });
    // The banner already prints "Apply to Sales: 0.00" / "Apply to Purchases:
    // 0.00"; the reference puts the order box under it (p-160, p-161).
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label(if form.kind == Kind::Sales {
            "Apply to Sales Order: 0.00"
        } else {
            "Apply to Purchase Order: 0.00"
        });
    });
    ui.separator();
    ui.label(form.kind.banner());
    let columns = form.kind.columns();
    egui::Grid::new(("invoice", form.kind.caption()))
        .striped(true)
        .show(ui, |ui| {
            for column in &columns {
                ui.strong(*column);
            }
            ui.end_row();
            for line in form.lines.iter_mut() {
                ui.add(egui::TextEdit::singleline(&mut line.quantity).desired_width(50.0));
                ui.add(egui::TextEdit::singleline(&mut line.item).desired_width(70.0));
                ui.add(egui::TextEdit::singleline(&mut line.description).desired_width(180.0));
                // Unit Price comes before Tax on a sale, but after GL Account on
                // a purchase, as `Kind::columns` heads them.
                let price = (&mut line.unit_price, 70.0);
                let third = (&mut line.third, 50.0);
                let fields = match form.kind {
                    Kind::Sales => [price, third],
                    Kind::Purchase => [third, price],
                };
                for (field, width) in fields {
                    ui.add(egui::TextEdit::singleline(field).desired_width(width));
                }
                ui.label(line.amount().display());
                ui.label("");
                ui.end_row();
            }
        });
    if form.kind == Kind::Sales {
        ui.checkbox(&mut false, "Apply tickets/expenses");
    }
    ui.separator();
    // The reference prints the totals in two columns (capture p-160).
    egui::Grid::new(("invoice-totals", form.kind.caption())).show(ui, |ui| {
        if form.kind == Kind::Sales {
            ui.label("Sales tax:");
            ui.add(egui::TextEdit::singleline(&mut form.tax).desired_width(70.0));
            ui.label("");
            ui.label("");
            ui.label("");
            ui.end_row();
            ui.label("Freight:");
            ui.add(egui::TextEdit::singleline(&mut form.freight).desired_width(70.0));
            ui.label("");
            ui.label("Invoice total");
            ui.label(form.invoice_total().display());
            ui.end_row();
        } else {
            ui.label("");
            ui.label("");
            ui.label("");
            ui.label("Invoice total");
            ui.label(form.invoice_total().display());
            ui.end_row();
        }
        ui.label(if form.kind == Kind::Sales {
            "Other applied credits"
        } else {
            "Other payments and credits"
        });
        ui.add(egui::TextEdit::singleline(&mut form.other_credits).desired_width(70.0));
        ui.label("");
        ui.label(if form.kind == Kind::Sales {
            "Amount paid at sale"
        } else {
            "Amount paid at purchase"
        });
        ui.add(egui::TextEdit::singleline(&mut form.paid).desired_width(70.0));
        ui.end_row();
        ui.label("");
        ui.label("");
        ui.label("");
        ui.label("Net due");
        ui.label(form.net_due().display());
        ui.end_row();
    });
    if let Some(error) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x9b, 0x1c, 0x1c), error);
    }
}

/// Refuses a line whose GL account is not in the chart, with the reference's
/// own box wording (capture p-164). A blank column is left alone: the reference
/// falls back to the vendor's expense account.
pub fn unknown_account(chart: &Chart, lines: &[Line]) -> Option<String> {
    for line in lines.iter().filter(|l| !l.is_blank()) {
        let account = line.third.trim();
        if account.is_empty() {
            continue;
        }
        if chart.get(account).is_none() {
            return Some(format!(
                "The GL Account ID [{account}] does not exist. Select Set Up to create this GL account record."
            ));
        }
    }
    None
}

/// Reads the date as the window shows it (`M/D/YY` or `M/D/YYYY`); a two-digit
/// year belongs to this century, as the reference assumes.
pub fn parse_window_date(text: &str) -> Option<Date> {
    let mut parts = text.split(['/', '-']);
    let month: u8 = parts.next()?.trim().parse().ok()?;
    let day: u8 = parts.next()?.trim().parse().ok()?;
    let year_text = parts.next()?.trim();
    let year: i32 = year_text.parse().ok()?;
    let year = if year_text.len() <= 2 {
        2000 + year
    } else {
        year
    };
    Date::parse(&format!("{year:04}-{month:02}-{day:02}")).ok()
}

/// First account of each type, the way the reference's default accounts are
/// chosen when a company is created. A missing account is a refusal, never a
/// made-up number: a journal posted to an account the chart does not hold would
/// vanish from every report.
pub fn posting_accounts(chart: &Chart) -> Result<PostingAccounts, String> {
    let pick = |kind: AccountType, what: &str| {
        chart
            .accounts()
            .iter()
            .find(|a| a.kind == kind && !a.inactive)
            .map(|a| a.number.clone())
            .ok_or_else(|| {
                format!(
                    "The {what} account is not in the chart of accounts. Add it before posting."
                )
            })
    };
    Ok(PostingAccounts {
        accounts_receivable: pick(AccountType::AccountsReceivable, "Accounts Receivable")?,
        accounts_payable: pick(AccountType::AccountsPayable, "Accounts Payable")?,
        sales: pick(AccountType::Income, "income")?,
        sales_tax: pick(AccountType::OtherCurrentLiabilities, "sales tax")?,
        purchases: pick(AccountType::CostOfSales, "cost of sales")?,
        inventory: pick(AccountType::Inventory, "inventory")?,
        cost_of_sales: pick(AccountType::CostOfSales, "cost of sales")?,
        bank: pick(AccountType::Cash, "cash")?,
        discounts: pick(AccountType::Income, "income")?,
        inventory_adjustment: pick(AccountType::CostOfSales, "cost of sales")?,
    })
}

impl InvoiceForm {
    /// The document this window would post, dated by its own Date field.
    pub fn to_document(&self, party: Uuid, terms: &Terms) -> Result<DocumentRecord, String> {
        let date = parse_window_date(self.date.trim())
            .ok_or_else(|| format!("{:?} is not a valid M/D/YY date", self.date.trim()))?;
        let kind = match self.kind {
            Kind::Sales => DocumentKind::Invoice,
            Kind::Purchase => DocumentKind::Bill,
        };
        Ok(DocumentRecord {
            number: self.number.trim().to_string(),
            document: Document::new(party, date, terms, self.invoice_total()),
            kind,
            terms: *terms,
        })
    }

    /// The tax split of this window; the fixture carries no tax codes, so the
    /// tax box is reported as untaxed unless a figure was typed.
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

    /// Posting uses the net of the lines, so tax is carried by the split above
    /// rather than counted twice.
    pub fn net_for_posting(&self) -> Cents {
        self.line_total() + Self::money(&self.freight) - Self::money(&self.other_credits)
    }
}

#[cfg(test)]
mod account_tests {
    use super::*;
    use figtree_core::account::AccountType;

    #[test]
    fn an_account_the_chart_does_not_hold_is_named_in_the_refusal() {
        let mut chart = Chart::default();
        chart
            .add(Chart::new_account(
                "5000",
                "Cost of Sales",
                AccountType::CostOfSales,
            ))
            .unwrap();
        let mut line = Line {
            quantity: "4".into(),
            unit_price: "125.00".into(),
            third: "5000".into(),
            ..Line::default()
        };
        assert!(unknown_account(&chart, std::slice::from_ref(&line)).is_none());
        line.third = "125.00".into();
        assert_eq!(
            unknown_account(&chart, std::slice::from_ref(&line)).as_deref(),
            Some("The GL Account ID [125.00] does not exist. Select Set Up to create this GL account record.")
        );
        line.third = String::new();
        assert!(unknown_account(&chart, std::slice::from_ref(&line)).is_none());
    }
}

#[cfg(test)]
mod tests {
    /// The purchase window's starting values, as the reference shows them.
    fn form_defaults() -> InvoiceForm {
        InvoiceForm::new(Kind::Purchase)
    }

    use super::*;

    #[test]
    fn the_two_windows_keep_their_own_columns_and_buttons() {
        assert!(Kind::Sales.columns().contains(&"Tax"));
        assert!(!Kind::Sales.columns().contains(&"GL Account"));
        assert!(Kind::Purchase.columns().contains(&"GL Account"));
        assert!(Kind::Sales.toolbar().contains(&"Print"));
        assert!(!Kind::Purchase.toolbar().contains(&"Print"));
        assert_eq!(Kind::Sales.caption(), "Invoice");
        assert_eq!(Kind::Purchase.caption(), "Purchase");
        assert_eq!(form_defaults().ap_account, "2000");
        assert_eq!(form_defaults().ship_via, "Airborne");
        assert!(!form_defaults().waiting_on_bill);
        assert!(form_defaults().customer_so.is_empty());
    }

    #[test]
    fn each_line_field_is_drawn_under_its_own_heading() {
        use egui::accesskit::Role;
        use egui_kittest::{kittest::Queryable, Harness};
        for (kind, third) in [(Kind::Sales, "Tax"), (Kind::Purchase, "GL Account")] {
            let mut form = InvoiceForm::new(kind);
            form.lines[0].unit_price = "625.00".into();
            form.lines[0].third = "4000".into();
            let mut harness = Harness::builder()
                .with_size(egui::vec2(1600.0, 1200.0))
                .build_ui_state(|ui, form: &mut InvoiceForm| draw_invoice(ui, form), form);
            harness.run();
            for (heading, value) in [("Unit Price", "625.00"), (third, "4000")] {
                let heading_rect = harness.get_by_label(heading).rect();
                let field_rect = harness
                    .get_all_by_role(Role::TextInput)
                    .find(|field| field.value().as_deref() == Some(value))
                    .expect("line field")
                    .rect();
                assert!(field_rect.top() >= heading_rect.center().y, "{heading}");
                let x = heading_rect.left() + 4.0;
                assert!(field_rect.x_range().contains(x), "{kind:?} {heading}");
            }
        }
    }

    #[test]
    fn line_amounts_follow_quantity_times_price() {
        let mut line = Line {
            quantity: "3".into(),
            unit_price: "1,250.50".into(),
            ..Line::default()
        };
        assert_eq!(line.amount(), Cents::from_cents(375_150));
        line.quantity = "2.5".into();
        line.unit_price = "10.00".into();
        assert_eq!(line.amount(), Cents::from_cents(2_500));
    }

    #[test]
    fn totals_add_tax_and_freight_and_deduct_credits_and_payment() {
        let mut form = InvoiceForm::new(Kind::Sales);
        form.lines[0] = Line {
            quantity: "2".into(),
            item: "SYN-1".into(),
            description: "Synthetic item".into(),
            unit_price: "500.00".into(),
            third: "1".into(),
        };
        form.tax = "60.00".into();
        form.freight = "15.00".into();
        form.other_credits = "5.00".into();
        form.paid = "100.00".into();
        assert_eq!(form.line_total(), Cents::from_cents(100_000));
        assert_eq!(form.invoice_total(), Cents::from_cents(107_000));
        assert_eq!(form.net_due(), Cents::from_cents(97_000));
    }

    #[test]
    fn the_ship_to_box_starts_blank_and_copies_the_bill_to_name() {
        let mut form = InvoiceForm::new(Kind::Sales);
        assert!(form.ship_to.is_empty());
        assert!(form.ship_address1.is_empty());
        form.party = "SYN-C1".into();
        form.copy_ship_to();
        assert_eq!(form.ship_to, "SYN-C1");
        form.ship_to = "Warehouse".into();
        form.copy_ship_to();
        assert_eq!(
            form.ship_to, "Warehouse",
            "a typed ship-to is never overwritten"
        );
    }

    #[test]
    fn a_window_needs_a_party_a_date_and_one_line() {
        let mut form = InvoiceForm::new(Kind::Purchase);
        assert!(form.validate().is_err());
        form.party = "SYN-VENDOR".into();
        form.date = "12/31/26".into();
        form.lines[0].description = "Synthetic purchase".into();
        form.lines[0].quantity = "1".into();
        form.lines[0].unit_price = "10.00".into();
        assert!(form.validate().is_ok());
    }
}
