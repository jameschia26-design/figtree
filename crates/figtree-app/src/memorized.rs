//! Maintain Memorized Transactions.
//!
//! Every kind shares one window shape: a transaction id and description at the
//! top, the party and ship-to block, a line grid and the posting account at the
//! foot. The sales invoice variant comes from capture p-275; the other four
//! differ only in the heading words and the party label, which are recorded as
//! help-derived in the golden.

use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Quote,
    SalesInvoice,
    PurchaseOrder,
    Payment,
    GeneralJournal,
}

impl Kind {
    /// The leaf label in Maintain > Memorized Transactions.
    pub fn from_menu(leaf: &str) -> Option<Self> {
        let leaf = leaf.trim_end_matches('.').trim();
        Some(match leaf {
            "Quotes" => Self::Quote,
            "Sales Invoices" => Self::SalesInvoice,
            "Purchase Orders" => Self::PurchaseOrder,
            "Payments" => Self::Payment,
            "General Journal Entries" => Self::GeneralJournal,
            _ => return None,
        })
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Quote => "Maintain Memorized Quotes",
            Self::SalesInvoice => "Maintain Memorized Sales Invoices",
            Self::PurchaseOrder => "Maintain Memorized Purchase Orders",
            Self::Payment => "Maintain Memorized Payments",
            Self::GeneralJournal => "Maintain Memorized General Journal Entries",
        }
    }

    /// The words on the form itself, right of the toolbar (capture p-275).
    pub fn form_title(self) -> &'static str {
        match self {
            Self::Quote => "Memorized Quote",
            Self::SalesInvoice => "Memorized Invoice",
            Self::PurchaseOrder => "Memorized Purchase Order",
            Self::Payment => "Memorized Payment",
            Self::GeneralJournal => "Memorized General Journal Entry",
        }
    }

    pub fn party_label(self) -> &'static str {
        match self {
            // The template labels the memorized forms' blocks rather than the
            // party box: Remit To for a purchase order, Bill To for a sale
            // (pawlegacy.dll:801, 803, 804).
            Self::PurchaseOrder => "Remit To:",
            Self::GeneralJournal => "",
            _ => "Bill To:",
        }
    }

    /// The total line's caption in the template's own words.
    pub fn total_label(self) -> &'static str {
        match self {
            Self::PurchaseOrder => "Purchase Order Total:",
            _ => "Total",
        }
    }

    pub fn grid_headings(self) -> [&'static str; 7] {
        match self {
            Self::Quote | Self::SalesInvoice => [
                "Quantity",
                "Item",
                "Description",
                "Unit Price",
                "Tax",
                "Amount",
                "Job",
            ],
            Self::PurchaseOrder => [
                "Quantity",
                "Item",
                "Description",
                "Unit Price",
                "Tax",
                "Amount",
                "Job",
            ],
            Self::Payment | Self::GeneralJournal => {
                ["Account", "Description", "Amount", "", "", "", ""]
            }
        }
    }

    /// The account box at the foot of the form.
    pub fn account_label(self) -> &'static str {
        match self {
            Self::Quote | Self::SalesInvoice => "A/R Account",
            Self::PurchaseOrder => "A/P Account",
            Self::Payment => "Cash Account",
            Self::GeneralJournal => "Account",
        }
    }

    /// Only the invoice-shaped forms carry freight.
    pub fn has_freight(self) -> bool {
        matches!(self, Self::Quote | Self::SalesInvoice | Self::PurchaseOrder)
    }

    /// Only the sales side ships.
    pub fn has_ship_to(self) -> bool {
        // All three order forms carry a Ship To block (pawlegacy.dll 801, 803,
        // 804); the payment and journal templates do not.
        matches!(self, Self::Quote | Self::SalesInvoice | Self::PurchaseOrder)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub quantity: String,
    pub item: String,
    pub description: String,
    pub unit_price: String,
    pub tax: String,
    pub amount: Cents,
    pub job: String,
}

impl Default for Line {
    fn default() -> Self {
        Self {
            quantity: String::new(),
            item: String::new(),
            description: String::new(),
            unit_price: String::new(),
            tax: "1".to_string(),
            amount: Cents::ZERO,
            job: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub transaction_id: String,
    pub description: String,
    pub party: String,
    pub name: String,
    pub address1: String,
    pub address2: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub drop_ship: bool,
    pub lines: Vec<Line>,
    pub account: String,
    pub freight: Cents,
}

impl Default for Record {
    fn default() -> Self {
        Self {
            transaction_id: String::new(),
            description: String::new(),
            party: String::new(),
            name: String::new(),
            address1: String::new(),
            address2: String::new(),
            city: String::new(),
            state: String::new(),
            zip: String::new(),
            country: String::new(),
            drop_ship: false,
            lines: vec![Line::default(); 10],
            account: "1100".to_string(),
            freight: Cents::ZERO,
        }
    }
}

impl Record {
    pub fn total(&self) -> Cents {
        self.lines
            .iter()
            .fold(Cents::ZERO, |sum, line| sum + line.amount)
    }

    /// A memorized transaction is a template; it still has to be identified.
    pub fn check(&self) -> Result<(), String> {
        if self.transaction_id.trim().is_empty() {
            return Err("You must enter a transaction ID.".to_string());
        }
        if self.lines.iter().all(|line| line.item.trim().is_empty()) {
            return Err("You must enter at least one line.".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemorizedWindow {
    pub kind: Kind,
    pub records: Vec<Record>,
    pub selected: usize,
    pub draft: Record,
    pub save_requested: bool,
    pub message: Option<String>,
}

impl Default for MemorizedWindow {
    fn default() -> Self {
        Self::new(Kind::SalesInvoice)
    }
}

impl MemorizedWindow {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            records: Vec::new(),
            selected: 0,
            draft: Record::default(),
            save_requested: false,
            message: None,
        }
    }

    pub fn load(&mut self, db: &figtree_store::CompanyDb) {
        let key = format!("memorized.{}", self.key());
        if let Ok(Some(text)) = db.setting(&key) {
            if let Ok(records) = serde_json::from_str::<Vec<Record>>(&text) {
                self.records = records;
            }
        }
        self.draft = self.records.first().cloned().unwrap_or_default();
    }

    fn key(&self) -> &'static str {
        match self.kind {
            Kind::Quote => "quotes",
            Kind::SalesInvoice => "sales-invoices",
            Kind::PurchaseOrder => "purchase-orders",
            Kind::Payment => "payments",
            Kind::GeneralJournal => "general-journal",
        }
    }

    /// Saves the draft, replacing the record with the same transaction id.
    pub fn save(&mut self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        self.draft.check()?;
        self.records
            .retain(|r| r.transaction_id != self.draft.transaction_id);
        self.records.push(self.draft.clone());
        self.records
            .sort_by(|a, b| a.transaction_id.cmp(&b.transaction_id));
        let key = format!("memorized.{}", self.key());
        let text = serde_json::to_string(&self.records).map_err(|e| e.to_string())?;
        db.set_setting(&key, &text).map_err(|e| e.to_string())
    }

    pub fn delete(&mut self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let Some(record) = self.records.get(self.selected).cloned() else {
            return Ok(());
        };
        self.records
            .retain(|r| r.transaction_id != record.transaction_id);
        let key = format!("memorized.{}", self.key());
        let text = serde_json::to_string(&self.records).map_err(|e| e.to_string())?;
        db.set_setting(&key, &text).map_err(|e| e.to_string())?;
        self.draft = self.records.first().cloned().unwrap_or_default();
        Ok(())
    }
}

pub fn draw_memorized(ui: &mut egui::Ui, window: &mut MemorizedWindow) {
    ui.horizontal(|ui| {
        for label in ["Close", "Save", "Delete", "New", "Select", "Row", "Help"] {
            let _ = ui.button(label);
        }
    });
    ui.separator();
    ui.heading(window.kind.form_title());
    ui.horizontal(|ui| {
        ui.label("Transaction ID:");
        ui.text_edit_singleline(&mut window.draft.transaction_id);
        ui.label("Description:");
        ui.text_edit_singleline(&mut window.draft.description);
    });
    ui.horizontal(|ui| {
        if !window.kind.party_label().is_empty() {
            ui.label(window.kind.party_label());
            ui.text_edit_singleline(&mut window.draft.party);
        }
        if window.kind.has_ship_to() {
            ui.label("Ship To:");
            ui.text_edit_singleline(&mut window.draft.name);
        }
    });
    if window.kind.has_ship_to() {
        for (label, value) in [
            ("Address Line 1", &mut window.draft.address1),
            ("Address Line 2", &mut window.draft.address2),
            ("City", &mut window.draft.city),
            ("St", &mut window.draft.state),
            ("Zip", &mut window.draft.zip),
            ("Country", &mut window.draft.country),
        ] {
            ui.horizontal(|ui| {
                ui.label(label);
                ui.text_edit_singleline(value);
            });
        }
        ui.checkbox(&mut window.draft.drop_ship, "Drop Ship");
    }
    egui::Grid::new("memorized-lines")
        .num_columns(7)
        .striped(true)
        .show(ui, |ui| {
            for heading in window.kind.grid_headings() {
                ui.strong(heading);
            }
            ui.end_row();
            for line in &mut window.draft.lines {
                ui.text_edit_singleline(&mut line.quantity);
                ui.text_edit_singleline(&mut line.item);
                ui.text_edit_singleline(&mut line.description);
                ui.text_edit_singleline(&mut line.unit_price);
                ui.text_edit_singleline(&mut line.tax);
                ui.monospace(line.amount.display());
                ui.text_edit_singleline(&mut line.job);
                ui.end_row();
            }
        });
    ui.horizontal(|ui| {
        ui.label(window.kind.account_label());
        ui.text_edit_singleline(&mut window.draft.account);
        if window.kind.has_freight() {
            ui.label("Freight:");
            ui.monospace(window.draft.freight.display());
        }
        ui.label(format!(
            "{} {}",
            window.kind.total_label(),
            window.draft.total().display()
        ));
    });
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        window.save_requested = true;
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

    #[test]
    fn every_memorized_kind_has_its_own_window_title() {
        assert_eq!(
            Kind::from_menu("Sales Invoices...").map(Kind::title),
            Some("Maintain Memorized Sales Invoices")
        );
        assert_eq!(Kind::SalesInvoice.form_title(), "Memorized Invoice");
        assert_eq!(Kind::PurchaseOrder.party_label(), "Remit To:");
        assert_eq!(Kind::PurchaseOrder.total_label(), "Purchase Order Total:");
        assert!(Kind::PurchaseOrder.has_ship_to());
        assert_eq!(Kind::SalesInvoice.account_label(), "A/R Account");
        assert_eq!(Kind::from_menu("Nonsense"), None);
    }

    #[test]
    fn a_memorized_transaction_needs_an_id_and_a_line() {
        let record = Record::default();
        assert_eq!(
            record.check(),
            Err("You must enter a transaction ID.".to_string())
        );
        let record = Record {
            transaction_id: "M1".into(),
            ..Record::default()
        };
        assert_eq!(
            record.check(),
            Err("You must enter at least one line.".to_string())
        );
    }

    #[test]
    fn saving_keeps_one_record_per_transaction_id() {
        let db = company();
        let mut window = MemorizedWindow::new(Kind::SalesInvoice);
        window.draft.transaction_id = "M1".into();
        window.draft.lines[0].item = "WIDGET".into();
        window.draft.lines[0].amount = Cents::from_cents(1250);
        window.save(&db).expect("save");
        window.draft.description = "second go".into();
        window.save(&db).expect("save again");
        assert_eq!(window.records.len(), 1);
        assert_eq!(window.draft.total(), Cents::from_cents(1250));
        let mut reloaded = MemorizedWindow::new(Kind::SalesInvoice);
        reloaded.load(&db);
        assert_eq!(reloaded.records.len(), 1);
        assert_eq!(reloaded.records[0].description, "second go");
    }
}
