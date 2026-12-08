//! Build/Unbuild Assemblies.
//!
//! Capture p-322. An assembly is an item built from other items: the window
//! names the assembly, how many to build or unbuild, and lists the components
//! with how many are required against how many are on hand.

use figtree_core::arap::Date;
use figtree_core::inventory::Qty;
use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Build/Unbuild Assemblies";

/// Whole units of an item, the way the build window counts them.
fn whole_qty(units: i64) -> Qty {
    Qty::from_thousandths(units * 1000)
}
pub const TOOLBAR: [&str; 8] = [
    "Close",
    "New",
    "Open",
    "Save",
    "Delete",
    "Serial No",
    "Reports",
    "Help",
];
pub const COLUMNS: [&str; 4] = ["Item ID", "Description", "Qty Required", "Qty on Hand"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Build,
    Unbuild,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Build => "Build",
            Self::Unbuild => "Unbuild",
        }
    }
}

/// One part of an assembly, with how many are wanted and how many exist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Component {
    pub item: String,
    pub description: String,
    /// How many go into one assembly.
    pub per_build: Qty,
    pub on_hand: Qty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssemblyForm {
    pub item_id: String,
    pub description: String,
    pub date: String,
    pub action: Action,
    pub reference: String,
    pub qty: String,
    pub qty_available: Qty,
    pub qty_on_hand: Qty,
    pub components: Vec<Component>,
    pub supervisor: String,
    pub reason: String,
    pub save_requested: bool,
    pub message: Option<String>,
    /// The assembly whose bill of materials is already loaded, so typing the
    /// item ID once fills the grid and does not fight later edits.
    pub loaded_for: String,
}

impl Default for AssemblyForm {
    fn default() -> Self {
        Self::new()
    }
}

impl AssemblyForm {
    pub fn new() -> Self {
        Self {
            item_id: String::new(),
            description: String::new(),
            date: Date::today().us_long(),
            action: Action::Build,
            reference: String::new(),
            qty: "0.00".to_string(),
            qty_available: Qty::ZERO,
            qty_on_hand: Qty::ZERO,
            components: Vec::new(),
            supervisor: String::new(),
            reason: String::new(),
            save_requested: false,
            message: None,
            loaded_for: String::new(),
        }
    }

    /// Fills the component grid from the assembly's bill of materials, with how
    /// many of each are on hand.
    pub fn load_bill_of_materials(&mut self, db: &figtree_store::CompanyDb) {
        let assembly = self.item_id.trim().to_string();
        if assembly.is_empty() || self.loaded_for == assembly {
            return;
        }
        let bom = BillOfMaterials::load(db, &assembly);
        self.components = bom
            .components
            .iter()
            .map(|component| {
                let on_hand = db
                    .item(&component.item)
                    .map(|item| item.on_hand)
                    .unwrap_or(Qty::ZERO);
                Component {
                    item: component.item.clone(),
                    description: component.description.clone(),
                    per_build: Qty::from_thousandths(crate::quantity_thousandths(
                        &component.quantity,
                    )),
                    on_hand,
                }
            })
            .collect();
        let item = db.item(&assembly).ok();
        self.description = item
            .as_ref()
            .map(|item| item.description.clone())
            .unwrap_or_default();
        self.qty_on_hand = item.as_ref().map(|item| item.on_hand).unwrap_or(Qty::ZERO);
        self.qty_available = self.qty_on_hand;
        self.loaded_for = assembly;
    }

    /// The quantity typed in the Qty box.
    pub fn quantity(&self) -> Qty {
        let whole: i64 = self
            .qty
            .trim()
            .split('.')
            .next()
            .unwrap_or("0")
            .parse()
            .unwrap_or(0);
        whole_qty(whole)
    }

    /// How many of an assembly the components on hand allow.
    pub fn buildable(&self) -> i64 {
        let mut limit = i64::MAX;
        for component in &self.components {
            if component.per_build.thousandths() / 1000 <= 0 {
                continue;
            }
            let on_hand = component.on_hand.thousandths() / 1000;
            let per_build = component.per_build.thousandths() / 1000;
            let possible = on_hand / per_build;
            limit = limit.min(possible);
        }
        if limit == i64::MAX {
            0
        } else {
            limit
        }
    }

    /// "Qty to Build" and "New Qty on Hand", as the window shows them.
    pub fn qty_to_build(&self) -> Qty {
        self.quantity()
    }

    pub fn new_qty_on_hand(&self) -> Qty {
        match self.action {
            Action::Build => whole_qty(
                self.qty_on_hand.thousandths() / 1000 + self.quantity().thousandths() / 1000,
            ),
            Action::Unbuild => whole_qty(
                self.qty_on_hand.thousandths() / 1000 - self.quantity().thousandths() / 1000,
            ),
        }
    }

    /// Every component needed for the typed quantity must be in stock.
    pub fn check(&self) -> Result<(), String> {
        if self.item_id.trim().is_empty() {
            return Err("You must enter an item ID.".to_string());
        }
        if Date::parse(&self.date).is_err() {
            return Err("You must enter a valid date.".to_string());
        }
        if self.quantity().thousandths() / 1000 <= 0 {
            return Err("The quantity must be more than zero.".to_string());
        }
        if self.components.is_empty() {
            return Err("This item has no components to build.".to_string());
        }
        if self.action == Action::Unbuild {
            if self.qty_on_hand < self.quantity() {
                return Err("You cannot unbuild more than you have on hand.".to_string());
            }
            return Ok(());
        }
        for component in &self.components {
            let needed =
                component.per_build.thousandths() / 1000 * self.quantity().thousandths() / 1000;
            if component.on_hand.thousandths() / 1000 < needed {
                return Err(format!(
                    "There is not enough of {} in stock to build this assembly.",
                    component.item
                ));
            }
        }
        Ok(())
    }
}

pub fn draw_assemblies(ui: &mut egui::Ui, form: &mut AssemblyForm) {
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            if ui.button(label).clicked() && label == "Save" {
                form.save_requested = true;
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Item ID:");
        ui.add(egui::TextEdit::singleline(&mut form.item_id).desired_width(150.0));
        let _ = ui.small_button("..");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.small_button(">");
            let _ = ui.small_button("<");
        });
    });
    // The reference boxes the description, action and quantities together
    // (capture p-322).
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(520.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("Description:");
                    ui.add(egui::TextEdit::singleline(&mut form.description).desired_width(150.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Action:");
                    ui.radio_value(&mut form.action, Action::Build, "Build");
                    ui.radio_value(&mut form.action, Action::Unbuild, "Unbuild");
                    ui.label("Date:");
                    ui.add(egui::TextEdit::singleline(&mut form.date).desired_width(100.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Reference");
                    ui.add(egui::TextEdit::singleline(&mut form.reference).desired_width(110.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Qty:");
                    ui.add(egui::TextEdit::singleline(&mut form.qty).desired_width(70.0));
                });
            });
            ui.vertical(|ui| {
                egui::Grid::new("assembly-qty")
                    .num_columns(3)
                    .show(ui, |ui| {
                        for (caption, joiner, value) in [
                            (
                                "Qty Available:",
                                "",
                                form.qty_available.thousandths() / 1000,
                            ),
                            ("Qty on Hand:", "", form.qty_on_hand.thousandths() / 1000),
                            (
                                if form.action == Action::Unbuild {
                                    "Qty to Unbuild:"
                                } else {
                                    "Qty to Build:"
                                },
                                "+",
                                form.qty_to_build().thousandths() / 1000,
                            ),
                            (
                                "New Qty on Hand:",
                                "",
                                form.new_qty_on_hand().thousandths() / 1000,
                            ),
                        ] {
                            ui.label(caption);
                            ui.label(joiner);
                            ui.monospace(value.to_string());
                            ui.end_row();
                        }
                    });
            });
        });
    });
    // The reference titles the grid by the action (pawlegacy.dll:863, capture p-322).
    ui.label(if form.action == Action::Unbuild {
        "Components Returning to Stock"
    } else {
        "Components Used in Build"
    });
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(520.0);
        egui::Grid::new("assembly-components")
            .num_columns(COLUMNS.len())
            .striped(true)
            .show(ui, |ui| {
                for column in COLUMNS {
                    ui.strong(column);
                }
                ui.end_row();
                for component in &form.components {
                    ui.label(component.item.clone());
                    ui.label(component.description.clone());
                    ui.monospace((component.per_build.thousandths() / 1000).to_string());
                    ui.monospace((component.on_hand.thousandths() / 1000).to_string());
                    ui.end_row();
                }
                // The reference keeps a few blank rows open under the parts.
                for _ in 0..3 {
                    for _ in 0..COLUMNS.len() {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("Supervisor:");
        ui.add(egui::TextEdit::singleline(&mut form.supervisor).desired_width(110.0));
        let _ = ui.small_button("..");
        ui.add_space(70.0);
        ui.label("Reason:");
        ui.add(egui::TextEdit::singleline(&mut form.reason).desired_width(160.0));
    });
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn component(item: &str, per: i64, on_hand: i64) -> Component {
        Component {
            item: item.to_string(),
            description: item.to_string(),
            per_build: whole_qty(per),
            on_hand: whole_qty(on_hand),
        }
    }

    #[test]
    fn building_needs_every_component_in_stock() {
        let mut form = AssemblyForm::new();
        form.item_id = "ASM-1".into();
        form.qty = "2".into();
        form.components = vec![component("PART-A", 1, 5), component("PART-B", 2, 4)];
        assert_eq!(form.check(), Ok(()));
        // Two assemblies need four of PART-B, and exactly four exist; three
        // assemblies would need six.
        form.qty = "3".into();
        assert_eq!(
            form.check(),
            Err("There is not enough of PART-B in stock to build this assembly.".to_string())
        );
        assert_eq!(form.buildable(), 2);
    }

    #[test]
    fn unbuilding_takes_what_is_on_hand_and_adds_it_back() {
        let mut form = AssemblyForm::new();
        form.item_id = "ASM-1".into();
        form.qty = "2".into();
        form.qty_on_hand = whole_qty(3);
        form.components = vec![component("PART-A", 1, 5)];
        form.action = Action::Unbuild;
        assert_eq!(form.new_qty_on_hand().thousandths() / 1000, 1);
        assert_eq!(form.check(), Ok(()));
        form.qty = "5".into();
        assert_eq!(
            form.check(),
            Err("You cannot unbuild more than you have on hand.".to_string())
        );
    }

    #[test]
    fn a_blank_item_and_a_zero_quantity_are_refused() {
        let mut form = AssemblyForm::new();
        assert_eq!(form.check(), Err("You must enter an item ID.".to_string()));
        form.item_id = "ASM-1".into();
        assert_eq!(
            form.check(),
            Err("The quantity must be more than zero.".to_string())
        );
    }
}

/// One component of an assembly's bill of materials, as Maintain Inventory
/// Items records it (capture p-541).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BomComponent {
    pub item: String,
    pub description: String,
    pub quantity: String,
}

/// The bill of materials of one assembly.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillOfMaterials {
    pub assembly: String,
    pub components: Vec<BomComponent>,
    /// The reference's own tick under the grid.
    pub print_components: bool,
}

impl BillOfMaterials {
    fn key(assembly: &str) -> String {
        format!("assembly.{assembly}.bom")
    }

    /// The bill of materials of one assembly, empty when none is recorded.
    pub fn load(db: &figtree_store::CompanyDb, assembly: &str) -> Self {
        let mut bom: Self = db
            .setting(&Self::key(assembly))
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        bom.assembly = assembly.to_string();
        bom
    }

    /// Keeps this bill of materials with its assembly.
    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting(&Self::key(&self.assembly), &text)
            .map_err(|error| error.to_string())
    }

    /// Every bill of materials on file, in assembly order.
    pub fn all(db: &figtree_store::CompanyDb) -> Vec<Self> {
        let mut out: Vec<Self> = db
            .settings_with_prefix("assembly.")
            .unwrap_or_default()
            .into_iter()
            .filter(|(key, _)| key.ends_with(".bom"))
            .filter_map(|(_, text)| serde_json::from_str::<Self>(&text).ok())
            .collect();
        out.sort_by(|a, b| a.assembly.cmp(&b.assembly));
        out
    }
}

/// One journal line a build or unbuild posts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildLine {
    pub account: String,
    pub description: String,
    pub debit: figtree_core::money::Cents,
    pub credit: figtree_core::money::Cents,
}

/// A build or unbuild that has been posted, the way the Assemblies Adjustment
/// Journal prints it (capture p-478).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildRecord {
    pub date: String,
    pub reference: String,
    pub assembly: String,
    pub action: String,
    pub quantity: String,
    pub lines: Vec<BuildLine>,
}

/// Setting that keeps every posted build.
pub const BUILDS_KEY: &str = "assembly.builds";

impl BuildRecord {
    /// Every posted build, oldest first.
    pub fn all(db: &figtree_store::CompanyDb) -> Vec<Self> {
        db.setting(BUILDS_KEY)
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Adds one build to the list kept on file.
    pub fn keep(db: &figtree_store::CompanyDb, record: &Self) -> Result<(), String> {
        let mut all = Self::all(db);
        all.push(record.clone());
        let text = serde_json::to_string(&all).map_err(|error| error.to_string())?;
        db.set_setting(BUILDS_KEY, &text)
            .map_err(|error| error.to_string())
    }
}
