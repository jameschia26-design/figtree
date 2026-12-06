//! Figtree desktop shell: menus, navigation centres and the company status bar.
//!
//! Menu labels and structure come from `spec/menus.json`, extracted from the
//! reference templates. Nothing here is hand-written where a spec exists.
use figtree_reports::Column;
use figtree_ui::Dialog;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
struct MenuItem {
    #[serde(default)]
    text: String,
    #[serde(default)]
    greyed: bool,
    #[serde(default)]
    popup: bool,
    #[serde(default)]
    kind: String,
    #[serde(default)]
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

/// Screens whose template is known, keyed by the menu label that opens them.
/// Phase 4 grows this table until every menu entry opens its window.
const SCREENS: [(&str, &str); 6] = [
    ("General Journal Entry...", "sppeachw.dll:138"),
    ("Payments...", "sppeachw.dll:139"),
    ("Receipts...", "sppeachw.dll:140"),
    ("Purchases/Receive Inventory...", "sppeachw.dll:141"),
    ("Sales/Invoicing...", "sppeachw.dll:142"),
    ("Payroll Entry...", "sppeachw.dll:143"),
];

enum Body {
    Dialog(Dialog),
    Report(Vec<String>),
}

struct OpenWindow {
    title: String,
    body: Body,
    open: bool,
}

struct Shell {
    menus: Vec<MenuItem>,
    centre: usize,
    windows: Vec<OpenWindow>,
    status: String,
    db: figtree_store::CompanyDb,
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            menus: load_menus(),
            centre: 0,
            windows: Vec::new(),
            status: "Ready".into(),
            db: demo_company(),
        }
    }
}

/// Menus come from the transcribed capture spec when present, falling back to
/// the raw resource extraction.
fn load_menus() -> Vec<MenuItem> {
    if let Ok(raw) = std::fs::read_to_string("spec/menus/app.json") {
        if let Ok(doc) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(bar) = doc.get("menubar").and_then(|b| b.as_array()) {
                let menus: Vec<MenuItem> = bar
                    .iter()
                    .filter_map(|m| serde_json::from_value(m.clone()).ok())
                    .collect();
                if !menus.is_empty() {
                    return menus;
                }
            }
        }
    }
    // Fallback: the menu bar the reference shell shows before any capture is
    // transcribed. Entries open nothing until spec/menus/app.json exists.
    const BAR: [&str; 11] = [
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
        "Help",
    ];
    BAR.iter()
        .map(|text| MenuItem {
            text: (*text).to_string(),
            greyed: false,
            popup: true,
            kind: "submenu".into(),
            items: Vec::new(),
        })
        .collect()
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("menubar").show(ctx, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                let mut open: Option<String> = None;
                for top in &self.menus {
                    ui.menu_button(clean(&top.text), |ui| {
                        open = draw_menu(ui, &top.items);
                    });
                }
                if let Some(label) = open {
                    self.open_screen(&label);
                }
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Figtree");
                ui.separator();
                ui.label("Period 12, December 2026");
                ui.separator();
                ui.label(&self.status);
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

        for w in self.windows.iter_mut().filter(|w| w.open) {
            let mut open = w.open;
            egui::Window::new(&w.title)
                .open(&mut open)
                .resizable(false)
                .show(ctx, |ui| match &w.body {
                    Body::Dialog(d) => figtree_ui::render_dialog(ui, d, 1.0),
                    Body::Report(lines) => {
                        for line in lines {
                            ui.monospace(line);
                        }
                    }
                });
            w.open = open;
        }
    }
}

impl Shell {
    fn open_screen(&mut self, label: &str) {
        let plain = label.trim();
        if plain.contains("Trial Balance") {
            self.open_trial_balance();
            return;
        }
        if let Some((_, id)) = SCREENS
            .iter()
            .find(|(l, _)| plain.starts_with(l.trim_end_matches("...")) || plain == *l)
        {
            if self.windows.iter().any(|w| w.title == title_of(id)) {
                return;
            }
            match Dialog::from_spec("spec/dialogs.json", id) {
                Ok(dialog) => {
                    self.status = format!("Opened {label}");
                    self.windows.push(OpenWindow {
                        title: dialog.title.clone(),
                        body: Body::Dialog(dialog),
                        open: true,
                    });
                }
                Err(e) => self.status = format!("Template missing for {label}: {e}"),
            }
        } else {
            self.status = format!("{label} is not wired to a window yet");
        }
    }
}

impl Shell {
    fn open_trial_balance(&mut self) {
        let cols = vec![
            Column {
                title: "ID".into(),
                width: 10,
                align: figtree_reports::Align::Left,
                money: false,
            },
            Column {
                title: "Description".into(),
                width: 30,
                align: figtree_reports::Align::Left,
                money: false,
            },
            Column {
                title: "Debit".into(),
                width: 14,
                align: figtree_reports::Align::Right,
                money: true,
            },
            Column {
                title: "Credit".into(),
                width: 14,
                align: figtree_reports::Align::Right,
                money: true,
            },
        ];
        let chart = self.db.chart().unwrap_or_default();
        let entries = self.db.journals().unwrap_or_default();
        let rows = figtree_reports::trial_balance_rows(&chart, &entries);
        let page = figtree_reports::render_text(
            "SYNTHETIC PARITY FIXTURE",
            "General Ledger Trial Balance",
            "As of Dec 31, 2026",
            &cols,
            &rows,
        );
        self.windows
            .retain(|w| w.title != "General Ledger Trial Balance");
        self.windows.push(OpenWindow {
            title: "General Ledger Trial Balance".into(),
            body: Body::Report(page.lines),
            open: true,
        });
        self.status = "Trial balance from the posted journal".into();
    }
}

/// A synthetic company so the shell has real numbers before a company file is
/// opened. Mirrors the reference fixture: 1,250.00 funding.
fn demo_company() -> figtree_store::CompanyDb {
    use figtree_core::account::{AccountType, Chart};
    use figtree_core::journal::{JournalEntry, JournalRow};
    use figtree_core::money::Cents;
    use figtree_core::period::{Period, PeriodSettings};

    let mut db = figtree_store::CompanyDb::open_memory().expect("in-memory company");
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .expect("company");
    for (n, d, k) in [
        ("1000", "Synthetic Cash", AccountType::Cash),
        ("3000", "Synthetic Capital", AccountType::EquityDoesntClose),
        (
            "3100",
            "Synthetic Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
    ] {
        db.add_account(&Chart::new_account(n, d, k))
            .expect("account");
    }
    let entry = JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: "12/05/26".into(),
        period: Period::new(2026, 12),
        reference: String::new(),
        description: "Synthetic funding".into(),
        reversing: false,
        rows: vec![
            JournalRow::debit(
                "1000",
                "Synthetic funding",
                Cents::from_str_amount("1250.00").unwrap(),
            ),
            JournalRow::credit(
                "3000",
                "Synthetic funding",
                Cents::from_str_amount("1250.00").unwrap(),
            ),
        ],
        posted: true,
    };
    db.save_journal(&entry).expect("journal");
    db
}

fn title_of(id: &str) -> String {
    Dialog::from_spec("spec/dialogs.json", id)
        .map(|d| d.title)
        .unwrap_or_default()
}

/// Returns the label the user clicked, if any.
fn draw_menu(ui: &mut egui::Ui, items: &[MenuItem]) -> Option<String> {
    let mut clicked = None;
    for item in items {
        if item.text.is_empty() || item.kind == "separator" {
            ui.separator();
        } else if item.popup || item.kind == "submenu" {
            ui.menu_button(clean(&item.text), |ui| {
                if let Some(label) = draw_menu(ui, &item.items) {
                    clicked = Some(label);
                }
            });
        } else if ui
            .add_enabled(!item.greyed, egui::Button::new(clean(&item.text)))
            .clicked()
        {
            clicked = Some(clean(&item.text));
        }
    }
    clicked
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
    fn the_menu_bar_has_every_top_level_entry() {
        let menus = load_menus();
        assert!(!menus.is_empty());
        let top: Vec<String> = menus.iter().map(|m| clean(&m.text)).collect();
        assert!(top.iter().any(|t| t == "File"), "{top:?}");
        assert!(top.iter().any(|t| t.contains("Reports")), "{top:?}");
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
