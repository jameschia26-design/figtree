//! Account Register: the checkbook view of one cash account.
//!
//! Column set, running balance and the bottom total come from capture p-206.
//! The reference keeps one blank row at the foot of the grid for a new cheque or
//! deposit; [`RegisterDraft`] is that row.

use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;

/// The blank row the operator types a new cheque or deposit into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterDraft {
    pub date: String,
    pub reference: String,
    /// The other side of the entry: the account the money came from or went to.
    pub offset_account: String,
    pub memo: String,
    pub amount: String,
    pub payment: bool,
    pub error: Option<String>,
}

impl Default for RegisterDraft {
    fn default() -> Self {
        Self {
            date: figtree_core::arap::Date::today().us_long(),
            reference: String::new(),
            offset_account: String::new(),
            memo: String::new(),
            amount: "0.00".into(),
            payment: true,
            error: None,
        }
    }
}

impl RegisterDraft {
    /// The entry this row makes, or the wording the window shows instead.
    pub fn entry(
        &self,
        account: &str,
        period: figtree_core::period::Period,
    ) -> Result<figtree_core::journal::JournalEntry, String> {
        // Captured order (p-543, p-544): the date is asked for first, then the
        // GL account, and only then the amount.
        let date = figtree_core::arap::Date::parse(self.date.trim())
            .map_err(|_| "You must enter a date.".to_string())?;
        if self.offset_account.trim().is_empty() {
            return Err("You must enter a GL account.".to_string());
        }
        let amount = Cents::from_str_amount(self.amount.trim())
            .map_err(|_| "The amount is not a valid amount.".to_string())?;
        if amount <= Cents::ZERO {
            return Err("The amount must be more than zero.".to_string());
        }
        let row = if self.payment {
            figtree_core::journal::JournalRow::credit(account, &self.memo, amount)
        } else {
            figtree_core::journal::JournalRow::debit(account, &self.memo, amount)
        };
        let other = if self.payment {
            figtree_core::journal::JournalRow::debit(&self.offset_account, &self.memo, amount)
        } else {
            figtree_core::journal::JournalRow::credit(&self.offset_account, &self.memo, amount)
        };
        Ok(figtree_core::journal::JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: format!("{:04}-{:02}-{:02}", date.year, date.month, date.day),
            period,
            reference: self.reference.clone(),
            description: if self.payment {
                format!("Payment {}", self.reference)
            } else {
                format!("Receipt {}", self.reference)
            },
            reversing: false,
            rows: vec![other, row],
            posted: true,
        })
    }
}

/// What the open register window holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisterView {
    pub account: String,
    pub description: String,
    pub rows: Vec<RegisterRow>,
    /// The blank entry row, open once the operator starts typing.
    pub draft: Option<RegisterDraft>,
    /// The Split Transaction window, open when the row is being split.
    pub split: Option<SplitTransaction>,
    /// OK was pressed in the Split Transaction window.
    pub split_ok_requested: bool,
    /// Set by the entry row's Save box, read by the shell.
    pub save_requested: bool,
}

impl RegisterView {
    pub fn new(account: String, description: String, entries: &[JournalEntry]) -> Self {
        let rows = register_rows(entries, &account);
        Self {
            account,
            description,
            rows,
            draft: None,
            split: None,
            split_ok_requested: false,
            save_requested: false,
        }
    }

    pub fn closing_balance(&self) -> Cents {
        self.rows
            .last()
            .map(|row| row.balance)
            .unwrap_or(Cents::ZERO)
    }
}

/// One line of the Split Transaction window (capture p-545).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SplitLine {
    pub account: String,
    pub description: String,
    pub amount: String,
    pub job: String,
}

/// The Split Transaction window: the register's one entry spread over several
/// accounts (capture p-545). The reference shows Amount Distributed, Amount
/// Remaining and Transaction Total under the grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitTransaction {
    pub lines: Vec<SplitLine>,
    pub error: Option<String>,
}

impl Default for SplitTransaction {
    fn default() -> Self {
        Self::new()
    }
}

impl SplitTransaction {
    pub fn new() -> Self {
        Self {
            lines: vec![SplitLine::default()],
            error: None,
        }
    }

    fn amount_of(line: &SplitLine) -> Cents {
        Cents::from_str_amount(line.amount.trim()).unwrap_or(Cents::ZERO)
    }

    /// The figure under "Amount Distributed".
    pub fn distributed(&self) -> Cents {
        self.lines
            .iter()
            .fold(Cents::ZERO, |sum, line| sum + Self::amount_of(line))
    }

    /// The figure under "Amount Remaining": what the total still needs.
    pub fn remaining(&self, total: Cents) -> Cents {
        total - self.distributed()
    }

    /// The split is ready when every line names an account and the total is met.
    pub fn ready(&self, total: Cents) -> bool {
        !self.lines.is_empty()
            && self
                .lines
                .iter()
                .all(|line| !line.account.trim().is_empty() && Self::amount_of(line) > Cents::ZERO)
            && self.remaining(total).is_zero()
    }

    /// The entry the split posts: the cash account on one side for the total,
    /// each line on the other.
    pub fn entry(
        &self,
        cash_account: &str,
        date: &str,
        reference: &str,
        payment: bool,
        period: figtree_core::period::Period,
    ) -> Result<JournalEntry, String> {
        let total = self.distributed();
        if total <= Cents::ZERO {
            return Err("The amount must be more than zero.".to_string());
        }
        let parsed = figtree_core::arap::Date::parse(date.trim())
            .map_err(|_| "You must enter a date.".to_string())?;
        let mut rows = Vec::new();
        for line in &self.lines {
            if line.account.trim().is_empty() {
                return Err("You must enter a GL account.".to_string());
            }
            let amount = Self::amount_of(line);
            rows.push(if payment {
                JournalRow::debit(line.account.trim(), &line.description, amount)
            } else {
                JournalRow::credit(line.account.trim(), &line.description, amount)
            });
        }
        rows.push(if payment {
            JournalRow::credit(cash_account, reference, total)
        } else {
            JournalRow::debit(cash_account, reference, total)
        });
        Ok(JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: format!("{:04}-{:02}-{:02}", parsed.year, parsed.month, parsed.day),
            period,
            reference: reference.to_string(),
            description: reference.to_string(),
            reversing: false,
            rows,
            posted: true,
        })
    }

    pub fn draw(&mut self, ui: &mut egui::Ui, total: Cents) {
        egui::Grid::new("split-grid")
            .num_columns(4)
            .striped(true)
            .show(ui, |ui| {
                for heading in ["Account No.", "Description", "Amount", "Job"] {
                    ui.strong(heading);
                }
                ui.end_row();
                for line in &mut self.lines {
                    ui.text_edit_singleline(&mut line.account);
                    ui.text_edit_singleline(&mut line.description);
                    ui.text_edit_singleline(&mut line.amount);
                    ui.text_edit_singleline(&mut line.job);
                    ui.end_row();
                }
            });
        ui.horizontal(|ui| {
            if ui.button("Add").clicked() {
                self.lines.push(SplitLine::default());
            }
            if ui.button("Remove").clicked() && self.lines.len() > 1 {
                self.lines.pop();
            }
        });
        ui.label(format!(
            "Amount Distributed: {}",
            self.distributed().display()
        ));
        ui.label(format!(
            "Amount Remaining: {}",
            self.remaining(total).display()
        ));
        ui.label(format!("Transaction Total: {}", total.display()));
        if let Some(message) = &self.error {
            ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
        }
    }
}

/// One line of the register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterRow {
    pub date: String,
    pub kind: String,
    pub reference: String,
    pub payee: String,
    /// The other account the money went to or came from, as the reference shows.
    pub gl_account: String,
    pub memo: String,
    pub payment: Cents,
    pub receipt: Cents,
    pub balance: Cents,
}

/// Builds the register for one cash account, oldest first, with a running
/// balance and the closing balance the window prints at the foot.
pub fn register_rows(entries: &[JournalEntry], account: &str) -> Vec<RegisterRow> {
    let mut rows: Vec<RegisterRow> = Vec::new();
    let mut balance = Cents::ZERO;
    let mut ordered: Vec<&JournalEntry> = entries.iter().filter(|e| e.posted).collect();
    ordered
        .sort_by(|a, b| (date_key(&a.date), &a.reference).cmp(&(date_key(&b.date), &b.reference)));
    for entry in ordered {
        for row in &entry.rows {
            if row.account != account {
                continue;
            }
            balance += row.debit - row.credit;
            // An entry spread over several accounts shows "Split" here, as the
            // reference's register row does (capture p-545).
            let others: Vec<&str> = entry
                .rows
                .iter()
                .filter(|r| r.account != account)
                .map(|r| r.account.as_str())
                .collect();
            let other = if others.len() > 1 {
                "Split".to_string()
            } else {
                others.first().map(|a| (*a).to_string()).unwrap_or_default()
            };
            rows.push(RegisterRow {
                // The register window prints the long date, as in capture p-206.
                date: figtree_core::arap::Date::parse(&entry.date)
                    .map(|date| date.us_long())
                    .unwrap_or_else(|_| entry.date.clone()),
                kind: journal_kind(&entry.reference),
                reference: entry.reference.clone(),
                payee: String::new(),
                gl_account: other,
                memo: row.description.clone(),
                payment: row.credit,
                receipt: row.debit,
                balance,
            });
        }
    }
    rows
}

/// The reference's short journal names, as they appear in the Type column.
pub fn journal_kind(reference: &str) -> String {
    let upper = reference.trim_start().to_ascii_uppercase();
    if upper.starts_with("GJ") || upper.starts_with("AJ") {
        "Gen. Jml.".to_string()
    } else if upper.starts_with("CHK") || upper.starts_with("PMT") {
        "Payment".to_string()
    } else if upper.starts_with("RCPT") {
        "Receipt".to_string()
    } else if upper.starts_with("INV") {
        "Sales Inv".to_string()
    } else if upper.starts_with('B') && upper.contains('-') {
        "Purch Inv".to_string()
    } else {
        reference.to_string()
    }
}

/// The closing balance the window prints at the foot of the grid.
pub fn closing_balance(rows: &[RegisterRow]) -> Cents {
    rows.last().map(|row| row.balance).unwrap_or(Cents::ZERO)
}

fn date_key(date: &str) -> (i32, u8, u8) {
    match figtree_core::arap::Date::parse(date) {
        Ok(parsed) => (parsed.year, parsed.month, parsed.day),
        Err(_) => (0, 0, 0),
    }
}

/// The window's toolbar, in the reference's order (capture p-206).
pub const TOOLBAR: [&str; 11] = [
    "Close",
    "New",
    "Select",
    "Memorize",
    "Refresh",
    "Print",
    "Delete",
    "Reconcile",
    "Recur",
    "Event",
    "Help",
];

pub fn draw_register(ui: &mut egui::Ui, view: &mut RegisterView) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            if ui.button(caption).clicked() && caption == "New" {
                view.draft = Some(RegisterDraft::default());
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Cash Account:");
        ui.add(egui::TextEdit::singleline(&mut view.account.clone()).desired_width(90.0));
        let _ = ui.small_button("..");
        ui.label(view.description.clone());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label("This Period");
            ui.label("Show transactions for:");
        });
    });
    egui::Grid::new("register-grid")
        .num_columns(11)
        .striped(true)
        .show(ui, |ui| {
            for heading in [
                "Edit",
                "Date",
                "Type",
                "Reference",
                "Payee/Paid By",
                "GL Account",
                "Memo",
                "Payment",
                "Receipt",
                "Sales Tax",
                "Balance",
            ] {
                ui.strong(heading);
            }
            ui.end_row();
            for row in &view.rows {
                ui.label("");
                ui.label(row.date.clone());
                ui.label(row.kind.clone());
                ui.label(row.reference.clone());
                ui.label(row.payee.clone());
                ui.label(row.gl_account.clone());
                ui.label(row.memo.clone());
                ui.label(if row.payment.is_zero() {
                    String::new()
                } else {
                    row.payment.display()
                });
                ui.label(if row.receipt.is_zero() {
                    String::new()
                } else {
                    row.receipt.display()
                });
                // The register does not store a tax figure per line yet.
                ui.label("");
                ui.label(row.balance.display());
                ui.end_row();
            }
        });
    ui.horizontal(|ui| {
        ui.label("Sort By:");
        ui.label("Date");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.monospace(view.closing_balance().display());
            ui.label("Total:");
        });
    });
    let Some(draft) = &mut view.draft else {
        return;
    };
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Date");
        ui.text_edit_singleline(&mut draft.date);
        ui.label("Reference");
        ui.text_edit_singleline(&mut draft.reference);
        ui.label("Account");
        ui.text_edit_singleline(&mut draft.offset_account);
        ui.label("Memo");
        ui.text_edit_singleline(&mut draft.memo);
        ui.label("Amount");
        ui.text_edit_singleline(&mut draft.amount);
        ui.selectable_value(&mut draft.payment, true, "Payment");
        ui.selectable_value(&mut draft.payment, false, "Receipt");
    });
    if let Some(message) = &draft.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    let total = Cents::from_str_amount(draft.amount.trim()).unwrap_or(Cents::ZERO);
    let amount_typed = draft.amount.clone();
    let mut want_save = false;
    let mut want_split = false;
    let mut want_cancel_row = false;
    ui.horizontal(|ui| {
        want_save = ui.button("Save").clicked();
        want_split = ui.button("Split").clicked();
        want_cancel_row = ui.button("Cancel Row").clicked();
    });
    if want_save {
        view.save_requested = true;
    }
    if want_split && view.split.is_none() {
        let mut split = SplitTransaction::new();
        split.lines[0].amount = amount_typed;
        view.split = Some(split);
    }
    if want_cancel_row {
        view.draft = None;
        view.split = None;
    }
    let Some(split) = &mut view.split else {
        return;
    };
    ui.separator();
    split.draw(ui, total);
    ui.horizontal(|ui| {
        if ui.button("OK").clicked() {
            view.split_ok_requested = true;
        }
        if ui.button("Cancel Split").clicked() {
            view.split = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::journal::JournalRow;
    use figtree_core::period::Period;

    fn entry(date: &str, reference: &str, rows: Vec<JournalRow>) -> JournalEntry {
        JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: date.into(),
            period: Period::new(2026, 12),
            reference: reference.into(),
            description: reference.into(),
            reversing: false,
            rows,
            posted: true,
        }
    }

    fn amount(text: &str) -> Cents {
        Cents::from_str_amount(text).expect("amount")
    }

    #[test]
    fn the_register_runs_a_balance_and_names_the_other_account() {
        let entries = vec![
            entry(
                "2026-12-05",
                "GJ1",
                vec![
                    JournalRow::debit("1010", "", amount("5000.00")),
                    JournalRow::credit("3920", "", amount("5000.00")),
                ],
            ),
            entry(
                "2026-12-15",
                "GJ3",
                vec![
                    JournalRow::debit("1500", "", amount("2000.00")),
                    JournalRow::credit("1010", "", amount("2000.00")),
                ],
            ),
        ];
        let rows = register_rows(&entries, "1010");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].kind, "Gen. Jml.");
        assert_eq!(rows[0].gl_account, "3920");
        assert_eq!(rows[0].receipt, amount("5000.00"));
        assert_eq!(rows[1].payment, amount("2000.00"));
        assert_eq!(rows[1].balance, amount("3000.00"));
        assert_eq!(closing_balance(&rows), amount("3000.00"));
    }

    #[test]
    fn an_account_without_movement_is_an_empty_register_not_an_invented_one() {
        let rows = register_rows(&[], "1010");
        assert!(rows.is_empty());
        assert_eq!(closing_balance(&rows), Cents::ZERO);
    }

    #[test]
    fn journal_types_are_named_the_way_the_reference_names_them() {
        assert_eq!(journal_kind("GJ1"), "Gen. Jml.");
        assert_eq!(journal_kind("INV-1"), "Sales Inv");
        assert_eq!(journal_kind("B-1"), "Purch Inv");
        assert_eq!(journal_kind("CHK-1"), "Payment");
    }
}
