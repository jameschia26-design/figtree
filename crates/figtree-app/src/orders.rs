//! Purchase Orders, Sales Orders, Quotes and Proposals.
//!
//! One form serves all four because the reference's four windows differ only in
//! wording and in which boxes they show; each difference is a field on
//! [`OrderKind`] with the capture it came from. Orders and quotes are not
//! journals, so nothing here posts: they are saved as documents until they are
//! turned into an invoice or a bill.

use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderKind {
    PurchaseOrder,
    SalesOrder,
    Quote,
    Proposal,
}

impl OrderKind {
    /// The four kinds, in the order the Tasks menu lists them.
    pub const ALL: [Self; 4] = [
        Self::Quote,
        Self::SalesOrder,
        Self::Proposal,
        Self::PurchaseOrder,
    ];

    /// Window and document caption. Capture p-213 / p-210 / p-211 / p-212.
    pub fn caption(self) -> &'static str {
        match self {
            Self::PurchaseOrder => "Purchase Order",
            Self::SalesOrder => "Sales Order",
            Self::Quote => "Quote",
            Self::Proposal => "Proposal",
        }
    }

    /// The window's own title, which is the plural the Tasks menu uses
    /// (capture p-658: "Sales Orders").
    pub fn window_caption(self) -> &'static str {
        match self {
            Self::PurchaseOrder => "Purchase Orders",
            Self::SalesOrder => "Sales Orders",
            Self::Quote => "Quotes",
            Self::Proposal => "Proposals",
        }
    }

    /// What the id box is called: a vendor for a purchase order, a customer
    /// for the other three.
    pub fn party_label(self) -> &'static str {
        match self {
            Self::PurchaseOrder => "Vendor ID",
            _ => "Customer ID",
        }
    }

    /// The second date box.
    pub fn second_date_label(self) -> &'static str {
        match self {
            Self::PurchaseOrder => "Good thru",
            Self::SalesOrder => "Ship by",
            Self::Quote => "Good thru",
            Self::Proposal => "Complete by",
        }
    }

    pub fn number_label(self) -> &'static str {
        match self {
            Self::PurchaseOrder => "PO No.",
            Self::SalesOrder => "SO No.",
            Self::Quote => "Quote No.",
            Self::Proposal => "Proposal No.",
        }
    }

    /// The tick boxes to the right of the number, in capture order.
    pub fn flags(self) -> &'static [&'static str] {
        match self {
            Self::PurchaseOrder => &["Close PO", "Drop ship"],
            Self::SalesOrder => &["Close SO", "Drop ship"],
            Self::Quote => &["Drop ship"],
            Self::Proposal => &["Accept proposal", "Drop ship", "Close proposal"],
        }
    }

    /// Grid headings, left to right. The purchase order and sales order carry
    /// a received or shipped column that the quote and proposal do not.
    pub fn grid_headings(self) -> &'static [&'static str] {
        match self {
            Self::PurchaseOrder => &[
                "Quantity",
                "Received",
                "Item",
                "Description",
                "GL Account",
                "Unit Price",
                "Amount",
                "Job",
            ],
            Self::SalesOrder => &[
                "Quantity",
                "Shipped",
                "Item",
                "Description",
                "Unit Price",
                "Tax",
                "Amount",
                "Job",
            ],
            Self::Quote => &[
                "Quantity",
                "Item",
                "Description",
                "Unit Price",
                "Tax",
                "Amount",
                "Job",
            ],
            Self::Proposal => &[
                "Quantity",
                "Item",
                "Description",
                "Unit Price",
                "Prev Billed Amt",
                "Tax",
                "Amount",
                "Job",
            ],
        }
    }

    /// Words above the totals block.
    pub fn total_label(self) -> &'static str {
        match self {
            Self::PurchaseOrder => "Purchase order total:",
            Self::SalesOrder => "Sales order total:",
            Self::Quote => "Quote total:",
            Self::Proposal => "Proposal total:",
        }
    }

    /// A purchase order prices an A/P account and a discount; the other three
    /// price tax, freight and a sales rep.
    pub fn is_purchase(self) -> bool {
        self == Self::PurchaseOrder
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderLine {
    pub quantity: String,
    pub item: String,
    pub description: String,
    pub account: String,
    pub unit_price: String,
    pub job: String,
}

impl OrderLine {
    fn amount(&self) -> Cents {
        let quantity = self.quantity.trim().parse::<i64>().unwrap_or(0);
        let price = Cents::from_str_amount(self.unit_price.trim()).unwrap_or(Cents::ZERO);
        price.times(quantity)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub kind: OrderKind,
    pub number: String,
    pub party: String,
    /// Name and address shown in the Mail To / Bill to block.
    pub to_name: String,
    pub to_line1: String,
    pub to_line2: String,
    pub to_city: String,
    pub to_state: String,
    pub to_zip: String,
    pub to_country: String,
    /// The ship-to block: one free line per address line, as the window draws
    /// it (capture p-658).
    #[serde(default)]
    pub ship_to: String,
    #[serde(default)]
    pub ship_line1: String,
    #[serde(default)]
    pub ship_line2: String,
    #[serde(default)]
    pub ship_city: String,
    #[serde(default)]
    pub ship_state: String,
    #[serde(default)]
    pub ship_zip: String,
    #[serde(default)]
    pub ship_country: String,
    pub date: String,
    pub second_date: String,
    pub customer_po: String,
    pub ship_via: String,
    pub terms: String,
    pub sales_rep: String,
    pub ap_account: String,
    pub discount: String,
    pub tax: String,
    pub freight: String,
    /// The tick boxes of [`OrderKind::flags`] that are ticked, by their words.
    pub flags: Vec<String>,
    pub lines: Vec<OrderLine>,
}

impl Order {
    pub fn new(kind: OrderKind) -> Self {
        Self {
            kind,
            number: String::new(),
            party: String::new(),
            to_name: String::new(),
            to_line1: String::new(),
            to_line2: String::new(),
            to_city: String::new(),
            to_state: String::new(),
            to_zip: String::new(),
            to_country: String::new(),
            ship_to: String::new(),
            ship_line1: String::new(),
            ship_line2: String::new(),
            ship_city: String::new(),
            ship_state: String::new(),
            ship_zip: String::new(),
            ship_country: String::new(),
            date: String::new(),
            second_date: String::new(),
            customer_po: String::new(),
            ship_via: "Airborne".into(),
            terms: String::new(),
            sales_rep: String::new(),
            ap_account: "2000".into(),
            discount: "0.00".into(),
            tax: "0.00".into(),
            freight: "0.00".into(),
            flags: Vec::new(),
            lines: vec![OrderLine::default()],
        }
    }

    /// The total the reference prints under the grid: the lines, plus freight,
    /// less any discount; the purchase order does not carry freight.
    /// The Ship to block's Copy button: fills the ship-to lines from Bill to,
    /// and only when the block is still empty.
    pub fn copy_ship_to(&mut self) {
        if !self.ship_to.trim().is_empty() {
            return;
        }
        self.ship_line1 = self.to_line1.clone();
        self.ship_line2 = self.to_line2.clone();
        self.ship_city = self.to_city.clone();
        self.ship_state = self.to_state.clone();
        self.ship_zip = self.to_zip.clone();
        self.ship_country = self.to_country.clone();
        let bill = [
            &self.to_name,
            &self.to_line1,
            &self.to_line2,
            &self.to_city,
            &self.to_state,
            &self.to_zip,
        ];
        self.ship_to = bill
            .iter()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if self.ship_country.trim().is_empty() {
            self.ship_country = self.to_country.clone();
        }
    }

    pub fn ticked(&self, flag: &str) -> bool {
        self.flags.iter().any(|word| word == flag)
    }

    /// Ticks or clears one of the document's own boxes.
    pub fn set_ticked(&mut self, flag: &str, ticked: bool) {
        self.flags.retain(|word| word != flag);
        if ticked {
            self.flags.push(flag.to_string());
        }
    }

    pub fn total(&self) -> Cents {
        let lines = self
            .lines
            .iter()
            .fold(Cents::ZERO, |sum, line| sum + line.amount());
        let freight = if self.kind.is_purchase() {
            Cents::ZERO
        } else {
            Cents::from_str_amount(self.freight.trim()).unwrap_or(Cents::ZERO)
        };
        let discount = Cents::from_str_amount(self.discount.trim()).unwrap_or(Cents::ZERO);
        lines + freight - discount
    }

    /// Ready to save: needs the party and at least one priced line.
    pub fn check(&self) -> Result<(), String> {
        if self.party.trim().is_empty() {
            return Err(format!(
                "You must enter a value in the {} field before continuing.",
                self.kind.party_label()
            ));
        }
        let priced = self
            .lines
            .iter()
            .any(|line| !line.item.trim().is_empty() || line.amount() != Cents::ZERO);
        if !priced {
            return Err(
                "You must enter at least one item before you can save this document.".to_string(),
            );
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrdersWindow {
    pub orders: Vec<Order>,
    pub selected: Option<usize>,
    /// The document being filled in, if any.
    pub draft: Option<Order>,
    pub message: Option<String>,
    #[serde(skip)]
    pub save_requested: bool,
    /// Convert opens the reference's Convert Quote dialog (capture p-151's
    /// dialog, pawlegacy.dll:151).
    #[serde(skip)]
    pub convert_requested: bool,
}

impl OrdersWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut window: Self = db
            .setting("orders")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        window.save_requested = false;
        window.convert_requested = false;
        window.message = None;
        window
    }

    /// Saves the open document, replacing one of the same kind and number.
    pub fn save(&mut self, order: Order) -> Result<(), String> {
        order.check()?;
        match self.orders.iter_mut().find(|existing| {
            existing.kind == order.kind
                && !order.number.trim().is_empty()
                && existing.number.eq_ignore_ascii_case(order.number.trim())
        }) {
            Some(existing) => *existing = order,
            None => self.orders.push(order),
        }
        Ok(())
    }

    /// Opens a blank document of the given kind.
    pub fn start(&mut self, kind: OrderKind) {
        self.draft = Some(Order::new(kind));
        self.message = None;
    }

    /// Saves the open document; the message is what the window shows.
    pub fn save_open(&mut self, db: &mut figtree_store::CompanyDb) {
        let Some(draft) = self.draft.clone() else {
            return;
        };
        match self.save(draft).and_then(|()| self.store(db)) {
            Ok(()) => {
                self.draft = None;
                self.message = None;
            }
            Err(message) => self.message = Some(message),
        }
    }

    pub fn store(&self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("orders", &text)
            .map_err(|error| error.to_string())
    }
}

/// The toolbar the four document windows share (capture p-658).
pub const ORDER_TOOLBAR: [&str; 15] = [
    "Close", "New", "List", "Save", "Print", "E-mail", "Delete", "Convert", "Row", "Note",
    "Journal", "Event", "Layout", "Reports", "Help",
];

/// One document window, laid out as capture p-658 shows the Sales Order: the
/// toolbar, the customer box with the document's title, Bill to and Ship to
/// with its Copy button, the dates and tick boxes, the header fields, the line
/// grid, then the tax, freight and total block.
pub fn draw_orders(ui: &mut egui::Ui, window: &mut OrdersWindow) {
    ui.horizontal(|ui| {
        for caption in ORDER_TOOLBAR {
            if !ui.button(caption).clicked() {
                continue;
            }
            match caption {
                "Save" => window.save_requested = true,
                "Convert" => window.convert_requested = true,
                _ => {}
            }
        }
    });
    ui.separator();
    let Some(order) = &mut window.draft else {
        ui.label("Choose New to start a document.");
        return;
    };
    let kind = order.kind;

    ui.horizontal(|ui| {
        ui.label(kind.party_label());
        ui.add(egui::TextEdit::singleline(&mut order.party).desired_width(190.0));
        let _ = ui.small_button("..");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.small_button("?");
            let _ = ui.small_button("?");
            ui.label(egui::RichText::new(kind.caption()).size(15.0));
        });
    });

    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label("Bill to:");
            // The reference draws the Bill to block as one address area
            // (capture p-211); its lines are read back from the same field.
            egui::Frame::group(ui.style()).show(ui, |ui| {
                let mut block = [
                    order.to_name.as_str(),
                    order.to_line1.as_str(),
                    order.to_line2.as_str(),
                ]
                .iter()
                .filter(|line| !line.is_empty())
                .map(|line| (*line).to_string())
                .collect::<Vec<_>>()
                .join("\n");
                if ui
                    .add(
                        egui::TextEdit::multiline(&mut block)
                            .desired_rows(5)
                            .desired_width(170.0),
                    )
                    .changed()
                {
                    let mut lines = block.lines();
                    order.to_name = lines.next().unwrap_or_default().to_string();
                    order.to_line1 = lines.next().unwrap_or_default().to_string();
                    order.to_line2 = lines.next().unwrap_or_default().to_string();
                    order.to_city = String::new();
                    order.to_state = String::new();
                    order.to_zip = String::new();
                }
            });
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Ship to:");
                if ui.button("Copy").clicked() {
                    order.copy_ship_to();
                }
            });
            // The ship-to block stacks its lines in a frame: name, two address
            // lines, City | St | Zip and Country (capture p-211).
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut order.ship_to)
                        .hint_text("Name")
                        .desired_width(190.0),
                );
                for (hint, field) in [
                    ("Address Line 1", &mut order.ship_line1),
                    ("Address Line 2", &mut order.ship_line2),
                ] {
                    ui.add(
                        egui::TextEdit::singleline(field)
                            .hint_text(hint)
                            .desired_width(190.0),
                    );
                }
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut order.ship_city)
                            .hint_text("City")
                            .desired_width(90.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut order.ship_state)
                            .hint_text("St")
                            .desired_width(30.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut order.ship_zip)
                            .hint_text("Zip")
                            .desired_width(50.0),
                    );
                });
                ui.add(
                    egui::TextEdit::singleline(&mut order.ship_country)
                        .hint_text("Country")
                        .desired_width(190.0),
                );
            });
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Date:");
                ui.add(egui::TextEdit::singleline(&mut order.date).desired_width(100.0));
            });
            ui.horizontal(|ui| {
                ui.label(kind.second_date_label());
                ui.add(egui::TextEdit::singleline(&mut order.second_date).desired_width(100.0));
            });
            ui.horizontal(|ui| {
                ui.label(kind.number_label());
                ui.add(egui::TextEdit::singleline(&mut order.number).desired_width(90.0));
            });
            ui.horizontal(|ui| {
                for flag in kind.flags() {
                    let mut ticked = order.ticked(flag);
                    if ui.checkbox(&mut ticked, *flag).changed() {
                        order.set_ticked(flag, ticked);
                    }
                }
            });
        });
    });

    ui.horizontal(|ui| {
        ui.label("Customer PO");
        ui.add(egui::TextEdit::singleline(&mut order.customer_po).desired_width(90.0));
        ui.label("Ship via");
        ui.add(egui::TextEdit::singleline(&mut order.ship_via).desired_width(110.0));
        ui.label("Terms");
        ui.add(egui::TextEdit::singleline(&mut order.terms).desired_width(110.0));
        if kind.is_purchase() {
            ui.label("A/P account");
            ui.add(egui::TextEdit::singleline(&mut order.ap_account).desired_width(80.0));
        } else {
            ui.label("Sales rep");
            ui.add(egui::TextEdit::singleline(&mut order.sales_rep).desired_width(90.0));
        }
    });

    let headings = kind.grid_headings();
    egui::Grid::new("order-lines")
        .num_columns(headings.len() + 1)
        .striped(true)
        .show(ui, |ui| {
            for heading in headings {
                ui.strong(*heading);
            }
            ui.end_row();
            for line in &mut order.lines {
                ui.add(egui::TextEdit::singleline(&mut line.quantity).desired_width(50.0));
                ui.add(egui::TextEdit::singleline(&mut line.item).desired_width(70.0));
                ui.add(egui::TextEdit::singleline(&mut line.description).desired_width(150.0));
                if kind.is_purchase() {
                    ui.add(egui::TextEdit::singleline(&mut line.account).desired_width(60.0));
                }
                ui.add(egui::TextEdit::singleline(&mut line.unit_price).desired_width(70.0));
                ui.label(line.amount().display());
                ui.add(egui::TextEdit::singleline(&mut line.job).desired_width(60.0));
                ui.end_row();
            }
            // The reference keeps one blank row open for the next line.
            for _ in 0..headings.len() {
                ui.label("");
            }
            ui.end_row();
        });

    // The reference prints the block bottom right in this order: sales tax,
    // freight, then the document's total (capture p-658).
    if !kind.is_purchase() {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::TextEdit::singleline(&mut order.tax).desired_width(70.0));
                ui.label("Sales tax:");
            });
        });
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::TextEdit::singleline(&mut order.freight).desired_width(70.0));
                ui.label("Freight:");
            });
        });
    }
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(order.total().display());
            ui.label(kind.total_label());
        });
    });
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> figtree_store::CompanyDb {
        let mut db = figtree_store::CompanyDb::open_memory().expect("company");
        db.create_company(
            "SYNTHETIC PARITY FIXTURE",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
            true,
            true,
        )
        .expect("create");
        db
    }

    fn order(kind: OrderKind) -> Order {
        let mut order = Order::new(kind);
        order.party = if kind.is_purchase() {
            "SYN-V1".into()
        } else {
            "SYN-C1".into()
        };
        order.number = "1".into();
        order.lines = vec![OrderLine {
            quantity: "2".into(),
            item: "WIDGET".into(),
            unit_price: "100.00".into(),
            ..OrderLine::default()
        }];
        order
    }

    #[test]
    fn the_window_titles_are_the_plurals_the_tasks_menu_uses() {
        assert_eq!(OrderKind::SalesOrder.window_caption(), "Sales Orders");
        assert_eq!(OrderKind::PurchaseOrder.window_caption(), "Purchase Orders");
        assert_eq!(OrderKind::Quote.window_caption(), "Quotes");
        assert_eq!(OrderKind::Proposal.window_caption(), "Proposals");
        // The document inside the window keeps the singular (capture p-658).
        assert_eq!(OrderKind::SalesOrder.caption(), "Sales Order");
        assert_eq!(ORDER_TOOLBAR[0], "Close");
        assert_eq!(ORDER_TOOLBAR[4], "Print");
        // Convert sits between Delete and Row (capture p-211).
        assert_eq!(ORDER_TOOLBAR[7], "Convert");
        assert_eq!(ORDER_TOOLBAR[14], "Help");
    }

    #[test]
    fn copy_fills_only_an_empty_ship_to_block() {
        let mut order = Order::new(OrderKind::SalesOrder);
        order.to_name = "Synthetic Customer One".into();
        order.to_line1 = "1 Example Street".into();
        order.to_city = "Singapore".into();
        order.ship_country = "Singapore".into();
        order.copy_ship_to();
        assert_eq!(
            order.ship_to,
            "Synthetic Customer One\n1 Example Street\nSingapore"
        );
        order.ship_to = "Elsewhere".into();
        order.copy_ship_to();
        assert_eq!(order.ship_to, "Elsewhere", "a filled block is left alone");
    }

    #[test]
    fn the_four_windows_keep_their_own_wording() {
        assert_eq!(OrderKind::PurchaseOrder.party_label(), "Vendor ID");
        assert_eq!(OrderKind::SalesOrder.party_label(), "Customer ID");
        assert_eq!(OrderKind::Quote.second_date_label(), "Good thru");
        assert_eq!(OrderKind::SalesOrder.second_date_label(), "Ship by");
        assert_eq!(OrderKind::Proposal.second_date_label(), "Complete by");
        assert_eq!(OrderKind::Proposal.total_label(), "Proposal total:");
        assert_eq!(OrderKind::PurchaseOrder.grid_headings()[1], "Received");
        assert_eq!(OrderKind::Quote.grid_headings()[1], "Item");
        assert_eq!(OrderKind::Proposal.grid_headings()[4], "Prev Billed Amt");
    }

    #[test]
    fn a_line_total_is_quantity_times_unit_price_and_freight_is_added_once() {
        let mut order = order(OrderKind::SalesOrder);
        order.freight = "25.00".into();
        assert_eq!(order.total(), Cents::from_str_amount("225.00").unwrap());
    }

    #[test]
    fn a_purchase_order_has_no_freight_to_add() {
        let mut order = order(OrderKind::PurchaseOrder);
        order.freight = "25.00".into();
        assert_eq!(order.total(), Cents::from_str_amount("200.00").unwrap());
    }

    #[test]
    fn a_document_without_a_party_or_an_item_is_refused() {
        let mut blank = Order::new(OrderKind::Quote);
        assert_eq!(
            blank.check(),
            Err("You must enter a value in the Customer ID field before continuing.".to_string())
        );
        blank.party = "SYN-C1".into();
        assert_eq!(
            blank.check(),
            Err("You must enter at least one item before you can save this document.".to_string())
        );
    }

    #[test]
    fn saved_documents_survive_a_reload() {
        let mut db = company();
        let mut window = OrdersWindow::default();
        window.save(order(OrderKind::SalesOrder)).expect("save");
        window.store(&mut db).expect("store");
        let loaded = OrdersWindow::load(&db);
        assert_eq!(loaded.orders.len(), 1);
        assert_eq!(loaded.orders[0].kind, OrderKind::SalesOrder);
        assert_eq!(
            loaded.orders[0].total(),
            Cents::from_str_amount("200.00").unwrap()
        );
    }
}
