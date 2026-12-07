//! Maintain Inventory Items.
//!
//! Field list, tabs and wording come from capture p-14. The item itself (ID,
//! description, costing method, quantity) lives in the item table; the extra
//! columns the reference shows are kept in the company's settings under
//! `item.<id>.<field>`, so adding one needs no schema change.

use figtree_core::inventory::{CostingMethod, Item};
use figtree_store::CompanyDb;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemForm {
    pub id: String,
    pub description: String,
    pub item_class: String,
    pub inactive: bool,
    pub subject_to_commission: bool,
    /// "For Sales" or "For Purchases", the reference's own box.
    pub for_which: String,
    pub price_level_1: String,
    pub last_unit_cost: String,
    pub method: String,
    pub upc_sku: String,
    pub part_number: String,
    pub item_type: String,
    pub location: String,
    pub stocking_unit: String,
    pub weight: String,
    pub gl_sales_account: String,
    pub gl_inventory_account: String,
    pub gl_cost_of_sales_account: String,
    pub item_tax_type: String,
    pub minimum_stock: String,
    pub reorder_quantity: String,
    pub preferred_vendor: String,
    pub buyer_id: String,
    #[serde(skip)]
    pub tab: usize,
    #[serde(skip)]
    pub save_requested: bool,
    /// The assembly's bill of materials (capture p-541), kept with the item.
    #[serde(default)]
    pub bom: Vec<crate::assemblies::BomComponent>,
    #[serde(default)]
    pub print_components: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

/// The tabs the reference shows, in its own order.
pub const TABS: [&str; 6] = [
    "General",
    "Custom Fields",
    "History",
    "Bill of Materials",
    "Item Attributes",
    "Serial Numbers",
];

impl Default for ItemForm {
    fn default() -> Self {
        Self::new()
    }
}

impl ItemForm {
    pub fn new() -> Self {
        Self {
            id: String::new(),
            description: String::new(),
            item_class: String::new(),
            inactive: false,
            subject_to_commission: false,
            for_which: "For Sales".into(),
            price_level_1: "0.00".into(),
            last_unit_cost: "0.00".into(),
            method: "FIFO".into(),
            upc_sku: String::new(),
            part_number: String::new(),
            item_type: "Inventory".into(),
            location: String::new(),
            stocking_unit: String::new(),
            weight: "0.00".into(),
            gl_sales_account: String::new(),
            gl_inventory_account: String::new(),
            gl_cost_of_sales_account: String::new(),
            item_tax_type: "1".into(),
            minimum_stock: "0.00".into(),
            reorder_quantity: "0.00".into(),
            preferred_vendor: String::new(),
            buyer_id: String::new(),
            tab: 0,
            save_requested: false,
            bom: Vec::new(),
            print_components: false,
            message: None,
        }
    }

    /// Loads an item and its extra columns, or an empty form for a new one.
    pub fn load(db: &CompanyDb, id: &str) -> Self {
        let mut form = Self::new();
        if id.trim().is_empty() {
            return form;
        }
        if let Ok(item) = db.item(id) {
            form.id = item.id.clone();
            form.description = item.description.clone();
            form.method = match item.method {
                CostingMethod::Fifo => "FIFO",
                CostingMethod::Lifo => "LIFO",
                CostingMethod::Average => "Average Cost",
                CostingMethod::Specific => "Specific Unit",
            }
            .to_string();
        } else {
            form.id = id.to_string();
        }
        let bom = crate::assemblies::BillOfMaterials::load(db, form.id.trim());
        form.bom = bom.components;
        form.print_components = bom.print_components;
        for (field, name) in [
            (&mut form.item_class, "item_class"),
            (&mut form.upc_sku, "upc_sku"),
            (&mut form.part_number, "part_number"),
            (&mut form.item_type, "item_type"),
            (&mut form.location, "location"),
            (&mut form.stocking_unit, "stocking_unit"),
            (&mut form.gl_sales_account, "gl_sales"),
            (&mut form.gl_inventory_account, "gl_inventory"),
            (&mut form.gl_cost_of_sales_account, "gl_cost_of_sales"),
            (&mut form.preferred_vendor, "preferred_vendor"),
            (&mut form.buyer_id, "buyer_id"),
            (&mut form.minimum_stock, "minimum"),
            (&mut form.reorder_quantity, "reorder_quantity"),
        ] {
            if let Ok(Some(value)) = db.setting(&format!("item.{}.{name}", form.id)) {
                *field = value;
            }
        }
        form
    }

    /// Saves the item and its extra columns.
    pub fn store(&self, db: &mut CompanyDb) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err(
                "You must enter a value in the Item ID field before continuing.".to_string(),
            );
        }
        if self.description.trim().is_empty() {
            return Err(
                "You must enter a value in the Description field before continuing.".to_string(),
            );
        }
        let method = match self.method.as_str() {
            "LIFO" => CostingMethod::Lifo,
            "Average Cost" => CostingMethod::Average,
            "Specific Unit" => CostingMethod::Specific,
            _ => CostingMethod::Fifo,
        };
        let existing = db.item(self.id.trim()).ok();
        let mut item = existing.unwrap_or_else(|| Item::new(self.id.trim(), "", method));
        item.description = self.description.trim().to_string();
        item.method = method;
        db.save_item(&item).map_err(|error| error.to_string())?;
        let bom = crate::assemblies::BillOfMaterials {
            assembly: self.id.trim().to_string(),
            components: self.bom.clone(),
            print_components: self.print_components,
        };
        if !bom.components.is_empty() || bom.print_components {
            bom.store(db)?;
        }
        for (value, name) in [
            (&self.item_class, "item_class"),
            (&self.upc_sku, "upc_sku"),
            (&self.part_number, "part_number"),
            (&self.item_type, "item_type"),
            (&self.location, "location"),
            (&self.stocking_unit, "stocking_unit"),
            (&self.gl_sales_account, "gl_sales"),
            (&self.gl_inventory_account, "gl_inventory"),
            (&self.gl_cost_of_sales_account, "gl_cost_of_sales"),
            (&self.preferred_vendor, "preferred_vendor"),
            (&self.buyer_id, "buyer_id"),
            (&self.price_level_1, "price_level_1"),
            (&self.last_unit_cost, "last_unit_cost"),
            (&self.minimum_stock, "minimum"),
            (&self.reorder_quantity, "reorder_quantity"),
        ] {
            db.set_setting(&format!("item.{}.{name}", self.id.trim()), value)
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// What the reference prints after a blank GL account, verbatim.
    pub fn account_label(&self, account: &str) -> String {
        if account.trim().is_empty() {
            "<Undefined Account>".to_string()
        } else {
            account.to_string()
        }
    }
}

pub fn draw_item(ui: &mut egui::Ui, form: &mut ItemForm) {
    egui::Grid::new("item-head").num_columns(2).show(ui, |ui| {
        ui.label("Item ID");
        ui.text_edit_singleline(&mut form.id);
        ui.end_row();
        ui.label("Description");
        ui.text_edit_singleline(&mut form.description);
        ui.end_row();
        ui.label("Item Class");
        ui.text_edit_singleline(&mut form.item_class);
        ui.end_row();
    });
    ui.checkbox(&mut form.inactive, "Inactive");
    ui.checkbox(&mut form.subject_to_commission, "Subject to Commission");
    ui.separator();
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut form.tab, index, *tab);
        }
    });
    if form.tab == 3 {
        // Capture p-541: the component grid, Add and Remove, and the tick that
        // prints components on the invoice.
        egui::Grid::new("item-bom")
            .num_columns(3)
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Item ID");
                ui.strong("Description");
                ui.strong("Quantity Needed");
                ui.end_row();
                let mut remove: Option<usize> = None;
                for (index, component) in form.bom.iter_mut().enumerate() {
                    ui.text_edit_singleline(&mut component.item);
                    ui.text_edit_singleline(&mut component.description);
                    ui.text_edit_singleline(&mut component.quantity);
                    ui.end_row();
                    if ui.small_button("Remove").clicked() {
                        remove = Some(index);
                    }
                    ui.end_row();
                }
                if let Some(index) = remove {
                    form.bom.remove(index);
                }
            });
        if ui.button("Add").clicked() {
            form.bom.push(crate::assemblies::BomComponent {
                item: String::new(),
                description: String::new(),
                quantity: "0.00".to_string(),
            });
        }
        ui.checkbox(&mut form.print_components, "Print Components on Invoice");
    } else if form.tab != 0 {
        ui.label(format!("The {} tab is not built yet.", TABS[form.tab]));
    } else {
        egui::Grid::new("item-general")
            .num_columns(2)
            .show(ui, |ui| {
                for (label, field) in [
                    ("For Sales / For Purchases", &mut form.for_which),
                    ("Price Level 1", &mut form.price_level_1),
                    ("Last Unit Cost", &mut form.last_unit_cost),
                    ("Cost Method", &mut form.method),
                    ("UPC / SKU", &mut form.upc_sku),
                    ("Part Number", &mut form.part_number),
                    ("Item Type", &mut form.item_type),
                    ("Location", &mut form.location),
                    ("Stocking U/M", &mut form.stocking_unit),
                    ("Weight", &mut form.weight),
                    ("GL Sales Acct", &mut form.gl_sales_account),
                    ("GL Inventory Acct", &mut form.gl_inventory_account),
                    ("GL Cost of Sales Acct", &mut form.gl_cost_of_sales_account),
                    ("Item Tax Type", &mut form.item_tax_type),
                    ("Minimum Stock", &mut form.minimum_stock),
                    ("Reorder Quantity", &mut form.reorder_quantity),
                    ("Preferred Vendor ID", &mut form.preferred_vendor),
                    ("Buyer ID", &mut form.buyer_id),
                ] {
                    ui.label(label);
                    ui.text_edit_singleline(field);
                    ui.end_row();
                }
            });
        ui.label(format!(
            "GL Sales Acct: {}",
            form.account_label(&form.gl_sales_account)
        ));
    }
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    if ui.button("Save").clicked() {
        form.save_requested = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> CompanyDb {
        let mut db = CompanyDb::open_memory().expect("company");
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
    fn an_item_keeps_its_description_and_its_gl_accounts() {
        let mut db = company();
        let mut form = ItemForm::new();
        form.id = "SYN-1".into();
        form.description = "Synthetic Widget".into();
        form.gl_sales_account = "4000".into();
        form.gl_cost_of_sales_account = "5000".into();
        form.store(&mut db).expect("save");
        let loaded = ItemForm::load(&db, "SYN-1");
        assert_eq!(loaded.description, "Synthetic Widget");
        assert_eq!(loaded.gl_sales_account, "4000");
        assert_eq!(loaded.gl_cost_of_sales_account, "5000");
        assert_eq!(
            db.item("SYN-1").expect("item").description,
            "Synthetic Widget"
        );
    }

    #[test]
    fn a_blank_item_id_is_refused_in_the_reference_wording() {
        let mut db = company();
        let form = ItemForm::new();
        assert_eq!(
            form.store(&mut db),
            Err("You must enter a value in the Item ID field before continuing.".to_string())
        );
    }

    #[test]
    fn an_unset_account_prints_the_reference_placeholder() {
        let form = ItemForm::new();
        assert_eq!(form.account_label(""), "<Undefined Account>");
        assert_eq!(form.account_label("4000"), "4000");
    }
}

#[cfg(test)]
mod bom_tests {
    use super::*;
    use crate::assemblies::{BillOfMaterials, BomComponent};

    #[test]
    fn the_bill_of_materials_tab_saves_and_reloads_with_its_item() {
        let mut db = CompanyDb::open_memory().expect("company");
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
        let mut form = ItemForm::new();
        form.id = "KIT".into();
        form.description = "Synthetic assembly".into();
        form.item_class = "Assembly".into();
        form.tab = 3;
        form.bom = vec![BomComponent {
            item: "WIDGET".into(),
            description: "Synthetic widget".into(),
            quantity: "2.00".into(),
        }];
        form.print_components = true;
        form.store(&mut db).expect("store");
        let kept = BillOfMaterials::load(&db, "KIT");
        assert_eq!(kept.components.len(), 1);
        assert_eq!(kept.components[0].quantity, "2.00");
        assert!(kept.print_components);
        let reloaded = ItemForm::load(&db, "KIT");
        assert_eq!(reloaded.bom, form.bom);
    }
}
