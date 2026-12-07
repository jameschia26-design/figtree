//! Inventory Item Defaults.
//!
//! Six tabs, all captured from the offline reference (p-279 to p-284). The
//! defaults are what a new stocked item starts from: duplicate rules, where each
//! item class posts, the tax types and ship methods offered, five custom fields
//! and ten price levels.

use serde::{Deserialize, Serialize};

pub const TABS: [&str; 6] = [
    "General",
    "Ordering",
    "GL Accts/Costing",
    "Taxes/Shipping",
    "Custom Fields",
    "Price Levels",
];

pub const CLASS_NOTE: &str = "These Defaults are used when creating new items. Click on the cells to access the entry tools. Individual records can be changed as they are created in the Maintain Inventory Items Screen.";
pub const CLASS_NOTE_SHORT: &str = "Used as the default item class for new inventory items. This setting can be changed when you enter new items in Maintain Inventory Items.";
pub const CUSTOM_NOTE: &str = "Custom fields can be used to enter extra information about items. Use the fields above to label them on all your item screens. The enabled box must be checked for text to be entered.";
pub const PRICE_NOTE: &str = "Price Levels are used in sales transactions to establish different item pricing categories. Enter the price level name (for example, 'Full Price' or 'Sale Price') here. Click the Edit button to set up the price level's default calculation.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemClass {
    pub name: String,
    pub sales: String,
    pub asset: String,
    pub cost: String,
    pub costing: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxType {
    pub description: String,
    pub tax: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomField {
    pub label: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceLevel {
    pub name: String,
    pub enabled: bool,
    pub calculation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryDefaults {
    pub duplicate_upc: bool,
    pub duplicate_part_number: bool,
    pub default_item_class: String,
    pub count_purchase_orders: bool,
    /// 0 = do not warn, 1 = on hand, 2 = available.
    pub invoice_warning: usize,
    pub order_warning: usize,
    pub auto_drop_ship_orders: bool,
    pub auto_orders: bool,
    pub classes: Vec<ItemClass>,
    pub freight_account: String,
    pub freight_description: String,
    pub tax_types: Vec<TaxType>,
    pub ship_methods: Vec<String>,
    pub custom_fields: Vec<CustomField>,
    pub price_levels: Vec<PriceLevel>,
    #[serde(skip)]
    pub tab: usize,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

pub const WARNINGS: [&str; 3] = [
    "Do not warn me",
    "Warn if inventory item is out of stock, based on quantity on hand",
    "Warn if inventory item is out of stock, based on quantity available",
];

pub const SHIP_METHODS: [&str; 10] = [
    "Airborne",
    "Courier",
    "Hand Deliver",
    "Cust. Pickup",
    "UPS Ground",
    "UPS Red",
    "UPS Blue",
    "US Mail",
    "FedEX",
    "Best Way",
];

fn class(name: &str, sales: &str, asset: &str, cost: &str, costing: &str) -> ItemClass {
    ItemClass {
        name: name.to_string(),
        sales: sales.to_string(),
        asset: asset.to_string(),
        cost: cost.to_string(),
        costing: costing.to_string(),
    }
}

impl Default for InventoryDefaults {
    fn default() -> Self {
        Self::captured()
    }
}

impl InventoryDefaults {
    /// What the reference shows on a new company, from captures p-279 to p-284.
    pub fn captured() -> Self {
        Self {
            duplicate_upc: false,
            duplicate_part_number: false,
            default_item_class: String::new(),
            count_purchase_orders: false,
            invoice_warning: 0,
            order_warning: 0,
            auto_drop_ship_orders: false,
            auto_orders: false,
            classes: vec![
                class("Stock item", "4050", "1200", "5000", "FIFO"),
                class("Master Stock item", "4050", "1200", "5000", "FIFO"),
                class("Serialized Stock item", "4050", "1200", "5000", "Specific"),
                class("Non-stock item", "4000", "6000", "5000", ""),
                class("Description only", "", "", "", ""),
                class("Service", "4000", "6000", "5400", ""),
                class("Labor", "4000", "6000", "5400", ""),
                class("Assembly", "4050", "1200", "5000", "FIFO"),
                class("Serialized Assembly", "4050", "1200", "5000", "Specific"),
            ],
            freight_account: "6800".to_string(),
            freight_description: "Freight Expense".to_string(),
            tax_types: (0..10)
                .map(|index| TaxType {
                    description: if index == 0 { "Regular" } else { "Exempt" }.to_string(),
                    tax: index == 0,
                })
                .collect(),
            ship_methods: SHIP_METHODS
                .iter()
                .map(|name| (*name).to_string())
                .collect(),
            custom_fields: vec![
                CustomField {
                    label: "Alternate Vendor".to_string(),
                    enabled: true,
                },
                CustomField {
                    label: "Substitution".to_string(),
                    enabled: true,
                },
                CustomField {
                    label: "Special Note".to_string(),
                    enabled: true,
                },
                CustomField {
                    label: String::new(),
                    enabled: false,
                },
                CustomField {
                    label: String::new(),
                    enabled: false,
                },
            ],
            price_levels: (1..=10)
                .map(|level| PriceLevel {
                    name: format!("Price Level {level}"),
                    enabled: true,
                    calculation: "No Calculation".to_string(),
                })
                .collect(),
            tab: 0,
            save_requested: false,
            message: None,
        }
    }

    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut defaults = Self::captured();
        if let Ok(Some(text)) = db.setting("inventory.defaults") {
            if let Ok(saved) = serde_json::from_str::<InventoryDefaults>(&text) {
                defaults = saved;
                defaults.tab = 0;
                defaults.save_requested = false;
                defaults.message = None;
            }
        }
        defaults
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("inventory.defaults", &text)
            .map_err(|error| error.to_string())
    }

    /// The class a new item starts from: the chosen one, else the first class
    /// that carries postings.
    pub fn starting_class(&self) -> Option<&ItemClass> {
        if !self.default_item_class.trim().is_empty() {
            return self
                .classes
                .iter()
                .find(|class| class.name == self.default_item_class);
        }
        self.classes.iter().find(|class| !class.sales.is_empty())
    }
}

pub fn draw_inventory_defaults(ui: &mut egui::Ui, defaults: &mut InventoryDefaults) {
    ui.horizontal_wrapped(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut defaults.tab, index, *tab);
        }
    });
    match defaults.tab {
        0 => {
            ui.label("UPC / SKU");
            ui.checkbox(
                &mut defaults.duplicate_upc,
                "Allow duplicate values in the UPC / SKU field",
            );
            ui.label("Part Number");
            ui.checkbox(
                &mut defaults.duplicate_part_number,
                "Allow duplicate values in the Part Number field when the items' Preferred Vendors are the same",
            );
            ui.label("Item Class");
            ui.horizontal(|ui| {
                ui.label("Default Item Class:");
                ui.text_edit_singleline(&mut defaults.default_item_class);
            });
            ui.label(CLASS_NOTE_SHORT);
        }
        1 => {
            ui.label("Quantity Available");
            ui.checkbox(
                &mut defaults.count_purchase_orders,
                "Include purchase orders when calculating quantity available",
            );
            for (title, choice) in [
                (
                    "Sales Invoice / Receipt Out of Stock Warning Message",
                    &mut defaults.invoice_warning,
                ),
                (
                    "Sales Order / Proposal Out of Stock Warning",
                    &mut defaults.order_warning,
                ),
            ] {
                ui.label(title);
                for (index, wording) in WARNINGS.iter().enumerate() {
                    ui.radio_value(choice, index, *wording);
                }
            }
            ui.label("Auto Creation of Purchase Orders");
            ui.checkbox(
                &mut defaults.auto_drop_ship_orders,
                "Enable auto creation of purchase orders for drop ship transactions (excluding Proposals)",
            );
            ui.checkbox(
                &mut defaults.auto_orders,
                "Enable auto creation of purchase orders for non-drop ship transactions (excluding Proposals)",
            );
        }
        2 => {
            egui::Grid::new("item-classes")
                .num_columns(5)
                .striped(true)
                .show(ui, |ui| {
                    for heading in [
                        "Item Class",
                        "GL Sales/Inc",
                        "GL Invtry/Asset",
                        "GL COst Sales",
                        "Costing",
                    ] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    for class in &mut defaults.classes {
                        ui.label(class.name.clone());
                        ui.text_edit_singleline(&mut class.sales);
                        ui.text_edit_singleline(&mut class.asset);
                        ui.text_edit_singleline(&mut class.cost);
                        ui.text_edit_singleline(&mut class.costing);
                        ui.end_row();
                    }
                });
            ui.label(CLASS_NOTE);
            ui.horizontal(|ui| {
                ui.label("GL Freight Account");
                ui.text_edit_singleline(&mut defaults.freight_account);
                ui.label(defaults.freight_description.clone());
                ui.label("This GL Link is for Freight Charges in Sales/Invoicing");
            });
        }
        3 => {
            ui.horizontal_top(|ui| {
                egui::Grid::new("tax-types")
                    .num_columns(3)
                    .striped(true)
                    .show(ui, |ui| {
                        for heading in ["Field", "Description", "Tax"] {
                            ui.strong(heading);
                        }
                        ui.end_row();
                        for (index, kind) in defaults.tax_types.iter_mut().enumerate() {
                            ui.label((index + 1).to_string());
                            ui.text_edit_singleline(&mut kind.description);
                            ui.checkbox(&mut kind.tax, "");
                            ui.end_row();
                        }
                    });
                egui::Grid::new("ship-methods")
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong("Field");
                        ui.strong("Ship Method");
                        ui.end_row();
                        for (index, method) in defaults.ship_methods.iter_mut().enumerate() {
                            ui.label((index + 1).to_string());
                            ui.text_edit_singleline(method);
                            ui.end_row();
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Tax Type is used to classify Sales Taxes for State Reporting.");
                ui.label("Ship Method is used for shipping on Invoices. Field 1 is the default.");
            });
        }
        4 => {
            ui.horizontal(|ui| {
                ui.label("Field Labels");
                ui.label("Enabled");
            });
            for (index, field) in defaults.custom_fields.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}.", index + 1));
                    ui.text_edit_singleline(&mut field.label);
                    ui.checkbox(&mut field.enabled, "");
                });
            }
            ui.label(CUSTOM_NOTE);
        }
        _ => {
            egui::Grid::new("price-levels")
                .num_columns(4)
                .striped(true)
                .show(ui, |ui| {
                    for heading in [
                        "Price Level",
                        "Level Name",
                        "Enabled",
                        "Default Calculation",
                    ] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    for (index, level) in defaults.price_levels.iter_mut().enumerate() {
                        ui.label(format!("Level {}", index + 1));
                        ui.text_edit_singleline(&mut level.name);
                        ui.checkbox(&mut level.enabled, "");
                        ui.text_edit_singleline(&mut level.calculation);
                        ui.end_row();
                    }
                });
            ui.label(PRICE_NOTE);
        }
    }
    if let Some(message) = &defaults.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("OK").clicked() {
        defaults.save_requested = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_captured_defaults_match_the_reference() {
        let defaults = InventoryDefaults::captured();
        assert_eq!(defaults.classes.len(), 9);
        assert_eq!(defaults.classes[0].costing, "FIFO");
        assert_eq!(defaults.classes[2].costing, "Specific");
        assert_eq!(defaults.freight_account, "6800");
        assert!(defaults.tax_types[0].tax);
        assert!(!defaults.tax_types[1].tax);
        assert_eq!(defaults.ship_methods[0], "Airborne");
        assert_eq!(defaults.ship_methods[9], "Best Way");
        assert_eq!(defaults.custom_fields[2].label, "Special Note");
        assert_eq!(defaults.price_levels[9].name, "Price Level 10");
        // Nothing selected, so a new item starts on the first class that posts.
        assert_eq!(
            defaults.starting_class().map(|c| c.name.as_str()),
            Some("Stock item")
        );
    }

    #[test]
    fn a_chosen_class_wins_over_the_first_one() {
        let mut defaults = InventoryDefaults::captured();
        defaults.default_item_class = "Service".to_string();
        assert_eq!(
            defaults.starting_class().map(|c| c.name.as_str()),
            Some("Service")
        );
    }
}
