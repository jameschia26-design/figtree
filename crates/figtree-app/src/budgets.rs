//! Maintain Budgets: a monthly figure for each account, kept by name.
//!
//! Field order, the Type filter and the account/month grid come from capture
//! p-217. Budgets are stored in the company's settings as JSON so a new window
//! needs no schema change.

use figtree_core::account::{AccountType, Chart};
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The settings key a budget is stored under, ahead of its name.
const KEY: &str = "budget.";

/// Which accounts the window lists, as the Type box does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetFilter {
    IncomeStatement,
    BalanceSheet,
    All,
}

impl BudgetFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::IncomeStatement => "Income Statement Accounts",
            Self::BalanceSheet => "Balance Sheet Accounts",
            Self::All => "All Accounts",
        }
    }

    pub fn keeps(self, kind: AccountType) -> bool {
        let income = matches!(
            kind,
            AccountType::Income | AccountType::CostOfSales | AccountType::Expenses
        );
        match self {
            Self::All => true,
            Self::IncomeStatement => income,
            Self::BalanceSheet => !income,
        }
    }
}

/// One account's row: its twelve monthly figures, entered as text so a partly
/// typed figure is never lost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetRow {
    pub account: String,
    pub description: String,
    pub months: Vec<String>,
}

impl BudgetRow {
    pub fn total(&self) -> Cents {
        self.months
            .iter()
            .fold(Cents::ZERO, |sum, text| sum + parse(text))
    }

    fn has_figures(&self) -> bool {
        self.months.iter().any(|text| !text.trim().is_empty())
    }
}

fn parse(text: &str) -> Cents {
    Cents::from_str_amount(text.trim()).unwrap_or(Cents::ZERO)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetWindow {
    pub name: String,
    pub description: String,
    pub filter: BudgetFilter,
    pub show_inactive: bool,
    /// The fiscal year the month headings name (capture p-217 prints 1/31/26).
    #[serde(default)]
    pub year: i32,
    pub rows: Vec<BudgetRow>,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
    /// The names of the company's saved budgets, for the lookup and the arrows.
    #[serde(skip)]
    pub saved: Vec<String>,
    /// The saved budget this window is editing; none on a fresh window.
    #[serde(skip)]
    pub loaded: Option<String>,
    /// The saved budget the lookup or an arrow chose.
    #[serde(skip)]
    pub wanted: Option<String>,
    #[serde(skip)]
    pub open_requested: bool,
}

impl Default for BudgetWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl BudgetWindow {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            description: String::new(),
            filter: BudgetFilter::IncomeStatement,
            show_inactive: false,
            year: 2026,
            rows: Vec::new(),
            save_requested: false,
            message: None,
            saved: Vec::new(),
            loaded: None,
            wanted: None,
            open_requested: false,
        }
    }

    /// The company's saved budgets, in name order.
    pub fn saved_names(db: &figtree_store::CompanyDb) -> Vec<String> {
        let prefix = format!("setting.{KEY}");
        db.settings_with_prefix(KEY)
            .unwrap_or_default()
            .iter()
            .filter_map(|(key, _)| key.strip_prefix(&prefix).map(str::to_string))
            .collect()
    }

    /// Loads a budget by name from the company's settings.
    pub fn load(db: &figtree_store::CompanyDb, name: &str) -> Self {
        let stored = db
            .setting(&format!("{KEY}{name}"))
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<Self>(&text).ok());
        let loaded = stored.is_some().then(|| name.to_string());
        let mut window = stored.unwrap_or_default();
        window.loaded = loaded;
        window.saved = Self::saved_names(db);
        window.name = name.to_string();
        if window.year == 0 {
            window.year = db.info().map(|info| info.current_year).unwrap_or(2026);
        }
        window.save_requested = false;
        window.message = None;
        window
    }

    /// Saves the budget under its name. A name that belongs to a saved budget
    /// this window did not load is refused rather than written over.
    pub fn store(&mut self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err(
                "You must enter a value in the Budget Name field before continuing.".into(),
            );
        }
        let key = format!("{KEY}{name}");
        let taken = db.setting(&key).map_err(|error| error.to_string())?;
        if taken.is_some() && self.loaded.as_ref() != Some(&name) {
            return Err("This Budget Name already exists in the company database.".into());
        }
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting(&key, &text)
            .map_err(|error| error.to_string())?;
        self.loaded = Some(name);
        self.saved = Self::saved_names(db);
        Ok(())
    }

    /// The typed figures by account, leaving out the rows with none.
    fn figures(&self) -> BTreeMap<&str, &[String]> {
        self.rows
            .iter()
            .filter(|row| row.has_figures())
            .map(|row| (row.account.as_str(), row.months.as_slice()))
            .collect()
    }

    /// True when the description or a figure differs from what is stored.
    pub fn unsaved(&self, db: &figtree_store::CompanyDb) -> bool {
        let stored = match &self.loaded {
            Some(name) => Self::load(db, name),
            None => Self::new(),
        };
        self.description != stored.description || self.figures() != stored.figures()
    }

    /// Asks the shell to show the saved budget next to this one. A window with
    /// no saved budget on it starts from the nearer end of the list.
    fn step(&mut self, forward: bool) {
        let at = self
            .loaded
            .as_ref()
            .and_then(|name| self.saved.iter().position(|saved| saved == name));
        let to = match (at, forward) {
            (Some(at), true) => Some(at + 1),
            (Some(at), false) => at.checked_sub(1),
            (None, true) => Some(0),
            (None, false) => self.saved.len().checked_sub(1),
        };
        self.wanted = to.and_then(|to| self.saved.get(to)).cloned();
        self.open_requested = self.wanted.is_some();
    }

    /// Fills one row per account the filter keeps, keeping figures already
    /// typed: a row that holds any stays even when the filter, or the chart,
    /// no longer has its account, so saving again cannot lose it.
    pub fn fill_from_chart(&mut self, chart: &Chart) {
        let mut typed = std::mem::take(&mut self.rows);
        for account in chart.accounts() {
            let shown =
                self.filter.keeps(account.kind) && (self.show_inactive || !account.inactive);
            let existing = typed
                .iter()
                .position(|row| row.account == account.number)
                .map(|at| typed.remove(at));
            match existing {
                Some(row) if shown || row.has_figures() => self.rows.push(row),
                None if shown => self.rows.push(BudgetRow {
                    account: account.number.clone(),
                    description: account.description.clone(),
                    months: vec![String::new(); 12],
                }),
                _ => {}
            }
        }
        self.rows
            .extend(typed.into_iter().filter(BudgetRow::has_figures));
    }

    pub fn total(&self) -> Cents {
        self.rows
            .iter()
            .fold(Cents::ZERO, |sum, row| sum + row.total())
    }
}

/// The window's toolbar, in the reference's order (capture p-217).
pub const TOOLBAR: [&str; 15] = [
    "Close",
    "New",
    "Save",
    "Save As",
    "Print",
    "Delete",
    "Rename",
    "Import",
    "AutoFill",
    "Excel",
    "Note",
    "Calc",
    "Reports",
    "Attachments",
    "Help",
];

/// The last day of a month, so the headings read 1/31/26 as the reference's do.
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 30,
    }
}

pub fn draw_budget(ui: &mut egui::Ui, window: &mut BudgetWindow) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            if ui.button(caption).clicked() && (caption == "Save" || caption == "Save As") {
                window.save_requested = true;
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.small_button("?");
            ui.label(egui::RichText::new("Maintain Budgets").size(15.0));
        });
    });
    ui.horizontal(|ui| {
        ui.label("Budget Name:");
        ui.add(egui::TextEdit::singleline(&mut window.name).desired_width(190.0));
        let lookup = ui.small_button("..");
        egui::Popup::menu(&lookup).show(|ui| {
            if window.saved.is_empty() {
                ui.label("No budgets are saved.");
            }
            for name in &window.saved {
                if ui.button(name.as_str()).clicked() {
                    window.wanted = Some(name.clone());
                    window.open_requested = true;
                }
            }
        });
        if ui.small_button("<").clicked() {
            window.step(false);
        }
        if ui.small_button(">").clicked() {
            window.step(true);
        }
    });
    ui.horizontal(|ui| {
        ui.label("Description:");
        ui.add(egui::TextEdit::singleline(&mut window.description).desired_width(250.0));
    });
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label("Account Filters");
        ui.horizontal(|ui| {
            ui.label("Type");
            egui::ComboBox::from_id_salt("budget-filter")
                .selected_text(window.filter.label())
                .show_ui(ui, |ui| {
                    for filter in [
                        BudgetFilter::IncomeStatement,
                        BudgetFilter::BalanceSheet,
                        BudgetFilter::All,
                    ] {
                        ui.selectable_value(&mut window.filter, filter, filter.label());
                    }
                });
            ui.add_space(20.0);
            ui.label("Department Mask:");
            // The reference filters by department; a budget here keeps no
            // department mask, so the box is drawn and left empty.
            let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(90.0));
            ui.add_space(20.0);
            ui.checkbox(&mut window.show_inactive, "Show Inactive");
        });
    });
    ui.horizontal(|ui| {
        ui.label("View");
        ui.label("2026");
    });
    egui::ScrollArea::both().max_height(280.0).show(ui, |ui| {
        egui::Grid::new("budget-grid")
            .num_columns(14)
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Accounts");
                ui.strong("Total");
                for month in 1..=12 {
                    ui.strong(format!(
                        "{}/{}/{:02}",
                        month,
                        days_in_month(window.year, month),
                        window.year % 100
                    ));
                }
                ui.end_row();
                for row in &mut window.rows {
                    ui.label(format!("{} {}", row.account, row.description));
                    ui.label(row.total().display());
                    for cell in &mut row.months {
                        ui.add(egui::TextEdit::singleline(cell).desired_width(60.0));
                    }
                    ui.end_row();
                }
            });
    });
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        ui.label("Total");
        ui.label(window.total().display());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chart() -> Chart {
        let mut chart = Chart::default();
        for (number, description, kind) in [
            ("1010", "Cash on Hand", AccountType::Cash),
            ("4000", "Professional Fees", AccountType::Income),
            ("6000", "Wages Expense", AccountType::Expenses),
        ] {
            chart
                .add(Chart::new_account(number, description, kind))
                .expect("account");
        }
        chart
    }

    #[test]
    fn the_type_filter_keeps_income_statement_accounts_only() {
        let mut window = BudgetWindow::new();
        window.fill_from_chart(&chart());
        let numbers: Vec<&str> = window.rows.iter().map(|row| row.account.as_str()).collect();
        assert_eq!(numbers, ["4000", "6000"]);
        window.filter = BudgetFilter::BalanceSheet;
        window.fill_from_chart(&chart());
        assert_eq!(window.rows.len(), 1);
        assert_eq!(window.rows[0].account, "1010");
    }

    #[test]
    fn a_row_with_figures_survives_the_filter_and_a_smaller_chart() {
        let mut window = BudgetWindow::new();
        window.fill_from_chart(&chart());
        window.rows[0].months[0] = "100.00".into();
        window.filter = BudgetFilter::BalanceSheet;
        window.fill_from_chart(&chart());
        let numbers: Vec<&str> = window.rows.iter().map(|row| row.account.as_str()).collect();
        assert_eq!(numbers, ["1010", "4000"]);
        window.fill_from_chart(&Chart::default());
        assert_eq!(window.rows.len(), 1);
        assert_eq!(window.total(), Cents::from_cents(10_000));
    }

    #[test]
    fn a_rows_total_is_the_sum_of_its_months() {
        let row = BudgetRow {
            account: "4000".into(),
            description: "Professional Fees".into(),
            months: vec![
                "100.00".into(),
                "200.00".into(),
                "".into(),
                "".into(),
                "".into(),
                "".into(),
                "".into(),
                "".into(),
                "".into(),
                "".into(),
                "".into(),
                "".into(),
            ],
        };
        assert_eq!(row.total(), Cents::from_cents(30_000));
    }

    #[test]
    fn a_budget_round_trips_through_the_company_settings() {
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
        let mut window = BudgetWindow::new();
        window.name = "Synthetic Budget".into();
        window.rows = vec![BudgetRow {
            account: "4000".into(),
            description: "Professional Fees".into(),
            months: vec!["100.00".into(); 12],
        }];
        window.store(&mut db).expect("save");
        let loaded = BudgetWindow::load(&db, "Synthetic Budget");
        assert_eq!(loaded.rows[0].total(), Cents::from_cents(120_000));
    }

    #[test]
    fn a_nameless_budget_is_refused_in_the_reference_wording() {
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
        let mut window = BudgetWindow::new();
        assert_eq!(
            window.store(&mut db),
            Err("You must enter a value in the Budget Name field before continuing.".to_string())
        );
    }
}
