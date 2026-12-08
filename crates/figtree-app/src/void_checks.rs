//! Void Existing Checks.
//!
//! Capture p-321: an account, a void date and the checks that came out of that
//! account, with Void greyed until one is picked. Voiding writes a reversing
//! journal, so the original payment stays in the audit trail.

use figtree_core::arap::Date;
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;

pub const TITLE: &str = "Void Existing Checks";
pub const COLUMNS: [&str; 5] = ["Number", "Date", "Source", "Amount", "Payee"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRow {
    pub number: String,
    pub date: String,
    pub source: String,
    pub amount: Cents,
    pub payee: String,
    /// The journal this check came from, so voiding can reverse it.
    pub journal: uuid::Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoidChecksForm {
    pub account_id: String,
    pub void_date: String,
    pub rows: Vec<CheckRow>,
    pub selected: Option<usize>,
    pub void_requested: bool,
    pub message: Option<String>,
}

impl Default for VoidChecksForm {
    fn default() -> Self {
        Self::new()
    }
}

impl VoidChecksForm {
    pub fn new() -> Self {
        Self {
            account_id: String::new(),
            void_date: Date::today().us_long(),
            rows: Vec::new(),
            selected: None,
            void_requested: false,
            message: None,
        }
    }

    /// Void is only live once a check is picked, as the capture shows.
    pub fn can_void(&self) -> bool {
        self.selected.is_some()
    }

    /// The payments that came out of the account: journals that credit it.
    pub fn fill(&mut self, account: &str, entries: &[JournalEntry]) {
        self.account_id = account.to_string();
        self.rows = entries
            .iter()
            .filter(|entry| {
                entry
                    .rows
                    .iter()
                    .any(|row| row.account == account && row.credit > Cents::ZERO)
            })
            .map(|entry| {
                let amount = entry
                    .rows
                    .iter()
                    .filter(|row| row.account == account)
                    .fold(Cents::ZERO, |sum, row| sum + row.credit - row.debit);
                CheckRow {
                    number: entry.reference.clone(),
                    date: entry.date.clone(),
                    source: "Payments".to_string(),
                    amount,
                    payee: entry
                        .rows
                        .first()
                        .map(|row| row.description.clone())
                        .unwrap_or_default(),
                    journal: entry.id,
                }
            })
            .collect();
        self.selected = None;
    }

    /// The reversing entry for the picked check, dated with the void date.
    pub fn reversal(&self, entry: &JournalEntry) -> Option<JournalEntry> {
        let _row = self.rows.get(self.selected?)?;
        let day = Date::parse(&self.void_date).ok()?;
        Some(JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: self.void_date.clone(),
            period: figtree_core::period::Period::new(day.year, day.month),
            reference: format!("VOID-{}", entry.reference),
            description: format!("Voided check {}", entry.reference),
            reversing: true,
            rows: entry
                .rows
                .iter()
                .map(|row| JournalRow {
                    account: row.account.clone(),
                    description: row.description.clone(),
                    debit: row.credit,
                    credit: row.debit,
                    job: row.job.clone(),
                })
                .collect(),
            posted: true,
        })
    }
}

pub fn draw_void_checks(ui: &mut egui::Ui, form: &mut VoidChecksForm) {
    // Account ID on the left, Void Date on the right of the same row (p-321).
    ui.horizontal(|ui| {
        ui.label("Account ID:");
        ui.add(egui::TextEdit::singleline(&mut form.account_id).desired_width(70.0));
        let _ = ui.button("..");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::TextEdit::singleline(&mut form.void_date).desired_width(90.0));
            ui.label("Void Date:");
        });
    });
    // The list is as tall as the capture's white grid, not as tall as whatever
    // the window has left: filling the remainder made the window grow by 34 px.
    let height = 190.0_f32;
    let mut new_selection = None;
    egui::ScrollArea::vertical()
        .id_salt("void-check-list")
        .max_height(height)
        // Without this the area keeps filling the height it is offered, which
        // made the window taller than the capture.
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Grid::new("void-checks")
                .num_columns(COLUMNS.len())
                .striped(true)
                .min_col_width(80.0)
                .show(ui, |ui| {
                    for column in COLUMNS {
                        ui.strong(column);
                    }
                    ui.end_row();
                    for (index, row) in form.rows.iter().enumerate() {
                        let picked = form.selected == Some(index);
                        if ui.selectable_label(picked, row.number.clone()).clicked() {
                            new_selection = Some(index);
                        }
                        ui.label(row.date.clone());
                        ui.label(row.source.clone());
                        ui.label(row.amount.display());
                        ui.label(row.payee.clone());
                        ui.end_row();
                    }
                });
        });
    if new_selection.is_some() {
        form.selected = new_selection;
    }
    if let Some(message) = &form.message {
        ui.label(message.clone());
    }
    // Void, Close and Help sit along the foot, right-aligned.
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let _ = ui.button("Help");
        let _ = ui.button("Close");
        if ui
            .add_enabled(form.can_void(), egui::Button::new("Void"))
            .clicked()
        {
            form.void_requested = true;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payment(reference: &str, cents: i64) -> JournalEntry {
        JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: "12/6/26".to_string(),
            period: figtree_core::period::Period::new(2026, 12),
            reference: reference.to_string(),
            description: "payment".to_string(),
            reversing: false,
            rows: vec![
                JournalRow::debit("2000", "Acme", Cents::from_cents(cents)),
                JournalRow::credit("1020", "check", Cents::from_cents(cents)),
            ],
            posted: true,
        }
    }

    #[test]
    fn the_list_holds_the_payments_out_of_that_account_and_void_waits_for_a_pick() {
        let entries = vec![payment("CHK 1001", 50_000), payment("CHK 1002", 25_000)];
        let mut form = VoidChecksForm::new();
        form.fill("1020", &entries);
        assert_eq!(form.rows.len(), 2);
        assert_eq!(form.rows[0].amount, Cents::from_cents(50_000));
        assert!(!form.can_void());
        form.selected = Some(0);
        assert!(form.can_void());
    }

    #[test]
    fn voiding_reverses_the_payment_and_keeps_the_original() {
        let entries = vec![payment("CHK 1001", 50_000)];
        let mut form = VoidChecksForm::new();
        form.fill("1020", &entries);
        form.selected = Some(0);
        let reversal = form.reversal(&entries[0]).expect("reversal");
        assert_eq!(reversal.reference, "VOID-CHK 1001");
        assert!(reversal.reversing);
        // Cash comes back and the payable goes back on.
        assert_eq!(reversal.rows[0].credit, Cents::from_cents(50_000));
        assert_eq!(reversal.rows[1].debit, Cents::from_cents(50_000));
        let (debit, credit) = reversal.totals();
        assert_eq!(debit, credit);
    }
}
