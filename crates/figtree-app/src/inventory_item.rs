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
    /// Item Attributes tab (pawlegacy.dll:176).
    #[serde(default)]
    pub primary_attributes: Vec<String>,
    #[serde(default)]
    pub secondary_attributes: Vec<String>,
    #[serde(default)]
    pub revision: String,
    /// Serial Numbers tab: the find box and the warranty block.
    #[serde(default)]
    pub serial_find: String,
    #[serde(default)]
    pub warranty_period: String,
    #[serde(default)]
    pub custom_labels: [String; 5],
    #[serde(default)]
    pub custom_enabled: [bool; 5],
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
            primary_attributes: Vec::new(),
            secondary_attributes: Vec::new(),
            revision: "5".into(),
            serial_find: String::new(),
            warranty_period: String::new(),
            custom_labels: Default::default(),
            custom_enabled: Default::default(),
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
    // Header from capture p-14: the three identity fields on the left and the
    // two ticks on the right, with the reference's "Set defaults" link.
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Item ID:");
                ui.add(egui::TextEdit::singleline(&mut form.id).desired_width(110.0));
                let _ = ui.small_button("..");
            });
            ui.horizontal(|ui| {
                ui.label("Description:");
                ui.add(egui::TextEdit::singleline(&mut form.description).desired_width(110.0));
            });
            ui.horizontal(|ui| {
                ui.label("Item Class:");
                ui.add(egui::TextEdit::singleline(&mut form.item_class).desired_width(90.0));
                if ui.link("Set defaults").clicked() {
                    form.item_class = "Stock Item".to_string();
                }
            });
        });
        ui.add_space(24.0);
        ui.vertical(|ui| {
            ui.checkbox(&mut form.inactive, "Inactive");
            ui.checkbox(&mut form.subject_to_commission, "Subject to Commission");
            ui.horizontal(|ui| {
                ui.label("Attributes:");
                ui.label(format!("Revision:   {}", form.revision));
            });
        });
    });
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut form.tab, index, *tab);
        }
    });
    ui.separator();
    match form.tab {
        1 => item_custom_fields(ui, form),
        2 => item_history(ui, form),
        3 => item_bom(ui, form),
        4 => item_attributes(ui, form),
        5 => item_serials(ui, form),
        _ => item_general(ui, form),
    }
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

/// The reference prints a different caption on the price line and the two
/// account lines depending on whether the item is bought or sold
/// (pawlegacy.dll:176 carries both statics on the same coordinates).
fn for_sales(form: &ItemForm) -> bool {
    form.for_which == "For Sales"
}

fn price_label(form: &ItemForm) -> &'static str {
    if for_sales(form) {
        "Sales Price #1:"
    } else {
        "Billing Rate #1:"
    }
}

fn sales_account_label(form: &ItemForm) -> &'static str {
    if for_sales(form) {
        "GL Sales Acct:"
    } else {
        "GL Income Acct:"
    }
}

fn inventory_account_label(form: &ItemForm) -> &'static str {
    if for_sales(form) {
        "GL Inventory Acct:"
    } else {
        "GL Salary / Wages Acct:"
    }
}

/// The General tab (capture p-14): seven fields on the left, the three ledger
/// accounts and the tax type on the right, then the quantity block.
fn item_general(ui: &mut egui::Ui, form: &mut ItemForm) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label("Description:");
            ui.add(
                egui::TextEdit::multiline(&mut form.item_class)
                    .desired_width(260.0)
                    .desired_rows(2),
            );
            ui.horizontal(|ui| {
                ui.label("For Sales");
                egui::ComboBox::from_id_salt("item-for")
                    .width(110.0)
                    .selected_text(form.for_which.clone())
                    .show_ui(ui, |ui| {
                        for name in ["For Sales", "For Purchases"] {
                            ui.selectable_value(&mut form.for_which, name.to_string(), name);
                        }
                    });
            });
            for (label, field, width) in [
                (price_label(form), &mut form.price_level_1, 80.0_f32),
                ("Last Unit Cost:", &mut form.last_unit_cost, 80.0),
                ("Cost Method:", &mut form.method, 90.0),
                ("UPC / SKU:", &mut form.upc_sku, 110.0),
                ("Part Number:", &mut form.part_number, 110.0),
                ("Item Type:", &mut form.item_type, 110.0),
                ("Location:", &mut form.location, 110.0),
                ("Stocking U/M:", &mut form.stocking_unit, 110.0),
                ("Weight:", &mut form.weight, 80.0),
            ] {
                ui.horizontal(|ui| {
                    ui.label(label);
                    ui.add(egui::TextEdit::singleline(field).desired_width(width));
                });
            }
        });
        ui.add_space(16.0);
        ui.vertical(|ui| {
            let sales_label = sales_account_label(form);
            let inventory_label = inventory_account_label(form);
            for (label, field) in [
                (sales_label, &mut form.gl_sales_account),
                (inventory_label, &mut form.gl_inventory_account),
                ("GL Cost of Sales Acct:", &mut form.gl_cost_of_sales_account),
            ] {
                ui.horizontal(|ui| {
                    ui.label(label);
                    ui.add(egui::TextEdit::singleline(field).desired_width(80.0));
                    let _ = ui.small_button("..");
                    ui.label(if field.trim().is_empty() {
                        "<Undefined Account>"
                    } else {
                        ""
                    });
                });
            }
            ui.horizontal(|ui| {
                ui.label("Item Ta&x Type:".replace('&', ""));
                ui.add(egui::TextEdit::singleline(&mut form.item_tax_type).desired_width(40.0));
                let _ = ui.small_button("..");
            });
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    for (label, field) in [
                        ("Qty on Hand:", &mut form.minimum_stock),
                        ("Qty Available:", &mut form.reorder_quantity),
                        ("Qty on SOs/Proposals:", &mut form.buyer_id),
                        ("Qty on POs:", &mut form.preferred_vendor),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(label);
                            ui.monospace(field.clone());
                        });
                    }
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Minimum Stock:");
                        ui.add(
                            egui::TextEdit::singleline(&mut form.minimum_stock).desired_width(60.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Reorder Quantity:");
                        ui.add(
                            egui::TextEdit::singleline(&mut form.reorder_quantity)
                                .desired_width(60.0),
                        );
                    });
                });
            });
            ui.horizontal(|ui| {
                ui.label("Preferred Vendor ID:");
                ui.add(egui::TextEdit::singleline(&mut form.preferred_vendor).desired_width(100.0));
            });
            ui.horizontal(|ui| {
                ui.label("Buyer ID:");
                ui.add(egui::TextEdit::singleline(&mut form.buyer_id).desired_width(100.0));
                let _ = ui.small_button("..");
            });
            let _ = ui.link("Beginning Balances");
        });
    });
}

/// Custom Fields tab: five labels with their enabled boxes, as the item
/// defaults window sets them up (capture p-283).
fn item_custom_fields(ui: &mut egui::Ui, form: &mut ItemForm) {
    ui.horizontal(|ui| {
        ui.label("Field Labels");
        ui.add_space(80.0);
        ui.label("Enabled");
    });
    for index in 0..5 {
        ui.horizontal(|ui| {
            ui.label(format!("{}.", index + 1));
            ui.add(egui::TextEdit::singleline(&mut form.custom_labels[index]).desired_width(120.0));
            ui.add_space(20.0);
            ui.checkbox(&mut form.custom_enabled[index], "");
        });
    }
    ui.label("(Field labels can be changed and/or enabled on the item default window.)");
}

/// History tab: the quantity and cost figures the reference keeps per item.
fn item_history(ui: &mut egui::Ui, form: &mut ItemForm) {
    egui::Grid::new("item-history")
        .num_columns(2)
        .show(ui, |ui| {
            for (label, value) in [
                ("Qty on Hand:", form.minimum_stock.clone()),
                ("Qty Available:", form.reorder_quantity.clone()),
                ("Qty on SOs:", form.buyer_id.clone()),
                ("Qty on POs:", form.preferred_vendor.clone()),
            ] {
                ui.label(label);
                ui.monospace(value);
                ui.end_row();
            }
        });
    let _ = ui.link("Beginning Balances:");
}

/// Bill of Materials tab (capture p-541).
fn item_bom(ui: &mut egui::Ui, form: &mut ItemForm) {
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
}

/// Item Attributes tab: the two attribute lists and the revision block.
fn item_attributes(ui: &mut egui::Ui, form: &mut ItemForm) {
    ui.horizontal(|ui| {
        ui.label("Revisions:");
        ui.add(egui::TextEdit::singleline(&mut form.revision).desired_width(60.0));
    });
    ui.horizontal_top(|ui| {
        for (caption, list) in [
            ("Primary Attributes", &mut form.primary_attributes),
            ("Secondary Attributes", &mut form.secondary_attributes),
        ] {
            ui.vertical(|ui| {
                ui.label(caption);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_width(180.0);
                    ui.vertical(|ui| {
                        let mut remove = None;
                        for (index, value) in list.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(value).desired_width(120.0));
                                if ui.small_button("Remove").clicked() {
                                    remove = Some(index);
                                }
                            });
                        }
                        if let Some(index) = remove {
                            list.remove(index);
                        }
                        if ui.button("Add").clicked() {
                            list.push(String::new());
                        }
                    });
                });
            });
        }
    });
    ui.label("Created Substock Items:");
    ui.label("Related Master and Substock Items:");
}

/// Serial Numbers tab: the find box and the warranty block.
fn item_serials(ui: &mut egui::Ui, form: &mut ItemForm) {
    ui.horizontal(|ui| {
        ui.label("Enter the serial number to find:");
        ui.add(egui::TextEdit::singleline(&mut form.serial_find).desired_width(140.0));
        let _ = ui.button("Find");
    });
    ui.horizontal(|ui| {
        ui.label("Warranty Period:");
        ui.add(egui::TextEdit::singleline(&mut form.warranty_period).desired_width(60.0));
    });
    ui.label("This item is covered under a warranty.");
    ui.horizontal(|ui| {
        ui.label("Warranty expires");
        ui.label("from sale.");
    });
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
