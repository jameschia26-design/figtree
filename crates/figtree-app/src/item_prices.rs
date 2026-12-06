//! Item Prices.
//!
//! The reference refuses to open the window when the company holds no items:
//! "No items exist for this company." (captures p-201 and p-50). With items it
//! lists them with the five price levels and the last unit cost, one line each.

use figtree_core::inventory::Item;
use serde::{Deserialize, Serialize};

pub const EMPTY_REFUSAL: &str = "No items exist for this company.";

pub const LEVELS: [&str; 5] = [
    "Price Level 1",
    "Price Level 2",
    "Price Level 3",
    "Price Level 4",
    "Price Level 5",
];

pub const COLUMNS: [&str; 7] = [
    "Item ID",
    "Description",
    "Price Level 1",
    "Price Level 2",
    "Price Level 3",
    "Price Level 4",
    "Price Level 5",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemPriceRow {
    pub id: String,
    pub description: String,
    pub levels: [String; 5],
    pub last_cost: String,
}

impl ItemPriceRow {
    pub fn of(item: &Item, level: impl Fn(usize) -> String, last_cost: String) -> Self {
        Self {
            id: item.id.clone(),
            description: item.description.clone(),
            levels: [level(1), level(2), level(3), level(4), level(5)],
            last_cost,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemPricesWindow {
    pub rows: Vec<ItemPriceRow>,
    /// The refusal the reference shows instead of an empty window.
    pub message: Option<String>,
}

impl ItemPricesWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let rows: Vec<ItemPriceRow> = db
            .items()
            .unwrap_or_default()
            .iter()
            .map(|item| {
                let setting = |name: &str| {
                    db.setting(&format!("item.{}.{name}", item.id))
                        .ok()
                        .flatten()
                        .unwrap_or_else(|| "0.00".to_string())
                };
                ItemPriceRow::of(
                    item,
                    |level| setting(&format!("price_level_{level}")),
                    setting("last_unit_cost"),
                )
            })
            .collect();
        if rows.is_empty() {
            return Self {
                rows,
                message: Some(EMPTY_REFUSAL.to_string()),
            };
        }
        Self {
            rows,
            message: None,
        }
    }
}

pub fn draw_item_prices(ui: &mut egui::Ui, window: &mut ItemPricesWindow) {
    if let Some(message) = &window.message {
        ui.label(message.clone());
        ui.horizontal(|ui| {
            let _ = ui.button("OK");
            let _ = ui.button("Help");
        });
        return;
    }
    egui::Grid::new("item-prices")
        .num_columns(COLUMNS.len())
        .striped(true)
        .show(ui, |ui| {
            for heading in COLUMNS {
                ui.strong(heading);
            }
            ui.end_row();
            for row in &window.rows {
                ui.label(row.id.clone());
                ui.label(row.description.clone());
                for level in &row.levels {
                    ui.label(level.clone());
                }
                ui.end_row();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_company_with_no_items_gets_the_reference_refusal() {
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
        let window = ItemPricesWindow::load(&db);
        assert!(window.rows.is_empty());
        assert_eq!(window.message, Some(EMPTY_REFUSAL.to_string()));
    }

    #[test]
    fn a_saved_item_shows_with_its_price_levels() {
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
        let item = Item::new(
            "WIDGET",
            "Widget",
            figtree_core::inventory::CostingMethod::Fifo,
        );
        db.save_item(&item).expect("item");
        db.set_setting("item.WIDGET.price_level_1", "10.00")
            .expect("setting");
        let window = ItemPricesWindow::load(&db);
        assert_eq!(window.message, None);
        assert_eq!(window.rows[0].levels[0], "10.00");
        assert_eq!(window.rows[0].levels[4], "0.00");
    }
}
