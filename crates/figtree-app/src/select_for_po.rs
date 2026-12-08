//! Select for Purchase Orders.
//!
//! The filter window from capture p-323: which items, which item classes, which
//! vendor and buyer, and then the stock rule that decides what to order.

use figtree_core::arap::Date;
use figtree_core::inventory::Qty;

pub const TITLE: &str = "Select for Purchase Orders - Filter Selection";
pub const LIST_TITLE: &str = "Select For Purchase Orders";
pub const LIST_TOOLBAR: [&str; 10] = [
    "Close", "Save", "Select", "Refresh", "Print", "E-mail", "All", "All", "Reports", "Help",
];
pub const LIST_COLUMNS: [&str; 9] = [
    "Order",
    "Vendor",
    "Item",
    "Description",
    "Available*",
    "On Hand#",
    "Order Qty",
    "Unit Price",
    "Amount",
];
pub const NO_ITEMS: &str = "There are no items that meet the filter criteria.";
pub const QUANTITY_NOTE: &str = "*Quantity is expressed in stocking units.";
pub const CLASSES: [&str; 5] = ["Stock", "Assembly", "Non-stock", "Service", "Labor"];
pub const STOCK_STATUS: [&str; 3] = [
    "Out of stock",
    "Below minimum stock",
    "At or above minimum stock",
];
pub const QUANTITY_RULES: [&str; 4] = [
    "Greater of reorder quantity and quantity needed to bring to minimum",
    "Bring quantity up to minimum stock",
    "Reorder quantity",
    "Quantity needed to fill SOs and accepted Proposals only",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoFilter {
    pub item_select: bool,
    pub item_id: String,
    pub classes: [bool; 5],
    pub item_type_from: bool,
    pub type_from: String,
    pub type_to: String,
    pub vendor_select: bool,
    pub vendor_id: String,
    pub buyer_select: bool,
    pub buyer_id: String,
    /// 0 = quantity available, 1 = quantity on hand.
    pub based_on: usize,
    pub as_of: String,
    /// 0 = out of stock, 1 = below minimum, 2 = at or above minimum.
    pub stock_status: usize,
    pub quantity_rule: usize,
    /// 0 shows the filter, 1 the list it produces (capture p-324).
    pub stage: usize,
    pub po_date: String,
    pub lines: Vec<PoLine>,
    pub message: Option<String>,
    pub select_requested: bool,
    /// Set once the list has been built from the company's items.
    pub filled: bool,
}

impl Default for PoFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl PoFilter {
    pub fn new() -> Self {
        Self {
            item_select: false,
            item_id: String::new(),
            classes: [true, false, false, false, false],
            item_type_from: false,
            type_from: String::new(),
            type_to: String::new(),
            vendor_select: false,
            vendor_id: String::new(),
            buyer_select: false,
            buyer_id: String::new(),
            based_on: 0,
            as_of: Date::today().us_long(),
            stock_status: 0,
            quantity_rule: 0,
            stage: 0,
            po_date: Date::today().us_long(),
            lines: Vec::new(),
            message: None,
            select_requested: false,
            filled: false,
        }
    }

    /// The stock figure the filter looks at.
    pub fn quantity(&self, item: &StockItem) -> Qty {
        match self.based_on {
            1 => item.on_hand,
            _ => item.available,
        }
    }

    pub fn meets_status(&self, item: &StockItem) -> bool {
        let quantity = self.quantity(item).thousandths();
        let minimum = item.minimum.thousandths();
        match self.stock_status {
            1 => quantity < minimum,
            2 => quantity >= minimum,
            _ => quantity <= 0,
        }
    }

    /// How many to order, by the chosen rule.
    pub fn order_quantity(&self, item: &StockItem) -> Qty {
        let quantity = self.quantity(item).thousandths();
        let minimum = item.minimum.thousandths();
        let reorder = item.reorder.thousandths();
        let to_minimum = (minimum - quantity).max(0);
        let amount = match self.quantity_rule {
            1 => to_minimum,
            2 => reorder,
            3 => item.needed_for_orders,
            _ => reorder.max(to_minimum),
        };
        Qty::from_thousandths(amount)
    }

    /// The items that pass every filter, with what to order.
    pub fn select(&self, items: &[StockItem]) -> Vec<PoLine> {
        let from = self.type_from.trim().to_ascii_uppercase();
        let to = self.type_to.trim().to_ascii_uppercase();
        items
            .iter()
            .filter(|item| !self.item_select || item.id.eq_ignore_ascii_case(self.item_id.trim()))
            .filter(|item| {
                !self.item_type_from || {
                    let id = item.id.to_ascii_uppercase();
                    (from.is_empty() || id >= from) && (to.is_empty() || id <= to)
                }
            })
            .filter(|item| self.meets_status(item))
            .map(|item| PoLine {
                item: item.id.clone(),
                description: item.description.clone(),
                quantity: self.order_quantity(item),
                on_hand: item.on_hand,
                available: item.available,
                vendor: item.vendor.clone(),
                unit_price: item.unit_price,
                ordered: false,
            })
            .collect()
    }
}

/// What the filter needs to know about one stocked item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockItem {
    pub id: String,
    pub description: String,
    pub available: Qty,
    pub on_hand: Qty,
    pub minimum: Qty,
    pub reorder: Qty,
    /// How many are already spoken for by sales orders.
    pub needed_for_orders: i64,
    pub vendor: String,
    pub unit_price: figtree_core::money::Cents,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoLine {
    pub item: String,
    pub description: String,
    pub quantity: Qty,
    pub on_hand: Qty,
    pub available: Qty,
    pub vendor: String,
    pub unit_price: figtree_core::money::Cents,
    pub ordered: bool,
}

impl PoLine {
    pub fn amount(&self) -> figtree_core::money::Cents {
        figtree_core::money::Cents::from_cents(
            (self.quantity.thousandths() * self.unit_price.cents()) / 1000,
        )
    }
}

/// The list the filter produces: one row per item, with what to order.
pub fn draw_po_list(ui: &mut egui::Ui, filter: &mut PoFilter) {
    for label in LIST_TOOLBAR {
        let _ = ui.button(label);
    }
    ui.horizontal(|ui| {
        ui.label("PO Date:");
        ui.text_edit_singleline(&mut filter.po_date);
        ui.label("Quantity As Of Date:");
        ui.text_edit_singleline(&mut filter.as_of);
        ui.heading("Purchase Orders");
    });
    if filter.lines.is_empty() {
        ui.label(NO_ITEMS);
    } else {
        egui::Grid::new("po-lines")
            .num_columns(LIST_COLUMNS.len())
            .striped(true)
            .show(ui, |ui| {
                for column in LIST_COLUMNS {
                    ui.strong(column);
                }
                ui.end_row();
                for line in &mut filter.lines {
                    ui.checkbox(&mut line.ordered, "");
                    ui.label(line.vendor.clone());
                    ui.label(line.item.clone());
                    ui.label(line.description.clone());
                    ui.monospace((line.available.thousandths() / 1000).to_string());
                    ui.monospace((line.on_hand.thousandths() / 1000).to_string());
                    ui.monospace((line.quantity.thousandths() / 1000).to_string());
                    ui.monospace(line.unit_price.display());
                    ui.monospace(line.amount().display());
                    ui.end_row();
                }
            });
    }
    ui.label(QUANTITY_NOTE);
    let total = filter
        .lines
        .iter()
        .fold(figtree_core::money::Cents::ZERO, |sum, line| {
            sum + line.amount()
        });
    let count = filter.lines.iter().filter(|line| line.ordered).count();
    ui.horizontal(|ui| {
        ui.label(format!("Total Amount: {}", total.display()));
        ui.label(format!("Number of POs: {count}"));
    });
    if ui.button("Select").clicked() {
        filter.select_requested = true;
    }
}

pub fn draw_select_for_po(ui: &mut egui::Ui, filter: &mut PoFilter) {
    if filter.stage == 1 {
        draw_po_list(ui, filter);
        return;
    }
    if filter.message.is_some() && ui.button("Back to the filter").clicked() {
        filter.stage = 0;
    }
    // OK, Cancel and Help stand in a column at the right of the three boxes
    // (capture p-323, whose frame is 664 px wide).
    ui.set_min_width(654.0);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_min_width(470.0);
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.label("Select items with");
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label("Item ID:");
                                ui.radio_value(&mut filter.item_select, false, "All");
                                ui.radio_value(&mut filter.item_select, true, "Select:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut filter.item_id)
                                        .desired_width(150.0),
                                );
                                let _ = ui.button("..");
                            });
                            ui.horizontal(|ui| {
                                ui.label("Item Type:");
                                ui.radio_value(&mut filter.item_type_from, false, "All");
                                ui.radio_value(&mut filter.item_type_from, true, "From:");
                                egui::ComboBox::from_id_salt("po-type-from")
                                    .width(120.0)
                                    .selected_text(filter.type_from.clone())
                                    .show_ui(ui, |ui| {
                                        for class in CLASSES {
                                            ui.selectable_value(
                                                &mut filter.type_from,
                                                class.to_string(),
                                                class,
                                            );
                                        }
                                    });
                            });
                            ui.horizontal(|ui| {
                                ui.add_space(58.0);
                                ui.label("To:");
                                egui::ComboBox::from_id_salt("po-type-to")
                                    .width(120.0)
                                    .selected_text(filter.type_to.clone())
                                    .show_ui(ui, |ui| {
                                        for class in CLASSES {
                                            ui.selectable_value(
                                                &mut filter.type_to,
                                                class.to_string(),
                                                class,
                                            );
                                        }
                                    });
                            });
                        });
                        ui.vertical(|ui| {
                            ui.label("Item Class:");
                            for (index, class) in CLASSES.iter().enumerate() {
                                ui.checkbox(&mut filter.classes[index], *class);
                            }
                        });
                    });
                });
            });
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.label("And items with");
                    ui.horizontal(|ui| {
                        ui.label("Vendor ID:");
                        ui.radio_value(&mut filter.vendor_select, false, "All");
                        ui.radio_value(&mut filter.vendor_select, true, "Select:");
                        ui.add(
                            egui::TextEdit::singleline(&mut filter.vendor_id).desired_width(150.0),
                        );
                        let _ = ui.button("..");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Buyer ID:");
                        ui.radio_value(&mut filter.buyer_select, false, "All");
                        ui.radio_value(&mut filter.buyer_select, true, "Select:");
                        ui.add(
                            egui::TextEdit::singleline(&mut filter.buyer_id).desired_width(150.0),
                        );
                        let _ = ui.button("..");
                    });
                });
            });
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.label("Display a list of items");
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Based on:");
                            ui.radio_value(&mut filter.based_on, 0, "Quantity Available");
                            ui.radio_value(&mut filter.based_on, 1, "Quantity On Hand");
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.label("As of:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut filter.as_of)
                                        .desired_width(90.0),
                                );
                            });
                        });
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.label("And stock status:");
                            for (index, status) in STOCK_STATUS.iter().enumerate() {
                                ui.radio_value(&mut filter.stock_status, index, *status);
                            }
                        });
                        ui.add_space(10.0);
                        // Two of the four rules are sentences, and the capture
                        // wraps them inside a 210 px column rather than running
                        // them across the window (p-323).
                        ui.vertical(|ui| {
                            ui.label("And set order quantity to:");
                            ui.allocate_ui_with_layout(
                                egui::vec2(210.0, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                    for (index, rule) in QUANTITY_RULES.iter().enumerate() {
                                        ui.radio_value(&mut filter.quantity_rule, index, *rule);
                                    }
                                },
                            );
                        });
                    });
                });
            });
        });
        ui.vertical(|ui| {
            if ui
                .add_sized(egui::vec2(70.0, 22.0), egui::Button::new("OK"))
                .clicked()
            {
                filter.stage = 1;
            }
            let _ = ui.add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Cancel"));
            let _ = ui.add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Help"));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, available: i64, on_hand: i64, minimum: i64, reorder: i64) -> StockItem {
        StockItem {
            id: id.to_string(),
            description: id.to_string(),
            available: Qty::from_thousandths(available * 1000),
            on_hand: Qty::from_thousandths(on_hand * 1000),
            minimum: Qty::from_thousandths(minimum * 1000),
            reorder: Qty::from_thousandths(reorder * 1000),
            needed_for_orders: 3_000,
            vendor: "V-1".to_string(),
            unit_price: figtree_core::money::Cents::from_cents(1_000),
        }
    }

    #[test]
    fn the_filter_starts_on_all_items_out_of_stock() {
        let filter = PoFilter::new();
        assert!(!filter.item_select);
        assert!(filter.classes[0] && !filter.classes[1]);
        assert_eq!(filter.stock_status, 0);
        assert_eq!(filter.quantity_rule, 0);
        assert_eq!(filter.based_on, 0);
    }

    #[test]
    fn only_out_of_stock_items_come_through_by_default() {
        let items = vec![item("A", 0, 5, 2, 10), item("B", 4, 4, 2, 10)];
        let filter = PoFilter::new();
        let lines = filter.select(&items);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].item, "A");
    }

    #[test]
    fn the_order_quantity_follows_the_chosen_rule() {
        let short = item("A", 0, 0, 5, 10);
        let mut filter = PoFilter::new();
        // Greater of reorder and what brings stock to the minimum.
        assert_eq!(filter.order_quantity(&short).thousandths(), 10_000);
        filter.quantity_rule = 1;
        assert_eq!(filter.order_quantity(&short).thousandths(), 5_000);
        filter.quantity_rule = 2;
        assert_eq!(filter.order_quantity(&short).thousandths(), 10_000);
        filter.quantity_rule = 3;
        assert_eq!(filter.order_quantity(&short).thousandths(), 3_000);
    }

    #[test]
    fn below_minimum_and_at_or_above_minimum_split_the_items() {
        let items = vec![item("A", 1, 1, 2, 5), item("B", 3, 3, 2, 5)];
        let mut filter = PoFilter::new();
        filter.stock_status = 1;
        assert_eq!(filter.select(&items).len(), 1);
        filter.stock_status = 2;
        assert_eq!(filter.select(&items)[0].item, "B");
    }
}
