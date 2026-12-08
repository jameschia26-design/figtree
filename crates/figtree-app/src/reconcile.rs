//! Account Reconciliation: the window that marks register lines cleared and
//! proves the statement agrees with the books.
//!
//! The panel wording and column set come from capture p-207. The arithmetic is
//! `figtree_core::bankrec`, so the window never decides on its own.

use figtree_core::bankrec::{ReconcileError, Reconciliation, RegisterLine};
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

pub const STORE_PREFIX: &str = "bankrec.";

/// What a register line is, for the three outstanding-item reports.
pub fn kind_of(reference: &str, amount: Cents) -> &'static str {
    let reference = reference.trim().to_ascii_lowercase();
    if amount < Cents::ZERO && reference.starts_with("check") {
        "Check"
    } else if amount > Cents::ZERO && reference.starts_with("receipt") {
        "Deposit"
    } else if amount < Cents::ZERO {
        "Check"
    } else if amount > Cents::ZERO {
        "Deposit"
    } else {
        "Other"
    }
}

/// One reconciliation line as it is kept on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredLine {
    pub reference: String,
    pub payee: String,
    pub date: String,
    pub amount: Cents,
    pub cleared: bool,
    pub kind: String,
}

/// The reconciliation of one bank account: the snapshot the three outstanding
/// item reports and the bank deposit report print from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredRec {
    pub account: String,
    pub description: String,
    pub statement_date: String,
    pub statement_balance: Cents,
    pub lines: Vec<StoredLine>,
}

impl StoredRec {
    pub fn label(&self) -> String {
        format!("{} - {}", self.account, self.description)
    }
}

/// Every stored reconciliation, in account order.
pub fn stored(db: &figtree_store::CompanyDb) -> Vec<StoredRec> {
    let mut out: Vec<StoredRec> = db
        .settings_with_prefix(STORE_PREFIX)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(_key, text)| serde_json::from_str::<StoredRec>(&text).ok())
        .collect();
    out.sort_by(|a, b| a.account.cmp(&b.account));
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconcileView {
    pub account: String,
    pub description: String,
    pub statement_date: String,
    pub statement_balance: String,
    pub lines: Vec<ReconcileLine>,
    /// The refusal the window shows when OK cannot save.
    pub notice: Option<String>,
    /// Set by OK, so the shell can finish and keep the reconciliation.
    pub accept_requested: bool,
}

/// One row of the reconciliation grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconcileLine {
    pub id: uuid::Uuid,
    pub reference: String,
    pub payee: String,
    pub date: String,
    /// Positive is a deposit, negative a payment, matching `bankrec`.
    pub amount: Cents,
    pub cleared: bool,
}

impl ReconcileView {
    pub fn new(account: String, description: String, statement_date: String) -> Self {
        Self {
            account,
            description,
            statement_date,
            statement_balance: String::new(),
            lines: Vec::new(),
            notice: None,
            accept_requested: false,
        }
    }

    /// The reconciliation to keep on disk.
    pub fn stored(&self) -> StoredRec {
        StoredRec {
            account: self.account.clone(),
            description: self.description.clone(),
            statement_date: self.statement_date.clone(),
            statement_balance: self.statement_balance(),
            lines: self
                .lines
                .iter()
                .map(|line| StoredLine {
                    reference: line.reference.clone(),
                    payee: line.payee.clone(),
                    date: line.date.clone(),
                    amount: line.amount,
                    cleared: line.cleared,
                    kind: kind_of(&line.reference, line.amount).to_string(),
                })
                .collect(),
        }
    }

    /// Keeps the reconciliation under its account, replacing any earlier one.
    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(&self.stored()).map_err(|e| e.to_string())?;
        db.set_setting(&format!("{STORE_PREFIX}{}", self.account), &text)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Marks cleared the lines an earlier reconciliation cleared.
    pub fn restore_cleared(&mut self, saved: &StoredRec) {
        for line in &mut self.lines {
            line.cleared = saved.lines.iter().any(|saved_line| {
                saved_line.cleared
                    && saved_line.reference == line.reference
                    && saved_line.date == line.date
                    && saved_line.amount == line.amount
            });
        }
    }

    /// The two headings the reference prints over the grid.
    pub fn cleared_counts(&self) -> (String, String) {
        let deposits: Cents = self
            .lines
            .iter()
            .filter(|line| line.cleared && line.amount > Cents::ZERO)
            .fold(Cents::ZERO, |sum, line| sum + line.amount);
        let checks: Cents = self
            .lines
            .iter()
            .filter(|line| line.cleared && line.amount < Cents::ZERO)
            .fold(Cents::ZERO, |sum, line| sum - line.amount);
        (
            format!(
                "Checks and Bank Debits - Cleared {} for {}",
                self.lines
                    .iter()
                    .filter(|l| l.cleared && l.amount < Cents::ZERO)
                    .count(),
                checks.display()
            ),
            format!(
                "Deposits and Bank Credits - Cleared {} for {}",
                self.lines
                    .iter()
                    .filter(|l| l.cleared && l.amount > Cents::ZERO)
                    .count(),
                deposits.display()
            ),
        )
    }

    /// The reconciliation this window would save, from what is on screen.
    pub fn reconciliation(&self) -> Reconciliation {
        let mut reconciliation = Reconciliation::new(
            &self.account,
            &self.statement_date,
            self.statement_balance(),
        );
        for line in &self.lines {
            reconciliation.add_line(RegisterLine {
                id: line.id,
                date: line.date.clone(),
                amount: line.amount,
                cleared: line.cleared,
            });
        }
        reconciliation
    }

    pub fn statement_balance(&self) -> Cents {
        Cents::from_str_amount(self.statement_balance.trim()).unwrap_or(Cents::ZERO)
    }

    /// Marks every line on or before the statement date cleared, as Range does.
    pub fn clear_through_statement_date(&mut self) {
        let mut reconciliation = self.reconciliation();
        reconciliation.clear_through_statement_date();
        let cleared: std::collections::BTreeSet<uuid::Uuid> = reconciliation
            .lines
            .iter()
            .filter(|l| l.cleared)
            .map(|l| l.id)
            .collect();
        for line in &mut self.lines {
            line.cleared = cleared.contains(&line.id);
        }
    }

    /// The reference's own refusal when the window does not balance.
    pub fn finish(&self) -> Result<Cents, String> {
        match self.reconciliation().finish() {
            Ok(result) => Ok(result.difference),
            Err(ReconcileError::Outstanding { .. }) => {
                Err("The reconciliation is not in balance.".to_string())
            }
            Err(error) => Err(error.to_string()),
        }
    }
}

/// The window's toolbar, in the reference's order (capture p-207).
pub const TOOLBAR: [&str; 12] = [
    "Cancel", "OK", "Range", "Print", "Find", "Row", "Banking", "Import", "Detail", "Adjust",
    "Reports", "Help",
];

pub fn draw_reconcile(ui: &mut egui::Ui, view: &mut ReconcileView) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            let pressed = ui.button(caption).clicked();
            if !pressed {
                continue;
            }
            match caption {
                "OK" => view.accept_requested = true,
                "Range" => view.clear_through_statement_date(),
                _ => {}
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Account to Reconcile:");
        ui.add(egui::TextEdit::singleline(&mut view.account).desired_width(90.0));
        let _ = ui.small_button("..");
        ui.label(view.description.clone());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new("Account Reconciliation").size(15.0));
        });
    });
    let (checks, deposits) = view.cleared_counts();
    ui.label(checks);
    ui.label(deposits);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::TextEdit::singleline(&mut view.statement_date).desired_width(110.0));
            ui.label("Statement Date:");
            ui.add_space(20.0);
            ui.label("All, Deposits and Bank Credits First");
            ui.label("Show:");
        });
    });
    egui::Grid::new("reconcile-grid")
        .num_columns(6)
        .striped(true)
        .show(ui, |ui| {
            for heading in [
                "Status",
                "Reference",
                "Deposit/Bank Credit",
                "Check/Bank Debit",
                "Date",
                "Payees/Description",
            ] {
                ui.strong(heading);
            }
            ui.end_row();
            for line in &mut view.lines {
                ui.checkbox(&mut line.cleared, "");
                ui.label(line.reference.clone());
                ui.label(if line.amount > Cents::ZERO {
                    line.amount.display()
                } else {
                    String::new()
                });
                ui.label(if line.amount < Cents::ZERO {
                    (Cents::ZERO - line.amount).display()
                } else {
                    String::new()
                });
                ui.label(line.date.clone());
                ui.label(line.payee.clone());
                ui.end_row();
            }
        });
    // The reference keeps a key of what the status column's marks mean.
    ui.horizontal(|ui| {
        ui.label("Key:");
        for (colour, caption) in [
            (egui::Color32::from_rgb(0x00, 0x00, 0x80), "Uncleared"),
            (egui::Color32::from_rgb(0x00, 0x80, 0x00), "Cleared"),
            (egui::Color32::from_rgb(0x00, 0x80, 0x80), "AutoCleared"),
            (egui::Color32::from_rgb(0xC0, 0x00, 0x00), "New Bank Record"),
        ] {
            let (response, painter) =
                ui.allocate_painter(egui::vec2(12.0, 12.0), egui::Sense::hover());
            painter.rect_filled(response.rect.shrink(1.0), 0.0, colour);
            ui.label(caption);
        }
    });
    let result = view.reconciliation().evaluate();
    let outstanding_checks = view
        .lines
        .iter()
        .filter(|line| !line.cleared && line.amount < Cents::ZERO)
        .fold(Cents::ZERO, |sum, line| sum - line.amount);
    let deposits_in_transit = view
        .lines
        .iter()
        .filter(|line| !line.cleared && line.amount > Cents::ZERO)
        .fold(Cents::ZERO, |sum, line| sum + line.amount);
    let gl_balance = view
        .lines
        .iter()
        .fold(Cents::ZERO, |sum, line| sum + line.amount);
    ui.separator();
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Interest Income:");
                let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(70.0));
            });
            ui.horizontal(|ui| {
                ui.label("Date:");
                ui.add(egui::TextEdit::singleline(&mut view.statement_date).desired_width(100.0));
            });
            ui.horizontal(|ui| {
                ui.label("Account:");
                let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(100.0));
            });
            ui.horizontal(|ui| {
                ui.label("Imported Interest:");
                let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(70.0));
            });
        });
        ui.add_space(20.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Service Charges:");
                let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(70.0));
            });
            ui.horizontal(|ui| {
                ui.label("Date:");
                let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(100.0));
            });
            ui.horizontal(|ui| {
                ui.label("Account:");
                let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(100.0));
            });
            ui.horizontal(|ui| {
                ui.label("Imported Charges:");
                let _ = ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(70.0));
            });
        });
        ui.add_space(20.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Statement Ending Balance:");
                ui.add(egui::TextEdit::singleline(&mut view.statement_balance).desired_width(80.0));
            });
            for (caption, value) in [
                ("- Outstanding Checks", outstanding_checks),
                ("+ Deposits in Transit", deposits_in_transit),
                ("- GL (System) Balance", gl_balance),
                ("= Unreconciled Difference", result.difference),
            ] {
                ui.horizontal(|ui| {
                    ui.label(caption);
                    ui.monospace(value.display());
                });
            }
            let _ = ui.button("Beginning Transactions");
        });
    });
    if let Some(notice) = &view.notice {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), notice.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_reconciliation_is_read_back_and_marks_its_cleared_lines() {
        let db = figtree_store::CompanyDb::open_memory().expect("db");
        let mut view = ReconcileView::new(
            "1020".into(),
            "Checking Account".into(),
            "12/31/2026".into(),
        );
        view.lines = vec![ReconcileLine {
            id: uuid::Uuid::new_v4(),
            reference: "Check 1001".into(),
            payee: "Synthetic Vendor".into(),
            date: "12/7/2026".into(),
            amount: Cents::from_cents(-50_000),
            cleared: true,
        }];
        view.store(&db).expect("store");
        let saved = stored(&db);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].label(), "1020 - Checking Account");
        assert_eq!(saved[0].lines[0].kind, "Check");

        let mut reopened = ReconcileView::new(
            "1020".into(),
            "Checking Account".into(),
            "12/31/2026".into(),
        );
        reopened.lines = view.lines.clone();
        reopened.lines[0].cleared = false;
        reopened.restore_cleared(&saved[0]);
        assert!(reopened.lines[0].cleared);
        db.set_setting("bankrec.1020", "{}").expect("break");
        assert!(stored(&db).is_empty());
    }

    fn view() -> ReconcileView {
        let mut view =
            ReconcileView::new("1010".into(), "Cash on Hand".into(), "12/31/2026".into());
        view.statement_balance = "3,000.00".into();
        view.lines = vec![
            ReconcileLine {
                id: uuid::Uuid::new_v4(),
                reference: "GJ1".into(),
                payee: String::new(),
                date: "12/5/2026".into(),
                amount: Cents::from_cents(500_000),
                cleared: true,
            },
            ReconcileLine {
                id: uuid::Uuid::new_v4(),
                reference: "GJ3".into(),
                payee: String::new(),
                date: "12/15/2026".into(),
                amount: Cents::from_cents(-200_000),
                cleared: true,
            },
        ];
        view
    }

    #[test]
    fn cleared_counts_match_the_two_headings() {
        let view = view();
        let (checks, deposits) = view.cleared_counts();
        assert_eq!(checks, "Checks and Bank Debits - Cleared 1 for 2,000.00");
        assert_eq!(
            deposits,
            "Deposits and Bank Credits - Cleared 1 for 5,000.00"
        );
    }

    #[test]
    fn a_matching_statement_balances_and_a_wrong_one_says_so() {
        let view = view();
        assert_eq!(view.finish(), Ok(Cents::ZERO));
        let mut wrong = view.clone();
        wrong.statement_balance = "4,000.00".into();
        assert_eq!(
            wrong.finish(),
            Err("The reconciliation is not in balance.".to_string())
        );
    }

    #[test]
    fn range_clears_only_the_lines_up_to_the_statement_date() {
        let mut view = view();
        view.statement_date = "12/10/2026".into();
        view.clear_through_statement_date();
        assert!(view.lines[0].cleared);
        assert!(!view.lines[1].cleared);
    }
}
