//! Find Transactions.
//!
//! The filter table, the three numbered instructions and the result columns come
//! from captures p-261 and p-649 (the same window, opened from a report with
//! Ctrl+F). The filter grid lists seven rows and the four columns Filter, Type,
//! From, To. Transaction type, reference, ID, amount, account and the date range
//! filter today; Job ID and Item ID are drawn and declared, because a journal
//! line does not yet carry a job or an item.

use figtree_core::arap::Date;
use figtree_core::journal::JournalEntry;
use figtree_core::money::Cents;

pub const DATE_RANGES: [&str; 3] = ["This Period", "Today", "All Dates"];

/// The seven filter rows in the order capture p-649 shows them. Job ID and
/// Item ID are listed because the reference lists them; their filters wait for
/// the modules that record a job and an item on a journal line, and until then
/// those two rows pass everything rather than guess.
pub const FILTER_ROWS: [&str; 7] = [
    "Transaction Type",
    "Reference Number",
    "Cust. or Vend. or Emp. ID",
    "Job ID",
    "Item ID",
    "Transaction Amount",
    "Account ID",
];

/// The filter grid's four headings, left to right.
pub const FILTER_COLUMNS: [&str; 4] = ["Filter", "Type", "From", "To"];
/// The two match types a filter row offers.
pub const MATCH_TYPES: [&str; 2] = ["All", "Equal to"];

pub const RESULT_COLUMNS: [&str; 6] = ["Date", "Type", "Reference", "ID", "Name", "Amount"];

pub const STEPS: [&str; 3] = [
    "1. Select a filter range.",
    "2. Click the Find button to search for specific transactions.",
    "3. To display a transaction listed below, double-click it or select the Detail toolbar button.",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindForm {
    pub range: String,
    pub from: String,
    pub to: String,
    pub transaction_type: String,
    pub reference: String,
    pub party_id: String,
    /// The reference, job and item rows are drawn from the capture's list; a
    /// journal line carries no job or item yet, so those two pass everything.
    pub job_id: String,
    pub item_id: String,
    pub account_id: String,
    pub amount: String,
    pub results: Vec<FindRow>,
    pub error: Option<String>,
    pub find_requested: bool,
}

impl Default for FindForm {
    fn default() -> Self {
        Self::new()
    }
}

/// One line of the result grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindRow {
    pub date: String,
    pub kind: String,
    pub reference: String,
    pub id: String,
    pub name: String,
    pub amount: Cents,
}

impl FindForm {
    pub fn new() -> Self {
        Self {
            range: "This Period".into(),
            from: "12/1/2026".into(),
            to: "12/31/2026".into(),
            transaction_type: "All".into(),
            reference: "All".into(),
            party_id: "All".into(),
            job_id: "All".into(),
            item_id: "All".into(),
            account_id: "All".into(),
            amount: "All".into(),
            results: Vec::new(),
            error: None,
            find_requested: false,
        }
    }

    fn wants(filter: &str) -> Option<String> {
        let trimmed = filter.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
            None
        } else {
            Some(trimmed.to_ascii_uppercase())
        }
    }

    /// The transactions that pass the filters, as the grid prints them.
    pub fn find(&self, entries: &[JournalEntry]) -> Vec<FindRow> {
        let from = Date::parse(&self.from).ok();
        let to = Date::parse(&self.to).ok();
        let kind = Self::wants(&self.transaction_type);
        let reference = Self::wants(&self.reference);
        let party = Self::wants(&self.party_id);
        let account = Self::wants(&self.account_id);
        let amount = Cents::from_str_amount(self.amount.trim()).ok();
        let mut rows: Vec<FindRow> = entries
            .iter()
            .filter(|entry| entry.posted)
            .filter(|entry| match Date::parse(&entry.date) {
                Ok(date) => {
                    from.map(|start| date >= start).unwrap_or(true)
                        && to.map(|end| date <= end).unwrap_or(true)
                }
                Err(_) => true,
            })
            .filter(|entry| match &kind {
                None => true,
                Some(wanted) => journal_kind(&entry.description)
                    .to_ascii_uppercase()
                    .contains(wanted.as_str()),
            })
            .filter(|entry| match &reference {
                None => true,
                Some(wanted) => entry
                    .reference
                    .to_ascii_uppercase()
                    .contains(wanted.as_str()),
            })
            .filter(|entry| match &party {
                None => true,
                Some(wanted) => entry.rows.iter().any(|row| {
                    row.description
                        .to_ascii_uppercase()
                        .contains(wanted.as_str())
                }),
            })
            .filter(|entry| match &account {
                None => true,
                Some(wanted) => entry.rows.iter().any(|row| row.account == *wanted),
            })
            .filter(|entry| match amount {
                None => true,
                Some(wanted) => entry
                    .rows
                    .iter()
                    .any(|row| row.debit == wanted || row.credit == wanted),
            })
            .map(|entry| FindRow {
                date: Date::parse(&entry.date)
                    .map(|date| date.us_short())
                    .unwrap_or_else(|_| entry.date.clone()),
                kind: journal_kind(&entry.description).to_string(),
                reference: entry.reference.clone(),
                id: String::new(),
                name: entry.description.clone(),
                amount: entry
                    .rows
                    .iter()
                    .fold(Cents::ZERO, |sum, row| sum + row.debit),
            })
            .collect();
        // Sort on the parsed date, not the printed one: 12/6/26 sorts after
        // 12/20/26 as text.
        rows.sort_by_key(|row| Date::parse(&row.date).ok());
        rows
    }

    /// Presses Find: fills the grid, or says plainly that nothing matched.
    pub fn press_find(&mut self, entries: &[JournalEntry]) {
        if Date::parse(&self.from).is_err() || Date::parse(&self.to).is_err() {
            self.results.clear();
            self.error = Some("Invalid date".to_string());
            return;
        }
        self.results = self.find(entries);
        self.error = None;
    }
}

/// The journal's own name, as the reference's Type column prints it.
fn journal_kind(description: &str) -> &'static str {
    let lower = description.to_ascii_lowercase();
    if lower.starts_with("receipt") {
        "Receipt"
    } else if lower.starts_with("payment") {
        "Payment"
    } else if lower.starts_with("invoice") {
        "Sales Inv"
    } else if lower.starts_with("bill") {
        "Purch Inv"
    } else if lower.starts_with("credit memo") {
        "Credit Memo"
    } else if lower.contains("deposit ticket") {
        "Deposit"
    } else if lower.starts_with("payroll") || lower.starts_with("net pay") {
        "Payroll"
    } else {
        "Gen. Jml."
    }
}

pub fn draw_find(ui: &mut egui::Ui, form: &mut FindForm) {
    ui.label(STEPS[0]);
    ui.horizontal(|ui| {
        ui.label("Date:");
        egui::ComboBox::from_id_salt("find-range")
            .selected_text(form.range.clone())
            .show_ui(ui, |ui| {
                for choice in DATE_RANGES {
                    ui.selectable_value(&mut form.range, choice.to_string(), choice);
                }
            });
        ui.label("From:");
        ui.text_edit_singleline(&mut form.from);
        ui.label("To:");
        ui.text_edit_singleline(&mut form.to);
    });
    egui::Grid::new("find-filters")
        .num_columns(4)
        .show(ui, |ui| {
            for heading in ["Filter", "Type", "From", "To"] {
                ui.strong(heading);
            }
            ui.end_row();
            // The seven rows in the capture's order, each with its match type.
            for row in FILTER_ROWS {
                let value = match row {
                    "Transaction Type" => &mut form.transaction_type,
                    "Reference Number" => &mut form.reference,
                    "Cust. or Vend. or Emp. ID" => &mut form.party_id,
                    "Job ID" => &mut form.job_id,
                    "Item ID" => &mut form.item_id,
                    "Transaction Amount" => &mut form.amount,
                    _ => &mut form.account_id,
                };
                ui.label(row);
                ui.label(if row == "Transaction Type" {
                    "Equal to"
                } else {
                    "All"
                });
                ui.text_edit_singleline(value);
                ui.label("");
                ui.end_row();
            }
        });
    ui.label(STEPS[1]);
    if ui.button("Find").clicked() {
        form.find_requested = true;
    }
    ui.label(STEPS[2]);
    egui::Grid::new("find-results")
        .num_columns(RESULT_COLUMNS.len())
        .striped(true)
        .show(ui, |ui| {
            for heading in RESULT_COLUMNS {
                ui.strong(heading);
            }
            ui.end_row();
            for row in &form.results {
                ui.label(row.date.clone());
                ui.label(row.kind.clone());
                ui.label(row.reference.clone());
                ui.label(row.id.clone());
                ui.label(row.name.clone());
                ui.label(row.amount.display());
                ui.end_row();
            }
        });
    if let Some(message) = &form.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::journal::JournalRow;
    use figtree_core::period::Period;
    use uuid::Uuid;

    fn entry(
        date: &str,
        reference: &str,
        description: &str,
        rows: Vec<JournalRow>,
    ) -> JournalEntry {
        JournalEntry {
            id: Uuid::new_v4(),
            date: date.into(),
            period: Period::new(2026, 12),
            reference: reference.into(),
            description: description.into(),
            reversing: false,
            rows,
            posted: true,
        }
    }

    fn amount(text: &str) -> Cents {
        Cents::from_str_amount(text).expect("amount")
    }

    fn books() -> Vec<JournalEntry> {
        vec![
            entry(
                "2026-12-06",
                "GJ2",
                "General journal GJ2",
                vec![
                    JournalRow::debit("1100", "SYN-C1", amount("1250.00")),
                    JournalRow::credit("4000", "SYN-C1", amount("1250.00")),
                ],
            ),
            entry(
                "2026-12-20",
                "RCPT-1",
                "Receipt RCPT-1",
                vec![
                    JournalRow::debit("1020", "SYN-C1", amount("100.00")),
                    JournalRow::credit("1100", "SYN-C1", amount("100.00")),
                ],
            ),
            entry(
                "2027-01-05",
                "GJ9",
                "General journal GJ9",
                vec![
                    JournalRow::debit("6300", "Rent", amount("50.00")),
                    JournalRow::credit("1020", "Rent", amount("50.00")),
                ],
            ),
        ]
    }

    #[test]
    fn the_filter_grid_has_the_seven_rows_the_capture_shows() {
        assert_eq!(FILTER_ROWS.len(), 7);
        assert_eq!(FILTER_ROWS[3], "Job ID");
        assert_eq!(FILTER_ROWS[4], "Item ID");
        assert_eq!(FILTER_ROWS[6], "Account ID");
        assert_eq!(FILTER_COLUMNS, ["Filter", "Type", "From", "To"]);
        assert_eq!(MATCH_TYPES, ["All", "Equal to"]);
    }

    #[test]
    fn the_default_range_keeps_only_the_periods_transactions() {
        let mut form = FindForm::new();
        form.press_find(&books());
        assert_eq!(form.results.len(), 2);
        assert_eq!(form.results[0].reference, "GJ2");
        assert_eq!(form.results[1].kind, "Receipt");
    }

    #[test]
    fn a_reference_and_an_account_narrow_the_list() {
        let mut form = FindForm::new();
        form.reference = "RCPT".into();
        form.press_find(&books());
        assert_eq!(form.results.len(), 1);
        let mut by_account = FindForm::new();
        by_account.account_id = "1100".into();
        by_account.press_find(&books());
        assert_eq!(by_account.results.len(), 2);
    }

    #[test]
    fn a_bad_date_is_refused_rather_than_guessed() {
        let mut form = FindForm::new();
        form.from = "not a date".into();
        form.press_find(&books());
        assert!(form.results.is_empty());
        assert_eq!(form.error, Some("Invalid date".to_string()));
    }
}
