//! Accounting Behind the Screens, the window a transaction window's Journal
//! button opens (captures p-584 for a check and p-589 for an invoice): the
//! date, the document's number, the journal tabs and the grid with its totals.

pub const TITLE: &str = "Accounting Behind the Screens";
pub const COLUMNS: [&str; 4] = ["Account No.", "Description", "Debit", "Credit"];

/// The tabs a check's journal window carries (capture p-584).
pub const CHECK_TABS: [&str; 1] = ["Cash Disbursements Journal"];
/// The tabs an invoice's journal window carries (capture p-589).
pub const SALES_TABS: [&str; 2] = ["Sales Journal", "Cash Receipts Journal"];
/// The tabs a Payments window's journal carries: one, named for cash going out
/// (capture p-624).
pub const PAYMENT_TABS: [&str; 1] = ["Cash Disbursements Journal"];

/// The tabs a purchase window's journal carries (capture p-592).
pub const PURCHASE_TABS: [&str; 2] = ["Purchases Journal", "Cash Disbursements Journal"];

/// One line of the journal the window shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BehindRow {
    pub account: String,
    pub description: String,
    pub debit: String,
    pub credit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BehindWindow {
    pub date: String,
    /// "Check Number:" or "Invoice #:", as the capture prints it.
    pub number_label: String,
    pub number: String,
    pub tabs: Vec<String>,
    pub active_tab: usize,
    pub rows: Vec<BehindRow>,
    pub close_requested: bool,
}

impl BehindWindow {
    /// The totals line under the grid.
    pub fn totals(&self) -> (String, String) {
        let sum = |pick: fn(&BehindRow) -> &String| {
            let cents: i64 = self
                .rows
                .iter()
                .map(|row| {
                    figtree_core::money::Cents::from_str_amount(pick(row))
                        .unwrap_or(figtree_core::money::Cents::ZERO)
                        .cents()
                })
                .sum();
            figtree_core::money::Cents::from_cents(cents).display()
        };
        (sum(|row| &row.debit), sum(|row| &row.credit))
    }

    /// The posting journal is tab 0; the others stay empty until Figtree stores
    /// the receipts they would show.
    pub fn tab_has_rows(&self, index: usize) -> bool {
        index == 0 && !self.rows.is_empty()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                self.close_requested = true;
            }
            let _ = ui.button("OK");
            let _ = ui.button("Help");
        });
        ui.horizontal(|ui| {
            ui.label("Date:");
            ui.label(self.date.clone());
        });
        ui.horizontal(|ui| {
            ui.label(self.number_label.clone());
            ui.label(self.number.clone());
        });
        ui.separator();
        ui.horizontal(|ui| {
            for (index, tab) in self.tabs.iter().enumerate() {
                if ui
                    .selectable_label(self.active_tab == index, tab.clone())
                    .clicked()
                {
                    self.active_tab = index;
                }
            }
        });
        // Only the posting journal was read off the reference; the second tab
        // is a declared gap and shows an empty grid.
        if self.active_tab == 0 {
            egui::Grid::new("behind-the-screens")
                .num_columns(4)
                .striped(true)
                .show(ui, |ui| {
                    for column in COLUMNS {
                        ui.strong(column);
                    }
                    ui.end_row();
                    for row in &self.rows {
                        ui.label(&row.account);
                        ui.label(&row.description);
                        ui.label(&row.debit);
                        ui.label(&row.credit);
                        ui.end_row();
                    }
                    let (debit, credit) = self.totals();
                    ui.strong("Totals:");
                    ui.label("");
                    ui.label(debit);
                    ui.label(credit);
                    ui.end_row();
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_posting_tab_can_be_opened() {
        let window = BehindWindow {
            tabs: SALES_TABS.iter().map(|t| (*t).to_string()).collect(),
            rows: vec![BehindRow::default()],
            ..BehindWindow::default()
        };
        assert!(window.tab_has_rows(0));
        assert!(!window.tab_has_rows(1));
        let empty = BehindWindow {
            tabs: SALES_TABS.iter().map(|t| (*t).to_string()).collect(),
            ..BehindWindow::default()
        };
        assert!(!empty.tab_has_rows(0));
    }

    #[test]
    fn the_purchase_window_names_its_own_tabs() {
        assert_eq!(PURCHASE_TABS[0], "Purchases Journal");
        assert_eq!(PURCHASE_TABS[1], "Cash Disbursements Journal");
        assert_eq!(SALES_TABS[0], "Sales Journal");
    }

    #[test]
    fn the_totals_add_both_columns() {
        let window = BehindWindow {
            rows: vec![
                BehindRow {
                    account: "5000".into(),
                    description: "Cost of Sales".into(),
                    debit: "500.00".into(),
                    credit: String::new(),
                },
                BehindRow {
                    account: "1020".into(),
                    description: "Checking Account".into(),
                    debit: String::new(),
                    credit: "500.00".into(),
                },
            ],
            ..BehindWindow::default()
        };
        assert_eq!(
            window.totals(),
            ("500.00".to_string(), "500.00".to_string())
        );
    }
}
