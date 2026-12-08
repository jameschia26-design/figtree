//! Statement/Invoices Defaults: which customers get a statement, and the dunning
//! wording that prints on it.
//!
//! Captures p-288 (Statement Print Options) and p-289 (Dunning Messages).

use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

pub const TABS: [&str; 2] = ["Statement Print Options", "Dunning Messages"];

pub const NEGATIVE_CHOICES: [&str; 3] = ["Always", "Never", "Only if there is activity"];
pub const ZERO_CHOICES: [&str; 3] = ["Always", "Never", "Only if there is activity"];
pub const OVERDUE_NOTE: &str = "Dunning message is based on the customer's oldest invoice.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dunning {
    pub days: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatementDefaults {
    pub any_activity: bool,
    pub balance_at_least: bool,
    pub balance_amount: Cents,
    pub invoice_past_due: bool,
    pub past_due_days: String,
    pub negative: usize,
    pub zero: usize,
    /// 0 = Balance Forward, 1 = Open Item.
    pub statement_type: usize,
    pub print_company_details: bool,
    pub dunning: Vec<Dunning>,
    #[serde(skip)]
    pub tab: usize,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for StatementDefaults {
    fn default() -> Self {
        Self::captured()
    }
}

impl StatementDefaults {
    pub fn captured() -> Self {
        Self {
            any_activity: true,
            balance_at_least: true,
            balance_amount: Cents::from_cents(100),
            invoice_past_due: true,
            past_due_days: "15".to_string(),
            negative: 0,
            zero: 1,
            statement_type: 0,
            print_company_details: true,
            dunning: vec![
                Dunning {
                    days: "0".to_string(),
                    message: "Thanks for your business.".to_string(),
                },
                // The field is narrower than the sentence, so the capture shows it cut.
                Dunning {
                    days: "30".to_string(),
                    message: "You may have forgotten this bill. Thanks for your at".to_string(),
                },
                Dunning {
                    days: "60".to_string(),
                    message: "Please attend to this payment as soon as possible.".to_string(),
                },
                Dunning {
                    days: String::new(),
                    message: String::new(),
                },
            ],
            tab: 0,
            save_requested: false,
            message: None,
        }
    }

    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut defaults = Self::captured();
        if let Ok(Some(text)) = db.setting("statement.defaults") {
            if let Ok(saved) = serde_json::from_str::<StatementDefaults>(&text) {
                defaults = saved;
                defaults.tab = 0;
                defaults.save_requested = false;
                defaults.message = None;
            }
        }
        defaults
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("statement.defaults", &text)
            .map_err(|error| error.to_string())
    }

    /// The dunning message for a customer whose oldest invoice is `days` late.
    pub fn dunning_for(&self, days: u32) -> &str {
        let mut chosen = "";
        for row in &self.dunning {
            let bound: u32 = row.days.trim().parse().unwrap_or(u32::MAX);
            if row.days.trim().is_empty() {
                // The last row covers everything the earlier ones do not.
                if chosen.is_empty() {
                    chosen = &row.message;
                }
                continue;
            }
            if days < bound {
                continue;
            }
            if chosen.is_empty() || bound <= days {
                chosen = &row.message;
            }
        }
        chosen
    }
}

pub fn draw_statement_defaults(ui: &mut egui::Ui, defaults: &mut StatementDefaults) {
    // Two tabs over nested option boxes, with OK, Cancel and Help in a column
    // at the right (capture p-288).
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_min_width(360.0);
            ui.horizontal(|ui| {
                for (index, tab) in TABS.iter().enumerate() {
                    ui.selectable_value(&mut defaults.tab, index, *tab);
                }
            });
            // A frame keeps its parent's horizontal layout, so the tab body gets
            // its own column or its rows run sideways.
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(340.0);
                    if defaults.tab == 0 {
                        ui.group(|ui| {
                            ui.vertical(|ui| {
                                ui.label("Activity and Balance Print Options");
                                ui.label("Print statements for customer accounts with:");
                                ui.checkbox(
                                    &mut defaults.any_activity,
                                    "Any activity since the last statement was printed",
                                );
                                ui.horizontal(|ui| {
                                    ui.checkbox(
                                        &mut defaults.balance_at_least,
                                        "Balances at least:",
                                    );
                                    ui.label("$");
                                    ui.monospace(defaults.balance_amount.display());
                                });
                                ui.horizontal(|ui| {
                                    ui.checkbox(
                                        &mut defaults.invoice_past_due,
                                        "At least one invoice",
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut defaults.past_due_days)
                                            .desired_width(30.0),
                                    );
                                    ui.label("days past due");
                                });
                                ui.add_space(8.0);
                                ui.label("In addition to the above options, print statements with");
                                egui::Grid::new("statement-balances")
                                    .num_columns(2)
                                    .spacing([8.0, 6.0])
                                    .show(ui, |ui| {
                                        ui.label("Negative balances:");
                                        egui::ComboBox::from_id_salt("negative-balances")
                                            .width(120.0)
                                            .selected_text(NEGATIVE_CHOICES[defaults.negative])
                                            .show_ui(ui, |ui| {
                                                for (index, choice) in
                                                    NEGATIVE_CHOICES.iter().enumerate()
                                                {
                                                    if ui
                                                        .selectable_label(
                                                            defaults.negative == index,
                                                            *choice,
                                                        )
                                                        .clicked()
                                                    {
                                                        defaults.negative = index;
                                                    }
                                                }
                                            });
                                        ui.end_row();
                                        ui.label("Zero balances:");
                                        egui::ComboBox::from_id_salt("zero-balances")
                                            .width(120.0)
                                            .selected_text(ZERO_CHOICES[defaults.zero])
                                            .show_ui(ui, |ui| {
                                                for (index, choice) in
                                                    ZERO_CHOICES.iter().enumerate()
                                                {
                                                    if ui
                                                        .selectable_label(
                                                            defaults.zero == index,
                                                            *choice,
                                                        )
                                                        .clicked()
                                                    {
                                                        defaults.zero = index;
                                                    }
                                                }
                                            });
                                        ui.end_row();
                                    });
                                ui.add_space(8.0);
                                ui.label("Set Default Statement Type to:");
                                ui.radio_value(
                                    &mut defaults.statement_type,
                                    0,
                                    "Balance Forward",
                                );
                                ui.radio_value(&mut defaults.statement_type, 1, "Open Item");
                            });
                        });
                        ui.add_space(6.0);
                        ui.group(|ui| {
                            ui.vertical(|ui| {
                                ui.label("Company Print Option");
                                ui.checkbox(
                                    &mut defaults.print_company_details,
                                    "Print your company name, address, phone number\nand fax number on invoices and statements.",
                                );
                            });
                        });
                    } else {
                        ui.label("Dunning Messages");
                        let last = defaults.dunning.len().saturating_sub(1);
                        for (index, row) in defaults.dunning.iter_mut().enumerate() {
                            if index == last {
                                ui.label("All other invoices:");
                            } else {
                                ui.horizontal(|ui| {
                                    ui.label("Invoices <");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut row.days)
                                            .desired_width(30.0),
                                    );
                                    ui.label("days overdue:");
                                });
                            }
                            ui.text_edit_singleline(&mut row.message);
                        }
                        ui.add(egui::Label::new(OVERDUE_NOTE).wrap());
                    }
                });
            });
        });
        ui.vertical(|ui| {
            if ui
                .add_sized(egui::vec2(70.0, 22.0), egui::Button::new("OK"))
                .clicked()
            {
                defaults.save_requested = true;
            }
            let _ = ui.add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Cancel"));
            let _ = ui.add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Help"));
            if let Some(message) = &defaults.message {
                ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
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
    fn the_captured_defaults_match_the_reference() {
        let defaults = StatementDefaults::captured();
        assert!(defaults.any_activity);
        assert_eq!(defaults.balance_amount, Cents::from_cents(100));
        assert_eq!(defaults.past_due_days, "15");
        assert_eq!(NEGATIVE_CHOICES[defaults.negative], "Always");
        assert_eq!(ZERO_CHOICES[defaults.zero], "Never");
        assert_eq!(defaults.statement_type, 0);
        assert!(defaults.print_company_details);
    }

    #[test]
    fn the_dunning_message_follows_the_oldest_invoice() {
        let defaults = StatementDefaults::captured();
        assert_eq!(defaults.dunning_for(0), "Thanks for your business.");
        assert_eq!(defaults.dunning_for(29), "Thanks for your business.");
        assert!(defaults
            .dunning_for(45)
            .starts_with("You may have forgotten"));
        assert_eq!(
            defaults.dunning_for(90),
            "Please attend to this payment as soon as possible."
        );
    }

    #[test]
    fn saving_keeps_the_dunning_wording() {
        let db = company();
        let mut defaults = StatementDefaults::captured();
        defaults.dunning[2].message = "Settle this now.".to_string();
        defaults.store(&db).expect("store");
        let loaded = StatementDefaults::load(&db);
        assert_eq!(loaded.dunning_for(90), "Settle this now.");
    }
}
