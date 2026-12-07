//! Lists > General Journal Entries.
//!
//! The list of every journal saved in the company, newest first, with the total
//! of each entry. The reference's own columns are used where they are known;
//! the window is not captured yet, so its layout is marked help-derived in the
//! golden.

use figtree_core::money::Cents;

pub const TITLE: &str = "General Journal Entries";
pub const COLUMNS: [&str; 5] = ["Date", "Reference", "Description", "Amount", "Source"];
pub const EMPTY: &str = "There are no general journal entries for this company.";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JournalList {
    pub rows: Vec<Row>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub date: String,
    pub reference: String,
    pub description: String,
    pub amount: Cents,
    pub source: String,
}

impl JournalList {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut rows: Vec<Row> = db
            .journals()
            .unwrap_or_default()
            .into_iter()
            .map(|entry| Row {
                date: entry.date.clone(),
                reference: entry.reference.clone(),
                description: entry.description.clone(),
                amount: entry
                    .rows
                    .iter()
                    .fold(Cents::ZERO, |sum, row| sum + row.debit),
                source: if entry.reversing {
                    "Reversal".to_string()
                } else {
                    "General Journal".to_string()
                },
            })
            .collect();
        rows.sort_by(|a, b| b.date.cmp(&a.date).then(b.reference.cmp(&a.reference)));
        let message = rows.is_empty().then(|| EMPTY.to_string());
        Self { rows, message }
    }

    pub fn total(&self) -> Cents {
        self.rows
            .iter()
            .fold(Cents::ZERO, |sum, row| sum + row.amount)
    }
}

pub fn draw_journal_list(ui: &mut egui::Ui, list: &mut JournalList) {
    ui.heading(TITLE);
    if let Some(message) = &list.message {
        ui.label(message.clone());
        return;
    }
    egui::Grid::new("journal-list")
        .striped(true)
        .show(ui, |ui| {
            for heading in COLUMNS {
                ui.strong(heading);
            }
            ui.end_row();
            for row in &list.rows {
                ui.label(row.date.clone());
                ui.label(row.reference.clone());
                ui.label(row.description.clone());
                ui.label(row.amount.to_string());
                ui.label(row.source.clone());
                ui.end_row();
            }
        });
    ui.separator();
    ui.label(format!("Total: {}", list.total()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> figtree_store::CompanyDb {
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
        db
    }

    fn journal(date: &str, reference: &str, cents: i64) -> figtree_core::journal::JournalEntry {
        figtree_core::journal::JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: date.to_string(),
            period: figtree_core::period::Period::new(2026, 12),
            posted: true,
            reference: reference.into(),
            description: "Entry".into(),
            rows: vec![
                figtree_core::journal::JournalRow::debit("1100", "Cash", Cents::from_cents(cents)),
                figtree_core::journal::JournalRow::credit(
                    "4000",
                    "Sales",
                    Cents::from_cents(cents),
                ),
            ],
            reversing: false,
        }
    }

    #[test]
    fn an_empty_company_says_so() {
        let db = company();
        let list = JournalList::load(&db);
        assert_eq!(list.message.as_deref(), Some(EMPTY));
        assert_eq!(list.total(), Cents::ZERO);
    }

    #[test]
    fn entries_are_listed_newest_first_with_a_total() {
        let mut db = company();
        db.save_journal(&journal("12/01/26", "A", 100))
            .expect("save");
        db.save_journal(&journal("12/06/26", "B", 250))
            .expect("save");
        let list = JournalList::load(&db);
        assert_eq!(list.rows.len(), 2);
        assert_eq!(list.rows[0].reference, "B");
        assert_eq!(list.total(), Cents::from_cents(350));
    }
}
