//! Maintain Budgets: a monthly figure for each account, kept by name.
//!
//! Field order, the Type filter and the account/month grid come from capture
//! p-217. Budgets are stored in the company's settings as JSON so a new window
//! needs no schema change.

use figtree_core::account::{AccountType, Chart};
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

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
    pub rows: Vec<BudgetRow>,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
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
            rows: Vec::new(),
            save_requested: false,
            message: None,
        }
    }

    /// Loads a budget by name from the company's settings.
    pub fn load(db: &figtree_store::CompanyDb, name: &str) -> Self {
        let mut window = db
            .setting(&format!("budget.{name}"))
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<Self>(&text).ok())
            .unwrap_or_default();
        window.name = name.to_string();
        window.save_requested = false;
        window.message = None;
        window
    }

    pub fn store(&self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err(
                "You must enter a value in the Budget Name field before continuing.".into(),
            );
        }
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting(&format!("budget.{}", self.name.trim()), &text)
            .map_err(|error| error.to_string())
    }

    /// Fills one row per account the filter keeps, keeping figures already typed.
    pub fn fill_from_chart(&mut self, chart: &Chart) {
        let mut rows = Vec::new();
        for account in chart.accounts() {
            if !self.filter.keeps(account.kind) {
                continue;
            }
            if account.inactive && !self.show_inactive {
                continue;
            }
            let existing = self
                .rows
                .iter()
                .find(|row| row.account == account.number)
                .cloned();
            rows.push(existing.unwrap_or_else(|| BudgetRow {
                account: account.number.clone(),
                description: account.description.clone(),
                months: vec![String::new(); 12],
            }));
        }
        self.rows = rows;
    }

    pub fn total(&self) -> Cents {
        self.rows
            .iter()
            .fold(Cents::ZERO, |sum, row| sum + row.total())
    }
}

pub fn draw_budget(ui: &mut egui::Ui, window: &mut BudgetWindow) {
    egui::Grid::new("budget-head")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Budget Name");
            ui.text_edit_singleline(&mut window.name);
            ui.end_row();
            ui.label("Description");
            ui.text_edit_singleline(&mut window.description);
            ui.end_row();
        });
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
        ui.checkbox(&mut window.show_inactive, "Show Inactive");
    });
    ui.separator();
    egui::ScrollArea::both().max_height(300.0).show(ui, |ui| {
        egui::Grid::new("budget-grid")
            .num_columns(14)
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Account");
                ui.strong("Total");
                for month in 1..=12 {
                    ui.strong(format!("{month}"));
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
        if ui.button("Save").clicked() {
            window.save_requested = true;
        }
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
        let window = BudgetWindow::new();
        assert_eq!(
            window.store(&mut db),
            Err("You must enter a value in the Budget Name field before continuing.".to_string())
        );
    }
}
