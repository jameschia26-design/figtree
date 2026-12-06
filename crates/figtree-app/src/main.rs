//! Figtree desktop shell: menus, navigation centres and the company status bar.
//!
//! Menu labels and structure come from `spec/menus.json`, extracted from the
//! reference templates. Nothing here is hand-written where a spec exists.
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
struct MenuItem {
    text: String,
    #[serde(default)]
    greyed: bool,
    #[serde(default)]
    popup: bool,
    #[serde(default)]
    items: Vec<MenuItem>,
}

#[derive(Debug, Clone, Deserialize)]
struct Menu {
    items: Vec<MenuItem>,
}

/// The seven navigation centres, in the order the reference shell shows them.
const NAV: [&str; 7] = [
    "Business Status",
    "Customers & Sales",
    "Vendors & Purchases",
    "Inventory & Services",
    "Employees & Payroll",
    "Banking",
    "Company",
];

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Figtree"),
        ..Default::default()
    };
    eframe::run_native(
        "Figtree",
        options,
        Box::new(|_cc| Ok(Box::new(Shell::default()))),
    )
}

struct Shell {
    menus: Vec<MenuItem>,
    centre: usize,
}

impl Default for Shell {
    fn default() -> Self {
        Self { menus: load_menus(), centre: 0 }
    }
}

fn load_menus() -> Vec<MenuItem> {
    let raw = include_str!("../../../spec/menus.json");
    let all: std::collections::BTreeMap<String, Menu> =
        serde_json::from_str(raw).expect("spec/menus.json");
    // Menu 128 is the full company menu bar.
    for key in ["sppeachw.dll:128", "pawlegacy.dll:128"] {
        if let Some(menu) = all.get(key) {
            return menu.items.clone();
        }
    }
    Vec::new()
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("menubar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                for top in &self.menus {
                    ui.menu_button(clean(&top.text), |ui| draw_menu(ui, &top.items));
                }
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Figtree");
                ui.separator();
                ui.label("Period 12, December 2026");
            });
        });

        egui::SidePanel::left("nav")
            .resizable(false)
            .exact_width(188.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                for (i, name) in NAV.iter().enumerate() {
                    if ui.selectable_label(self.centre == i, *name).clicked() {
                        self.centre = i;
                    }
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(NAV[self.centre]);
            ui.separator();
            ui.label("Task map for this centre is rendered from its captured layout.");
        });
    }
}

fn draw_menu(ui: &mut egui::Ui, items: &[MenuItem]) {
    for item in items {
        if item.text.is_empty() {
            ui.separator();
        } else if item.popup {
            ui.menu_button(clean(&item.text), |ui| draw_menu(ui, &item.items));
        } else {
            let mut button = ui.add_enabled(!item.greyed, egui::Button::new(clean(&item.text)));
            if item.text.contains('\t') {
                button = button;
            }
            let _ = button;
        }
    }
}

/// Menu text carries an ampersand mnemonic and a tab-separated shortcut.
fn clean(text: &str) -> String {
    let text = text.replace('&', "");
    match text.split_once('\t') {
        Some((label, key)) => format!("{label}    {key}"),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_full_menu_bar_is_present() {
        let menus = load_menus();
        let top: Vec<String> = menus.iter().map(|m| clean(&m.text)).collect();
        assert_eq!(
            top,
            vec![
                "File",
                "Edit",
                "Lists",
                "Maintain",
                "Tasks",
                "Analysis",
                "Options",
                "Reports & Forms",
                "Services",
                "Window",
                "Help"
            ]
        );
    }

    #[test]
    fn no_vendor_name_survives() {
        let menus = load_menus();
        let mut all = String::new();
        fn walk(items: &[MenuItem], out: &mut String) {
            for i in items {
                out.push_str(&i.text);
                walk(&i.items, out);
            }
        }
        walk(&menus, &mut all);
        assert!(!all.contains("Peachtree"), "{all}");
        assert!(!all.contains("Sage"));
    }
}
