//! Void Existing Invoice (dialog template `pawlegacy.dll:821`, 310 x 56).
//!
//! The window is the template's: one sentence with the voiding date, the five
//! column headings across one row, and OK/Cancel. The reversal is the obvious
//! one — every debit becomes a credit and vice versa, dated the day the dialog
//! names — and it is marked as a reversal so the register can say so.

use figtree_core::arap::Date;
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;

pub const TITLE: &str = "Void Existing Invoice";
pub const SENTENCE: &str = "The following invoice will be &voided as of:";
pub const HEADINGS: [&str; 5] = ["Number", "Date", "Source", "Amt", "Customer Name"];
pub const BUTTONS: [&str; 2] = ["&OK", "&Cancel"];

/// The invoice the dialog is about, as the one row under the headings shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoidTarget {
    pub number: String,
    pub date: String,
    pub source: String,
    pub amount: Cents,
    pub customer: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoidInvoice {
    /// The date typed into the box; the reversal carries it.
    pub as_of: String,
    pub target: Option<VoidTarget>,
    pub ok_requested: bool,
    /// Set when the date cannot be read, as a code rather than a sentence.
    pub problem: Option<Problem>,
}

/// Why the void could not go ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    NoInvoice,
    BadDate,
}

impl Default for VoidInvoice {
    fn default() -> Self {
        Self::new()
    }
}

impl VoidInvoice {
    pub fn new() -> Self {
        Self {
            as_of: Date::today().us_long(),
            target: None,
            ok_requested: false,
            problem: None,
        }
    }

    /// Checks the dialog's own state: nothing to void, or a date that will not
    /// parse, is refused as a code and nothing is posted.
    pub fn validate(&mut self) -> bool {
        self.problem = if self.target.is_none() {
            Some(Problem::NoInvoice)
        } else if Date::parse(self.as_of.trim()).is_err() {
            Some(Problem::BadDate)
        } else {
            None
        };
        self.problem.is_none()
    }

    /// Draws the dialog as the template lays it out (pawlegacy.dll:821, capture
    /// p-321 shows the same shape for cheques).
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                for (caption, cancel) in [("OK", false), ("Cancel", true)] {
                    let button = egui::Button::new(caption).min_size(egui::vec2(66.0, 20.0));
                    if ui.add(button).clicked() {
                        if cancel {
                            self.target = None;
                        } else {
                            self.ok_requested = true;
                        }
                    }
                }
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_min_width(430.0);
                ui.horizontal(|ui| {
                    ui.label(SENTENCE);
                    ui.add(egui::TextEdit::singleline(&mut self.as_of).desired_width(80.0));
                });
                ui.separator();
                egui::Grid::new("void-invoice-row")
                    .num_columns(HEADINGS.len())
                    .min_col_width(52.0)
                    .show(ui, |ui| {
                        for heading in HEADINGS {
                            ui.strong(heading);
                        }
                        ui.end_row();
                        match &self.target {
                            Some(row) => {
                                ui.label(row.number.clone());
                                ui.label(row.date.clone());
                                ui.label(row.source.clone());
                                ui.monospace(row.amount.display());
                                ui.label(row.customer.clone());
                            }
                            None => {
                                for _ in HEADINGS {
                                    ui.label("");
                                }
                            }
                        }
                        ui.end_row();
                    });
            });
        });
        if let Some(problem) = self.problem {
            let text = match problem {
                Problem::NoInvoice => "No invoice is open.",
                Problem::BadDate => "The date cannot be read.",
            };
            ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), text);
        }
    }

    /// The reversal of `entry` dated as the dialog says. Returns `None` and sets
    /// the problem when there is no invoice or the date will not parse.
    pub fn reversal(&mut self, entry: &JournalEntry) -> Option<JournalEntry> {
        if self.target.is_none() {
            self.problem = Some(Problem::NoInvoice);
            return None;
        }
        let date = match Date::parse(&self.as_of) {
            Ok(date) => date,
            Err(_) => {
                self.problem = Some(Problem::BadDate);
                return None;
            }
        };
        self.problem = None;
        let rows: Vec<JournalRow> = entry
            .rows
            .iter()
            .map(|row| JournalRow {
                account: row.account.clone(),
                description: format!("void {}", row.description),
                debit: row.credit,
                credit: row.debit,
                job: row.job.clone(),
            })
            .collect();
        Some(JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: date.us_long(),
            period: Period::new(date.year, date.month),
            reference: format!("VOID {}", entry.reference),
            description: format!("Void {}", entry.description),
            reversing: true,
            rows,
            posted: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invoice() -> JournalEntry {
        JournalEntry {
            id: uuid::Uuid::nil(),
            date: "1/5/26".into(),
            period: Period::new(2026, 1),
            reference: "101".into(),
            description: "Invoice 101".into(),
            reversing: false,
            rows: vec![
                JournalRow::debit("1100", "invoice", Cents::from_cents(50_000)),
                JournalRow::credit("4000", "invoice", Cents::from_cents(50_000)),
            ],
            posted: true,
        }
    }

    #[test]
    fn the_reversal_swaps_every_side_and_takes_the_typed_date() {
        let mut dialog = VoidInvoice::new();
        dialog.as_of = "2/1/26".into();
        dialog.target = Some(VoidTarget {
            number: "101".into(),
            date: "1/5/26".into(),
            source: "Sales".into(),
            amount: Cents::from_cents(50_000),
            customer: "C1".into(),
        });
        let reversal = dialog.reversal(&invoice()).expect("reversal");
        assert!(reversal.reversing);
        assert_eq!(
            reversal.date, "2/1/2026",
            "the reversal prints the long date"
        );
        assert_eq!(reversal.period, Period::new(2026, 2));
        assert_eq!(reversal.rows[0].credit, Cents::from_cents(50_000));
        assert_eq!(reversal.rows[0].debit, Cents::ZERO);
        assert_eq!(reversal.rows[1].debit, Cents::from_cents(50_000));
        assert_eq!(reversal.reference, "VOID 101");
        let (dr, cr) = reversal.totals();
        assert_eq!(dr, cr, "a reversal still balances");
    }

    #[test]
    fn no_invoice_or_a_bad_date_stops_the_void() {
        let mut dialog = VoidInvoice::new();
        assert!(dialog.reversal(&invoice()).is_none());
        assert_eq!(dialog.problem, Some(Problem::NoInvoice));

        dialog.target = Some(VoidTarget {
            number: "101".into(),
            date: "1/5/26".into(),
            source: "Sales".into(),
            amount: Cents::from_cents(50_000),
            customer: "C1".into(),
        });
        dialog.as_of = "not a date".into();
        assert!(dialog.reversal(&invoice()).is_none());
        assert_eq!(dialog.problem, Some(Problem::BadDate));

        dialog.as_of = "2/1/26".into();
        assert!(dialog.reversal(&invoice()).is_some());
        assert_eq!(dialog.problem, None);
    }

    #[test]
    fn an_empty_or_unreadable_dialog_is_refused() {
        let mut form = VoidInvoice::new();
        assert!(!form.validate());
        assert_eq!(form.problem, Some(Problem::NoInvoice));
        form.target = Some(VoidTarget {
            number: "INV-1".into(),
            date: "12/1/2026".into(),
            source: "Invoice".into(),
            amount: Cents::ZERO,
            customer: "SYN-C1".into(),
        });
        form.as_of = "not a date".into();
        assert!(!form.validate());
        assert_eq!(form.problem, Some(Problem::BadDate));
    }
}
