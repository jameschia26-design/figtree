//! Inventory Adjustments.
//!
//! Field order and the greyed "Quantity on-hand" and "New quantity" boxes come
//! from captures p-215 and p-45. An adjustment moves stock and money together
//! in one journal: the inventory account takes the value change and the GL
//! source account gives it up, or the other way round for a reduction.

use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::Date;
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One posted inventory adjustment, kept so the adjustment journal can print it
/// (capture p-484).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdjustmentRecord {
    pub date: String,
    pub gl_source: String,
    pub reference: String,
    pub quantity: String,
    pub description: String,
    pub debit: Cents,
    pub credit: Cents,
}

impl AdjustmentRecord {
    /// Every adjustment on file.
    pub fn all(db: &figtree_store::CompanyDb) -> Vec<Self> {
        db.setting("inventory.adjustments")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<Vec<Self>>(&text).ok())
            .unwrap_or_default()
    }

    /// Appends one adjustment to the file.
    pub fn keep(db: &figtree_store::CompanyDb, record: Self) -> Result<(), String> {
        let mut all = Self::all(db);
        all.push(record);
        let text = serde_json::to_string(&all).map_err(|error| error.to_string())?;
        db.set_setting("inventory.adjustments", &text)
            .map_err(|error| error.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdjustForm {
    pub item: String,
    pub name: String,
    pub reference: String,
    pub date: String,
    pub job: String,
    pub gl_source: String,
    pub unit_cost: String,
    pub quantity_on_hand: String,
    pub adjust_by: String,
    pub reason: String,
    pub error: Option<String>,
    pub save_requested: bool,
}

impl Default for AdjustForm {
    fn default() -> Self {
        Self::new()
    }
}

impl AdjustForm {
    pub fn new() -> Self {
        Self {
            item: String::new(),
            name: String::new(),
            reference: String::new(),
            date: Date::today().us_long(),
            job: String::new(),
            gl_source: String::new(),
            unit_cost: "0.00".into(),
            quantity_on_hand: "0.00".into(),
            adjust_by: "0.00".into(),
            reason: String::new(),
            error: None,
            save_requested: false,
        }
    }

    fn units(text: &str) -> i64 {
        let cleaned: String = text.chars().filter(|c| *c != ',').collect();
        let (whole, fraction) = match cleaned.split_once('.') {
            Some((w, f)) => (w, f),
            None => (cleaned.as_str(), ""),
        };
        let whole: i64 = whole.parse().unwrap_or(0);
        let mut fraction = fraction.to_string();
        fraction.truncate(3);
        while fraction.len() < 3 {
            fraction.push('0');
        }
        whole * 1000 + fraction.parse::<i64>().unwrap_or(0)
    }

    pub fn adjust_qty(&self) -> i64 {
        Self::units(&self.adjust_by)
    }

    pub fn unit_cost(&self) -> Cents {
        Cents::from_str_amount(self.unit_cost.trim()).unwrap_or(Cents::ZERO)
    }

    /// What the greyed New quantity box shows after typing the adjustment.
    pub fn new_quantity(&self) -> String {
        let thousandths = Self::units(&self.quantity_on_hand) + self.adjust_qty();
        format!("{}.{:03}", thousandths / 1000, (thousandths % 1000).abs())
    }

    /// The value the stock moves by, always positive.
    pub fn value(&self) -> Cents {
        let qty = self.adjust_qty().abs();
        Cents::from_cents(self.unit_cost().cents().saturating_mul(qty) / 1000)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.item.trim().is_empty() {
            return Err(
                "You must enter a value in the Item ID field before continuing.".to_string(),
            );
        }
        if self.gl_source.trim().is_empty() {
            return Err(
                "You must enter a value in the GL source acct field before continuing.".to_string(),
            );
        }
        if self.adjust_qty() == 0 {
            return Err("You must adjust the quantity by a value other than zero.".to_string());
        }
        if self.value().is_zero() {
            return Err("The unit cost must be more than zero.".to_string());
        }
        Date::parse(self.date.trim()).map_err(|_| "Invalid date".to_string())?;
        Ok(())
    }

    /// The journal the adjustment posts. A rise debits inventory; a fall
    /// credits it to the GL source account.
    pub fn entry(
        &self,
        inventory_account: &str,
        period: figtree_core::period::Period,
    ) -> Result<JournalEntry, String> {
        self.validate()?;
        let amount = self.value();
        let memo = if self.reason.trim().is_empty() {
            "Inventory adjustment".to_string()
        } else {
            self.reason.trim().to_string()
        };
        let rows = if self.adjust_qty() > 0 {
            vec![
                JournalRow::debit(inventory_account, &memo, amount),
                JournalRow::credit(&self.gl_source, &memo, amount),
            ]
        } else {
            vec![
                JournalRow::debit(&self.gl_source, &memo, amount),
                JournalRow::credit(inventory_account, &memo, amount),
            ]
        };
        let date = Date::parse(self.date.trim()).map_err(|_| "Invalid date".to_string())?;
        Ok(JournalEntry {
            id: Uuid::new_v4(),
            date: format!("{:04}-{:02}-{:02}", date.year, date.month, date.day),
            period,
            reference: self.reference.clone(),
            description: format!("Inventory adjustment {}", self.reference),
            reversing: false,
            rows,
            posted: true,
        })
    }

    /// The stock account from the chart: an inventory account if the company
    /// keeps one, else its first asset account.
    pub fn inventory_account(chart: &Chart) -> Option<String> {
        chart
            .accounts()
            .iter()
            .find(|account| account.kind == AccountType::Inventory)
            .or_else(|| {
                chart
                    .accounts()
                    .iter()
                    .find(|account| account.kind == AccountType::OtherCurrentAssets)
            })
            .map(|account| account.number.clone())
    }
}

/// The window's toolbar, in the reference's order (capture p-215).
pub const TOOLBAR: [&str; 7] = [
    "Close",
    "New",
    "List",
    "Save",
    "Delete",
    "Serial No",
    "Help",
];

pub fn draw_adjust(ui: &mut egui::Ui, form: &mut AdjustForm) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            if ui.button(caption).clicked() && caption == "Save" {
                form.save_requested = true;
            }
        }
    });
    ui.separator();
    // The reference pairs the boxes two to a row, left column first.
    ui.horizontal(|ui| {
        ui.label("Item ID:");
        ui.add(egui::TextEdit::singleline(&mut form.item).desired_width(150.0));
        let _ = ui.small_button("..");
        let _ = ui.small_button(">");
        ui.add_space(60.0);
        ui.label("Reference:");
        ui.add(egui::TextEdit::singleline(&mut form.reference).desired_width(70.0));
    });
    ui.horizontal(|ui| {
        ui.label("Name:");
        ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(260.0));
        ui.label("Date:");
        ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(100.0));
    });
    ui.horizontal(|ui| {
        ui.label("Job:");
        ui.add(egui::TextEdit::singleline(&mut form.job).desired_width(150.0));
        let _ = ui.small_button("..");
    });
    ui.horizontal(|ui| {
        ui.label("G/L source acct:");
        ui.add(egui::TextEdit::singleline(&mut form.gl_source).desired_width(140.0));
        let _ = ui.small_button("..");
        ui.label("(Account from which adjustment is taken)");
    });
    ui.horizontal(|ui| {
        ui.label("Unit cost:");
        ui.add(egui::TextEdit::singleline(&mut form.unit_cost).desired_width(70.0));
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label("Quantity on-hand:");
        // The reference prints the quantity on hand, it cannot be typed into.
        ui.add_enabled(
            false,
            egui::TextEdit::singleline(&mut form.quantity_on_hand.clone()).desired_width(70.0),
        );
        ui.add_space(40.0);
        ui.label("Adjust quantity by:");
        ui.add(egui::TextEdit::singleline(&mut form.adjust_by).desired_width(70.0));
        ui.add_space(40.0);
        ui.label("Reason to adjust:");
        ui.add(egui::TextEdit::singleline(&mut form.reason).desired_width(150.0));
    });
    ui.horizontal(|ui| {
        ui.label("New quantity:");
        let quantity = form.new_quantity();
        ui.add_enabled(
            false,
            egui::TextEdit::singleline(&mut quantity.clone()).desired_width(70.0),
        );
    });
    if let Some(message) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> AdjustForm {
        AdjustForm {
            item: "WIDGET".into(),
            reference: "ADJ-1".into(),
            gl_source: "5900".into(),
            unit_cost: "12.50".into(),
            quantity_on_hand: "10.00".into(),
            adjust_by: "-2.00".into(),
            ..AdjustForm::new()
        }
    }

    #[test]
    fn the_new_quantity_box_adds_the_adjustment_to_what_is_on_hand() {
        assert_eq!(filled().new_quantity(), "8.000");
        let rise = AdjustForm {
            adjust_by: "5.5".into(),
            ..filled()
        };
        assert_eq!(rise.new_quantity(), "15.500");
    }

    #[test]
    fn a_reduction_credits_stock_and_debits_the_source_account() {
        let entry = filled()
            .entry("1200", figtree_core::period::Period::new(2026, 12))
            .expect("entry");
        assert_eq!(entry.rows[0].account, "5900");
        assert_eq!(
            entry.rows[0].debit,
            Cents::from_str_amount("25.00").unwrap()
        );
        assert_eq!(entry.rows[1].account, "1200");
        assert_eq!(entry.out_of_balance(), Cents::ZERO);
    }

    #[test]
    fn a_rise_debits_stock() {
        let form = AdjustForm {
            adjust_by: "4.00".into(),
            ..filled()
        };
        let entry = form
            .entry("1200", figtree_core::period::Period::new(2026, 12))
            .expect("entry");
        assert_eq!(entry.rows[0].account, "1200");
        assert_eq!(
            entry.rows[0].debit,
            Cents::from_str_amount("50.00").unwrap()
        );
    }

    #[test]
    fn an_adjustment_of_nothing_is_refused() {
        let form = AdjustForm {
            adjust_by: "0.00".into(),
            ..filled()
        };
        assert_eq!(
            form.validate(),
            Err("You must adjust the quantity by a value other than zero.".to_string())
        );
        let no_item = AdjustForm {
            item: String::new(),
            ..filled()
        };
        assert_eq!(
            no_item.validate(),
            Err("You must enter a value in the Item ID field before continuing.".to_string())
        );
    }
}
