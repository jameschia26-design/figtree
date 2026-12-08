//! Select for Deposit.
//!
//! The window lists the receipts that have not been taken to the bank yet and
//! adds up a deposit ticket. Field order and totals come from capture p-208.
//!
//! The reference records receipts against Undeposited Funds and the ticket then
//! moves them into the bank. Figtree's Receipts window already puts the money in
//! the cash account the operator chose, so the ticket only posts a journal when
//! it moves receipts between two different cash accounts; when the money is
//! already in the named account the ticket is recorded and nothing moves.

use figtree_core::arap::Date;
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const COLUMNS: [&str; 6] = [
    "Date",
    "Received From",
    "Payment Method",
    "Check/Ref No.",
    "Amount",
    "Deposit",
];

/// One receipt waiting for the bank.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositRow {
    pub journal: String,
    pub date: String,
    pub received_from: String,
    /// Our Receipts window takes the reference's default method, so every
    /// receipt it records is a cheque.
    pub method: String,
    pub reference: String,
    pub amount: Cents,
    /// The cash account the money is sitting in.
    pub source_account: String,
    pub ticked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositTicket {
    pub ticket: String,
    pub date: String,
    pub account: String,
    pub total: Cents,
    pub journals: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositWindow {
    pub account: String,
    /// The account's description, printed beside Account ID (capture p-208).
    #[serde(default)]
    pub account_name: String,
    pub date: String,
    pub ticket_id: String,
    pub rows: Vec<DepositRow>,
    pub tickets: Vec<DepositTicket>,
    pub message: Option<String>,
    #[serde(skip)]
    pub save_requested: bool,
}

impl DepositWindow {
    /// Opens the window with every receipt that is not on a ticket yet.
    pub fn load(db: &figtree_store::CompanyDb, account: &str) -> Self {
        let mut window: Self = db
            .setting("deposits")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        window.save_requested = false;
        window.message = None;
        window.account = account.to_string();
        window.account_name = db
            .chart()
            .ok()
            .and_then(|chart| {
                chart
                    .accounts()
                    .iter()
                    .find(|a| a.number == account)
                    .map(|a| a.description.clone())
            })
            .unwrap_or_default();
        window.date = Date::today().us_long();
        window.ticket_id = (window.tickets.len() + 1).to_string();
        window.rows = undeposited(db, &window.tickets);
        window
    }

    pub fn select_all(&mut self, ticked: bool) {
        for row in &mut self.rows {
            row.ticked = ticked;
        }
    }

    /// The four figures under the grid: cash, cheques, other, total.
    pub fn totals(&self) -> (Cents, Cents, Cents, Cents) {
        let mut cash = Cents::ZERO;
        let mut checks = Cents::ZERO;
        let mut other = Cents::ZERO;
        for row in self.rows.iter().filter(|row| row.ticked) {
            match row.method.as_str() {
                "Cash" => cash += row.amount,
                "Check" => checks += row.amount,
                _ => other += row.amount,
            }
        }
        (cash, checks, other, cash + checks + other)
    }

    /// The journal that puts the ticked receipts into the account named on the
    /// ticket, or `None` when they are already there.
    pub fn transfer(&self, period: figtree_core::period::Period) -> Option<JournalEntry> {
        let ticked: Vec<&DepositRow> = self.rows.iter().filter(|row| row.ticked).collect();
        let total = ticked.iter().fold(Cents::ZERO, |sum, row| sum + row.amount);
        let moving: Vec<&&DepositRow> = ticked
            .iter()
            .filter(|row| row.source_account != self.account)
            .collect();
        if total.is_zero() || moving.is_empty() {
            return None;
        }
        let mut rows = vec![JournalRow::debit(
            &self.account,
            &format!("Deposit ticket {}", self.ticket_id),
            total,
        )];
        for row in ticked {
            rows.push(JournalRow::credit(
                &row.source_account,
                &row.received_from,
                row.amount,
            ));
        }
        Some(JournalEntry {
            id: Uuid::new_v4(),
            date: self.date.clone(),
            period,
            reference: self.ticket_id.clone(),
            description: format!("Deposit ticket {}", self.ticket_id),
            reversing: false,
            rows,
            posted: true,
        })
    }

    /// Saves the ticket: the journal when one is needed, then the ticket itself.
    pub fn save(&mut self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        if self.account.trim().is_empty() {
            return Err(
                "You must enter a value in the Account ID field before continuing.".to_string(),
            );
        }
        let (_, _, _, total) = self.totals();
        if total.is_zero() {
            return Err("You must select at least one receipt to deposit.".to_string());
        }
        let date = figtree_app_date(&self.date)
            .ok_or_else(|| format!("{:?} is not a valid date", self.date.trim()))?;
        let period = db.period_for(date).map_err(|error| error.to_string())?;
        if let Some(entry) = self.transfer(period) {
            db.save_journal(&entry).map_err(|error| error.to_string())?;
        }
        self.tickets.push(DepositTicket {
            ticket: self.ticket_id.clone(),
            date: self.date.clone(),
            account: self.account.clone(),
            total,
            journals: self
                .rows
                .iter()
                .filter(|row| row.ticked)
                .map(|row| row.journal.clone())
                .collect(),
        });
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("deposits", &text)
            .map_err(|error| error.to_string())?;
        self.rows.retain(|row| !row.ticked);
        self.ticket_id = (self.tickets.len() + 1).to_string();
        self.message = None;
        Ok(())
    }
}

fn figtree_app_date(text: &str) -> Option<Date> {
    Date::parse(text).ok()
}

/// Receipts that no ticket holds yet, oldest first.
fn undeposited(db: &figtree_store::CompanyDb, tickets: &[DepositTicket]) -> Vec<DepositRow> {
    let taken: Vec<String> = tickets
        .iter()
        .flat_map(|ticket| ticket.journals.clone())
        .collect();
    let mut rows: Vec<DepositRow> = db
        .journals()
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| entry.description.starts_with("Receipt "))
        .filter(|entry| !taken.contains(&entry.id.to_string()))
        .filter_map(|entry| {
            let money = entry.rows.iter().find(|row| row.debit > Cents::ZERO)?;
            Some(DepositRow {
                journal: entry.id.to_string(),
                date: entry.date.clone(),
                received_from: money.description.clone(),
                method: "Check".to_string(),
                reference: entry.reference.clone(),
                amount: money.debit,
                source_account: money.account.clone(),
                ticked: false,
            })
        })
        .collect();
    rows.sort_by(|a, b| a.date.cmp(&b.date));
    rows
}

/// The window's toolbar, in the reference's order (capture p-208).
pub const TOOLBAR: [&str; 9] = [
    "Close",
    "New",
    "Open",
    "Save",
    "Print",
    "Delete",
    "Select All",
    "Unselect All",
    "Help",
];

pub fn draw_deposit(ui: &mut egui::Ui, window: &mut DepositWindow) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            let pressed = ui.button(caption).clicked();
            if !pressed {
                continue;
            }
            match caption {
                "Save" => window.save_requested = true,
                "Select All" => window.select_all(true),
                "Unselect All" => window.select_all(false),
                _ => {}
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Account ID:");
        ui.add(egui::TextEdit::singleline(&mut window.account).desired_width(140.0));
        let _ = ui.small_button("..");
        ui.label(window.account_name.clone());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new("Deposit").size(15.0));
        });
    });
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::TextEdit::singleline(&mut window.ticket_id).desired_width(90.0));
            ui.label("Deposit Ticket ID:");
            ui.add_space(20.0);
            ui.add(egui::TextEdit::singleline(&mut window.date).desired_width(100.0));
            ui.label("Deposit Ticket Date:");
        });
    });
    egui::Grid::new("deposit-rows")
        .num_columns(COLUMNS.len())
        .striped(true)
        .show(ui, |ui| {
            for heading in COLUMNS {
                ui.strong(heading);
            }
            ui.end_row();
            for row in &mut window.rows {
                ui.label(row.date.clone());
                ui.label(row.received_from.clone());
                ui.label(row.method.clone());
                ui.label(row.reference.clone());
                ui.label(row.amount.display());
                ui.checkbox(&mut row.ticked, "");
                ui.end_row();
            }
        });
    // The reference draws the four totals as labels over values joined by
    // plus signs and an equals sign (capture p-208).
    let (cash, checks, other, total) = window.totals();
    ui.horizontal(|ui| {
        for caption in ["Total Cash", "Total Checks", "Total Other", "Total Deposit"] {
            ui.add_sized(egui::vec2(96.0, 16.0), egui::Label::new(caption));
        }
    });
    ui.horizontal(|ui| {
        for (value, joiner) in [(cash, "+"), (checks, "+"), (other, "="), (total, "")] {
            ui.add_sized(egui::vec2(76.0, 16.0), egui::Label::new(value.display()));
            if !joiner.is_empty() {
                ui.label(joiner);
            }
        }
    });
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_totals_add_up_the_ticked_rows_only() {
        let window = DepositWindow {
            rows: vec![
                DepositRow {
                    journal: "a".into(),
                    date: "2026-12-06".into(),
                    received_from: "Synthetic".into(),
                    method: "Check".into(),
                    reference: "1".into(),
                    amount: Cents::from_str_amount("100.00").unwrap(),
                    source_account: "1020".into(),
                    ticked: true,
                },
                DepositRow {
                    journal: "b".into(),
                    date: "2026-12-06".into(),
                    received_from: "Synthetic".into(),
                    method: "Cash".into(),
                    reference: "2".into(),
                    amount: Cents::from_str_amount("25.00").unwrap(),
                    source_account: "1010".into(),
                    ticked: false,
                },
            ],
            ..DepositWindow::default()
        };
        let (cash, checks, other, total) = window.totals();
        assert_eq!(cash, Cents::ZERO);
        assert_eq!(checks, Cents::from_str_amount("100.00").unwrap());
        assert_eq!(other, Cents::ZERO);
        assert_eq!(total, Cents::from_str_amount("100.00").unwrap());
    }

    #[test]
    fn a_ticket_that_moves_nothing_posts_no_journal() {
        let window = DepositWindow {
            account: "1020".into(),
            rows: vec![DepositRow {
                journal: "a".into(),
                date: "2026-12-06".into(),
                received_from: "Synthetic".into(),
                method: "Check".into(),
                reference: "1".into(),
                amount: Cents::from_str_amount("100.00").unwrap(),
                source_account: "1020".into(),
                ticked: true,
            }],
            ..DepositWindow::default()
        };
        let period = figtree_core::period::Period::new(2026, 12);
        assert!(window.transfer(period).is_none());
    }

    #[test]
    fn a_ticket_moving_receipts_posts_into_the_named_account() {
        let window = DepositWindow {
            account: "1020".into(),
            rows: vec![DepositRow {
                journal: "a".into(),
                date: "2026-12-06".into(),
                received_from: "Synthetic".into(),
                method: "Check".into(),
                reference: "1".into(),
                amount: Cents::from_str_amount("100.00").unwrap(),
                source_account: "1010".into(),
                ticked: true,
            }],
            ..DepositWindow::default()
        };
        let entry = window
            .transfer(figtree_core::period::Period::new(2026, 12))
            .expect("journal");
        assert_eq!(entry.rows[0].account, "1020");
        assert_eq!(
            entry.rows[0].debit,
            Cents::from_str_amount("100.00").unwrap()
        );
        assert_eq!(entry.out_of_balance(), Cents::ZERO);
    }
}
