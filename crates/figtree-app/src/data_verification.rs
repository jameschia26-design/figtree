//! Data Verification (captures p-346, p-347 and p-348).
//!
//! The reference offers three tests and asks for a backup before it starts.
//! Figtree runs the two checks it can make against its own company file and
//! reports the reference's sentence when both pass.

use serde::{Deserialize, Serialize};

pub const TITLE: &str = "Data Verification";
pub const GROUP: &str = "Selected Tests";
pub const RELIABILITY: &str = "Data Reliability";
pub const RELIABILITY_NOTE: &str =
    "Tests your company data files for errors and makes repairs, when possible.";
pub const ACCESS: &str = "Data Access";
pub const ACCESS_NOTE: &str = "Tests this workstation for the ability to properly read and write data files. This test should be run from each Figtree workstation.";
pub const BOTH: &str = "Both Tests (recommended)";
pub const NEVER: &str = "This test has never been run.";
pub const OK_RESULT: &str = "Data access was successfully verified.";
pub const RESULT_NOTE: &str =
    "To examine details of the tests that were run, select the View Error Log button.";
pub const BUTTONS: [&str; 3] = ["Start", "Cancel", "Help"];
pub const RESULT_BUTTONS: [&str; 3] = ["Close", "View Error Log", "Help"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verification {
    /// 0 reliability, 1 access, 2 both; the reference opens on both.
    pub choice: usize,
    #[serde(skip)]
    pub started: bool,
    #[serde(skip)]
    pub start_requested: bool,
    /// The two "last run" notes, filled in when the window opens.
    #[serde(skip)]
    pub reliability_note: String,
    #[serde(skip)]
    pub access_note: String,
    #[serde(skip)]
    pub result: Option<String>,
    #[serde(skip)]
    pub log: Vec<String>,
}

impl Default for Verification {
    fn default() -> Self {
        Self {
            choice: 2,
            started: false,
            start_requested: false,
            reliability_note: String::new(),
            access_note: String::new(),
            result: None,
            log: Vec::new(),
        }
    }
}

impl Verification {
    /// Loads the two notes and leaves the rest at its opening state.
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        Self {
            reliability_note: Self::note(db, "reliability"),
            access_note: Self::note(db, "access"),
            ..Self::default()
        }
    }

    /// The note under a test, using the last run recorded in the settings.
    pub fn note(db: &figtree_store::CompanyDb, which: &str) -> String {
        match db.setting(&format!("verify.last.{which}")).ok().flatten() {
            Some(date) => format!("This test was last run on {date}."),
            None => NEVER.to_string(),
        }
    }

    /// Runs the chosen tests. Reliability checks that every saved journal
    /// balances; access writes and reads a setting.
    pub fn run(&mut self, db: &figtree_store::CompanyDb) -> String {
        let mut lines = Vec::new();
        let mut ok = true;
        if self.choice != 1 {
            let entries = db.journals().unwrap_or_default();
            let bad = entries
                .iter()
                .filter(|entry| {
                    entry.rows.iter().fold(0i64, |sum, row| {
                        sum + row.debit.cents() - row.credit.cents()
                    }) != 0
                })
                .count();
            if bad == 0 {
                lines.push(format!(
                    "Data reliability: {} journals read, all balanced.",
                    entries.len()
                ));
            } else {
                lines.push(format!("Data reliability: {bad} journals do not balance."));
                ok = false;
            }
        }
        if self.choice != 0 {
            let probe = db.set_setting("verify.probe", "ok").is_ok()
                && db.setting("verify.probe").ok().flatten().as_deref() == Some("ok");
            if probe {
                lines.push("Data access: read and write both worked.".to_string());
            } else {
                lines.push("Data access: the company file could not be written.".to_string());
                ok = false;
            }
        }
        let day = figtree_core::arap::Date::today();
        let date = format!("{:02}/{:02}/{:02}", day.month, day.day, day.year % 100);
        let _ = db.set_setting("verify.last.reliability", &date);
        let _ = db.set_setting("verify.last.access", &date);
        lines.push(format!("Run on {date}."));
        self.started = true;
        self.log = lines;
        self.result = Some(
            if ok {
                OK_RESULT
            } else {
                "Data verification found problems."
            }
            .to_string(),
        );
        self.result.clone().unwrap_or_default()
    }
}

pub fn draw_verification(ui: &mut egui::Ui, window: &mut Verification) {
    // The window title carries the name; the reference has no heading inside
    // (capture p-346).
    ui.set_max_width(520.0);
    if let Some(result) = &window.result {
        ui.label(result.clone());
        ui.label(RESULT_NOTE);
        ui.horizontal(|ui| {
            for (index, label) in RESULT_BUTTONS.iter().enumerate() {
                if ui.button(*label).clicked() && index == 1 {
                    window.result = None;
                    window.started = false;
                }
            }
        });
        return;
    }
    ui.group(|ui| {
        ui.label(GROUP);
        // Each radio sits beside its explanation, as in the reference.
        let mut test = |ui: &mut egui::Ui, choice: usize, name: &str, note: &str, ran: &str| {
            ui.horizontal_top(|ui| {
                ui.radio_value(&mut window.choice, choice, name);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(note).wrap());
                    ui.add(egui::Label::new(ran).wrap());
                });
            });
        };
        test(
            ui,
            0,
            RELIABILITY,
            RELIABILITY_NOTE,
            &window.reliability_note,
        );
        test(ui, 1, ACCESS, ACCESS_NOTE, &window.access_note);
        ui.radio_value(&mut window.choice, 2, BOTH);
    });
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for label in BUTTONS[1..].iter().rev() {
                let _ = ui.button(*label);
            }
            if ui.button("Start").clicked() {
                window.start_requested = true;
            }
        });
    });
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

    #[test]
    fn the_window_opens_on_both_tests_and_both_pass_on_a_clean_file() {
        let db = company();
        let mut window = Verification::default();
        assert_eq!(window.choice, 2);
        window.run(&db);
        assert_eq!(window.result.as_deref(), Some(OK_RESULT));
        assert!(window
            .log
            .iter()
            .any(|line| line.starts_with("Data reliability")));
        assert!(window
            .log
            .iter()
            .any(|line| line.starts_with("Data access")));
    }

    #[test]
    fn a_journal_that_does_not_balance_fails_the_reliability_test() {
        let mut db = company();
        let mut entry = figtree_core::journal::JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: "12/06/26".to_string(),
            period: figtree_core::period::Period::new(2026, 12),
            posted: true,
            reference: "BAD".into(),
            description: "Out of balance".into(),
            rows: Vec::new(),
            reversing: false,
        };
        entry.rows.push(figtree_core::journal::JournalRow::debit(
            "1100",
            "Cash",
            figtree_core::money::Cents::from_cents(100),
        ));
        db.save_journal(&entry).expect("save");
        let mut window = Verification {
            choice: 0,
            ..Verification::default()
        };
        window.run(&db);
        assert!(window
            .log
            .iter()
            .any(|line| line.contains("do not balance")));
    }
}
