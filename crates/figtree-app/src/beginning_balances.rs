//! Chart of Accounts Beginning Balances (dialog template
//! `pawlegacy.dll:282`, 405 x 215).
//!
//! The window, its two explanatory paragraphs, the four summary rows and the
//! six buttons come from the template. The arithmetic is the prose's own: the
//! trial balance is in balance when assets plus expenses equal liabilities plus
//! equity plus income, and the difference posts to the beginning-balance
//! equity account.
//!
//! Which summary row puts which figure in which column was not observed (every
//! figure on the template is 0.00), so the figures are computed and named here
//! and no column pairing is claimed.

use figtree_core::account::AccountType;
use figtree_core::money::Cents;

pub const TITLE: &str = "Chart of Accounts Beginning Balances";
pub const AS_OF: &str = "Beginning Balances as of $$$";
pub const TRIAL_NOTE: &str = "The Trial Balance is made up of the balances of all accounts.  In order for the Trial Balance to be in balance, the sum of Assets and Expenses should equal the sum of Liabilities, Equity, and Income.";
pub const TOTAL_LABEL: &str = "Total:";
pub const TRIAL_LABEL: &str = "Trial Balance:";
pub const EQUITY_NOTE: &str = "(Difference posts to Beg Bal Equity)";
pub const NET_NOTE: &str = "Net Income is the difference of Income and Expense account values.  The Income and Expense values making up Net Income are already included in the total.";
pub const INCOME_LABEL: &str = "Income - Expenses:";
pub const NET_LABEL: &str = "Net Income:";
pub const BUTTONS: [&str; 6] = ["Cancel", "OK", "Ne", "Find", "Findnext", "Help"];

/// One account's beginning balance, as a single signed amount in cents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceRow {
    pub number: String,
    pub description: String,
    pub kind: AccountType,
    pub amount: Cents,
}

impl BalanceRow {
    /// Assets and expenses belong on the debit side of the trial balance; the
    /// core already knows which types carry a credit balance.
    fn is_debit(&self) -> bool {
        !self.kind.is_credit_balance()
    }
}

/// The four summary figures and the difference that posts to equity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    pub debits: Cents,
    pub credits: Cents,
    /// Debits less credits: this is what the beginning-balance equity takes.
    pub difference: Cents,
    pub income: Cents,
    pub expenses: Cents,
    pub net_income: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChartBeginningBalances {
    /// The date the balances are as of, as the header prints it.
    pub as_of: String,
    pub rows: Vec<BalanceRow>,
    pub ok_requested: bool,
}

impl ChartBeginningBalances {
    /// Draws the window as its template lays it out (pawlegacy.dll:282). The
    /// toolbar carries the template's own button names, including its two
    /// abbreviated ones.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for label in BUTTONS {
                let shown = label.trim_start_matches('&');
                if ui.button(shown).clicked() && shown == "OK" {
                    self.ok_requested = true;
                }
            }
        });
        ui.separator();
        ui.label(AS_OF.replace("$$$", &self.as_of));
        ui.group(|ui| {
            ui.set_min_width(430.0);
            egui::Grid::new("beginning-balances")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    for heading in ["Account", "Description", "Amount"] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    for row in &self.rows {
                        ui.label(row.number.clone());
                        ui.label(row.description.clone());
                        ui.monospace(row.amount.display());
                        ui.end_row();
                    }
                });
        });
        ui.label(TRIAL_NOTE);
        let totals = self.totals();
        for (caption, debit, credit) in [
            (TOTAL_LABEL, totals.debits, totals.credits),
            (TRIAL_LABEL, totals.difference, Cents::ZERO),
        ] {
            ui.horizontal(|ui| {
                ui.label(caption);
                ui.monospace(debit.display());
                ui.monospace(credit.display());
            });
        }
        ui.label(EQUITY_NOTE);
        ui.label(NET_NOTE);
        ui.horizontal(|ui| {
            ui.label(INCOME_LABEL);
            ui.monospace(totals.expenses.display());
            ui.monospace(totals.income.display());
        });
        ui.horizontal(|ui| {
            ui.label(NET_LABEL);
            ui.monospace(totals.net_income.display());
        });
    }

    /// Sum the rows the way the paragraph describes them.
    pub fn totals(&self) -> Totals {
        let mut debits = Cents::ZERO;
        let mut credits = Cents::ZERO;
        let mut income = Cents::ZERO;
        let mut expenses = Cents::ZERO;
        for row in &self.rows {
            if row.amount > Cents::ZERO {
                debits += row.amount;
            } else {
                credits += Cents::from_cents(-row.amount.cents());
            }
            match row.kind {
                AccountType::Income => income += row.amount,
                AccountType::Expenses => expenses += row.amount,
                _ => {}
            }
        }
        Totals {
            debits,
            credits,
            difference: Cents::from_cents(debits.cents() - credits.cents()),
            income,
            expenses,
            net_income: Cents::from_cents(income.cents() - expenses.cents()),
        }
    }

    /// Whether the trial balance already balances.
    pub fn in_balance(&self) -> bool {
        self.totals().difference == Cents::ZERO
    }

    /// The rows the debit and credit totals each cover, for the summary text.
    pub fn debit_side_len(&self) -> usize {
        self.rows.iter().filter(|row| row.is_debit()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: AccountType, cents: i64) -> BalanceRow {
        BalanceRow {
            number: String::new(),
            description: String::new(),
            kind,
            amount: Cents::from_cents(cents),
        }
    }

    #[test]
    fn a_balanced_chart_has_no_difference() {
        let screen = ChartBeginningBalances {
            as_of: "1/1/26".into(),
            rows: vec![
                row(AccountType::FixedAssets, 100_000),
                row(AccountType::Expenses, 25_000),
                row(AccountType::AccountsPayable, -50_000),
                row(AccountType::EquityRetainedEarnings, -75_000),
            ],
            ok_requested: false,
        };
        let totals = screen.totals();
        assert_eq!(totals.debits, Cents::from_cents(125_000));
        assert_eq!(totals.credits, Cents::from_cents(125_000));
        assert_eq!(totals.difference, Cents::ZERO);
        assert!(screen.in_balance());
        assert_eq!(screen.debit_side_len(), 2);
    }

    #[test]
    fn an_unbalanced_chart_names_the_equity_difference() {
        let screen = ChartBeginningBalances {
            rows: vec![
                row(AccountType::FixedAssets, 10_000),
                row(AccountType::EquityRetainedEarnings, -6_000),
            ],
            ..Default::default()
        };
        let totals = screen.totals();
        assert_eq!(totals.difference, Cents::from_cents(4_000));
        assert!(!screen.in_balance());
    }

    #[test]
    fn net_income_is_income_less_expenses() {
        let screen = ChartBeginningBalances {
            rows: vec![
                row(AccountType::Income, -90_000),
                row(AccountType::Expenses, 30_000),
            ],
            ..Default::default()
        };
        let totals = screen.totals();
        assert_eq!(totals.income, Cents::from_cents(-90_000));
        assert_eq!(totals.expenses, Cents::from_cents(30_000));
        assert_eq!(totals.net_income, Cents::from_cents(-120_000));
    }
}

/// Which beginning-balance window a party-style one is: the customer, vendor,
/// employee or job dialog. Each template names its own columns and footers
/// (pawlegacy.dll 290, 291, 298, 289), so the window prints those.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalancesKind {
    Customer,
    Vendor,
    Employee,
    Job,
}

impl BalancesKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Customer => "Customer Beginning Balances",
            Self::Vendor => "Vendor Beginning Balances",
            Self::Employee => "Employee Beginning Balances",
            Self::Job => "Job Beginning Balances",
        }
    }

    /// The toolbar, in the template's order.
    pub fn toolbar(self) -> &'static [&'static str] {
        match self {
            Self::Employee => &["Close", "Save", "Help"],
            Self::Customer | Self::Vendor | Self::Job => {
                &["Close", "Save", "Find", "Findnext", "Add", "Remove", "Help"]
            }
        }
    }

    /// The line above the grid; the job template heads its grid instead.
    pub fn header(self) -> &'static str {
        match self {
            Self::Customer => "Cust. ID\t\t\t\tName\t\t\t\t\t\tAmount",
            Self::Vendor => "Vend. ID\t\t\tName\t\t\t\t\tAmount",
            Self::Employee => "Employee ID",
            Self::Job => "Job ID\tDescription\tBeginning Balance",
        }
    }

    /// The grid's own column headings.
    pub fn columns(self) -> &'static [&'static str] {
        match self {
            Self::Customer | Self::Vendor => &[
                "Invoice Number",
                "Date",
                "Purchase Order Number",
                "Amount",
                "Account",
            ],
            Self::Employee => &["Payroll Field", "Total"],
            Self::Job => &["Phase ID", "Cost Code ID", "Date", "Expenses", "Revenues"],
        }
    }

    /// The footer lines, each with the value the window prints beside it.
    pub fn footers(self) -> &'static [&'static str] {
        match self {
            Self::Customer | Self::Vendor => &["Account Balance:", "Number of Transactions:"],
            Self::Employee => &["Dates:", "Net Check:"],
            Self::Job => &["Total Job Balances:", "Total:", "Number of Entries:"],
        }
    }
}

/// A customer, vendor, employee or job beginning-balance window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyBalances {
    pub kind: BalancesKind,
    pub rows: Vec<Vec<String>>,
    pub values: Vec<String>,
    pub ok_requested: bool,
}

impl PartyBalances {
    pub fn new(kind: BalancesKind) -> Self {
        Self {
            kind,
            rows: Vec::new(),
            values: vec![String::new(); kind.footers().len()],
            ok_requested: false,
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for label in self.kind.toolbar() {
                if ui.button(*label).clicked() && *label == "Save" {
                    self.ok_requested = true;
                }
            }
        });
        ui.separator();
        ui.label(self.kind.header());
        egui::Grid::new(("party-balances", self.kind.title()))
            .num_columns(self.kind.columns().len())
            .striped(true)
            .show(ui, |ui| {
                for heading in self.kind.columns() {
                    ui.strong(*heading);
                }
                ui.end_row();
                let width = self.kind.columns().len();
                for row in &self.rows {
                    for cell in row.iter().take(width) {
                        ui.label(cell.clone());
                    }
                    for _ in row.len()..width {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
        for (index, caption) in self.kind.footers().iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(*caption);
                ui.monospace(self.values.get(index).cloned().unwrap_or_default());
            });
        }
    }
}

#[cfg(test)]
mod party_tests {
    use super::*;

    #[test]
    fn every_kind_names_its_own_toolbar_and_footers() {
        assert_eq!(BalancesKind::Employee.toolbar().len(), 3);
        assert_eq!(BalancesKind::Customer.toolbar().len(), 7);
        assert_eq!(BalancesKind::Vendor.title(), "Vendor Beginning Balances");
        assert_eq!(
            BalancesKind::Job.footers(),
            ["Total Job Balances:", "Total:", "Number of Entries:"]
        );
        let window = PartyBalances::new(BalancesKind::Employee);
        assert_eq!(window.values.len(), BalancesKind::Employee.footers().len());
    }
}
