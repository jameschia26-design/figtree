//! Maintain Global Options.
//!
//! Four tabs captured from the offline reference: Accounting (p-291), General
//! (p-292), Partners (p-293) and Spelling (p-294). The Accounting tab decides
//! decimals, which ledger accounts stay hidden and how lists tie-break; General
//! holds performance, colour scheme and data entry; the last two cover partner
//! applications and the spell checker.

use serde::{Deserialize, Serialize};

pub const TABS: [&str; 4] = ["Accounting", "General", "Partners", "Spelling"];

pub const STANDARD_FIELDS_HELP: &str = "What fields are standard fields?";
/// The template splits this note over two statics; the window prints one line.
pub const SPELL_NOTE: &str = "Figtree spell check is available on certain windows throughout the product.  For a complete list of windows where spell check is available please click Help.";

pub const COLOUR_SCHEMES: [&str; 5] = ["Classic", "Professional", "Sand", "Splash", "Vibrant"];
pub const DICTIONARIES: [&str; 6] = [
    "American English",
    "British English",
    "Canadian English",
    "Australian English",
    "Medical",
    "Legal",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobalOptions {
    /// 0 = automatic, 1 = manual.
    pub decimal_entry: usize,
    pub quantity_places: String,
    pub unit_price_places: String,
    pub standard_places: String,
    pub hide_receivable: bool,
    pub hide_payable: bool,
    pub hide_payroll: bool,
    pub warn_unsaved: bool,
    pub hide_inactive: bool,
    pub recalc_cash: bool,
    pub timeslips_link: bool,
    /// 0 = reference number, 1 = posting order.
    pub secondary_sort: usize,
    pub no_page_length: bool,
    pub no_quantity_lookup: bool,
    pub refresh_only: bool,
    pub auto_update_reports: bool,
    pub remember_login: bool,
    /// 0 = one line, 1 = two line.
    pub line_entry: usize,
    pub auto_complete: bool,
    pub auto_create_ids: bool,
    pub auto_dropdown: bool,
    pub colour_scheme: usize,
    /// 0 = low, 1 = medium, 2 = high.
    pub partner_level: usize,
    pub spell_as_you_type: bool,
    pub spell_on_save: bool,
    /// 0 = fast, 1 = moderate, 2 = slow.
    pub spell_speed: usize,
    pub ignore_capitalized: bool,
    pub ignore_mixed_case: bool,
    pub ignore_with_numbers: bool,
    pub ignore_uppercase: bool,
    pub ignore_internet: bool,
    pub report_doubled: bool,
    pub case_sensitive: bool,
    pub suggest_split: bool,
    pub auto_correct: bool,
    pub dictionary: String,
    #[serde(skip)]
    pub tab: usize,
    #[serde(skip)]
    pub save_requested: bool,
    #[serde(skip)]
    pub reset_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for GlobalOptions {
    fn default() -> Self {
        Self::captured()
    }
}

impl GlobalOptions {
    /// The ticks the reference shows on a new company.
    pub fn captured() -> Self {
        Self {
            decimal_entry: 1,
            quantity_places: "2".to_string(),
            unit_price_places: "2".to_string(),
            standard_places: "2".to_string(),
            hide_receivable: true,
            hide_payable: false,
            hide_payroll: true,
            warn_unsaved: true,
            hide_inactive: false,
            recalc_cash: false,
            timeslips_link: false,
            secondary_sort: 0,
            no_page_length: true,
            no_quantity_lookup: false,
            refresh_only: false,
            auto_update_reports: false,
            remember_login: true,
            line_entry: 0,
            auto_complete: true,
            auto_create_ids: true,
            auto_dropdown: false,
            colour_scheme: 2,
            partner_level: 1,
            spell_as_you_type: true,
            spell_on_save: false,
            spell_speed: 1,
            ignore_capitalized: false,
            ignore_mixed_case: false,
            ignore_with_numbers: false,
            ignore_uppercase: false,
            ignore_internet: true,
            report_doubled: false,
            case_sensitive: true,
            suggest_split: false,
            auto_correct: false,
            dictionary: "American English".to_string(),
            tab: 0,
            save_requested: false,
            reset_requested: false,
            message: None,
        }
    }

    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut options = Self::captured();
        if let Ok(Some(text)) = db.setting("global.options") {
            if let Ok(saved) = serde_json::from_str::<GlobalOptions>(&text) {
                options = saved;
                options.tab = 0;
                options.save_requested = false;
                options.reset_requested = false;
                options.message = None;
            }
        }
        options
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("global.options", &text)
            .map_err(|error| error.to_string())
    }

    /// Whether the ledger accounts of that side are hidden from entry screens.
    pub fn hides_accounts(&self, kind: HideKind) -> bool {
        match kind {
            HideKind::Receivable => self.hide_receivable,
            HideKind::Payable => self.hide_payable,
            HideKind::Payroll => self.hide_payroll,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HideKind {
    Receivable,
    Payable,
    Payroll,
}

pub fn draw_global_options(ui: &mut egui::Ui, options: &mut GlobalOptions) {
    ui.horizontal_wrapped(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut options.tab, index, *tab);
        }
    });
    match options.tab {
        0 => {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label("Decimal Entry");
                    ui.radio_value(&mut options.decimal_entry, 0, "Automatic");
                    ui.radio_value(&mut options.decimal_entry, 1, "Manual");
                });
                ui.vertical(|ui| {
                    ui.label("Number of Decimal Places");
                    for (label, value) in [
                        ("Quantity fields:", &mut options.quantity_places),
                        ("Unit Price fields:", &mut options.unit_price_places),
                        ("Standard fields:", &mut options.standard_places),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(label);
                            ui.text_edit_singleline(value);
                        });
                    }
                    ui.label(STANDARD_FIELDS_HELP);
                });
            });
            ui.label("Hide General Ledger Accounts");
            ui.checkbox(
                &mut options.hide_receivable,
                "Accounts Receivable (Quotes, Sales Orders, Invoicing, Credit Memos, Receipts)",
            );
            ui.checkbox(
                &mut options.hide_payable,
                "Accounts Payable (Purchase Orders, Purchases, Credit Memos, Payments)",
            );
            ui.checkbox(&mut options.hide_payroll, "Payroll Entry");
            ui.label("Other Options");
            ui.checkbox(
                &mut options.warn_unsaved,
                "Warn if a record was changed but not saved",
            );
            ui.checkbox(&mut options.hide_inactive, "Hide inactive records");
            ui.checkbox(
                &mut options.recalc_cash,
                "Recalculate cash balance automatically in Receipts and Payments",
            );
            ui.checkbox(
                &mut options.timeslips_link,
                "Use Timeslips by Figtree Accounting Link",
            );
            ui.label(
                "When sorting transactions by date in most lists and reports, secondary sort should be by:",
            );
            ui.horizontal(|ui| {
                ui.radio_value(&mut options.secondary_sort, 0, "Reference Number");
                ui.radio_value(&mut options.secondary_sort, 1, "Posting Order");
            });
        }
        1 => {
            ui.label("Improve Performance");
            for (value, text) in [
                (&mut options.no_page_length, "Do not print total page length of reports in report headers"),
                (&mut options.no_quantity_lookup, "Do not show quantity on hand in inventory item lookup lists"),
                (&mut options.refresh_only, "Update the Business Status and Navigation Centers only when the Refresh button is clicked"),
                (&mut options.auto_update_reports, "Update reports automatically when records are saved"),
                (&mut options.remember_login, "Remember my login when switching between companies"),
            ] {
                ui.checkbox(value, text);
            }
            ui.label("Line Item Entry Display");
            ui.horizontal(|ui| {
                ui.radio_value(&mut options.line_entry, 0, "1 Line");
                ui.radio_value(&mut options.line_entry, 1, "2 Line");
            });
            ui.label("Smart Data Entry");
            ui.checkbox(&mut options.auto_complete, "Automatic field completion");
            ui.checkbox(
                &mut options.auto_create_ids,
                "Automatically create IDs on maintenance windows",
            );
            ui.checkbox(
                &mut options.auto_dropdown,
                "Drop-down list displays automatically",
            );
            ui.label("Color Scheme");
            ui.horizontal_wrapped(|ui| {
                for (index, scheme) in COLOUR_SCHEMES.iter().enumerate() {
                    ui.radio_value(&mut options.colour_scheme, index, *scheme);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Reset all one-time messages:");
                if ui.button("Reset").clicked() {
                    options.reset_requested = true;
                }
            });
        }
        2 => {
            ui.label("Figtree Partners Security Level");
            ui.radio_value(
                &mut options.partner_level,
                0,
                "Low - Allow all Figtree Partner applications to run",
            );
            ui.radio_value(
                &mut options.partner_level,
                1,
                "Medium - Warn before Figtree Partner applications run (recommended)",
            );
            ui.radio_value(
                &mut options.partner_level,
                2,
                "High - Do not allow any Figtree Partner applications to run",
            );
        }
        _ => {
            ui.label("Figtree Spell Check");
            ui.label(SPELL_NOTE);
            ui.label("Spell Check Options");
            ui.checkbox(
                &mut options.spell_as_you_type,
                "Check spelling as you type.",
            );
            ui.checkbox(
                &mut options.spell_on_save,
                "Check spelling on save or close.",
            );
            ui.label("Suggestion speed and accuracy");
            ui.radio_value(&mut options.spell_speed, 0, "Fast but less accurate");
            ui.radio_value(&mut options.spell_speed, 1, "Moderately fast and accurate");
            ui.radio_value(&mut options.spell_speed, 2, "Slow but accurate");
            ui.label("Running options");
            for (value, text) in [
                (&mut options.ignore_capitalized, "Ignore Capitalized words"),
                (
                    &mut options.ignore_mixed_case,
                    "Ignore words with mixed case",
                ),
                (
                    &mut options.ignore_with_numbers,
                    "Ignore words with numbers",
                ),
                (&mut options.ignore_uppercase, "Ignore all UPPERCASE words"),
                (&mut options.ignore_internet, "Ignore internet addresses"),
                (&mut options.report_doubled, "Report doubled words"),
                (&mut options.case_sensitive, "Case sensitive suggestions"),
                (&mut options.suggest_split, "Suggest split words"),
                (&mut options.auto_correct, "Auto correct misspelled words."),
            ] {
                ui.checkbox(value, text);
            }
            ui.horizontal(|ui| {
                ui.label("Main Dictionary Language:");
                ui.text_edit_singleline(&mut options.dictionary);
                let _ = ui.button("Custom Dictionary");
            });
        }
    }
    if let Some(message) = &options.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("OK").clicked() {
            options.save_requested = true;
        }
        let _ = ui.button("Cancel");
        let _ = ui.button("Help");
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
    fn the_captured_ticks_match_the_reference() {
        let options = GlobalOptions::captured();
        assert_eq!(options.decimal_entry, 1);
        assert_eq!(options.quantity_places, "2");
        assert!(options.hides_accounts(HideKind::Receivable));
        assert!(!options.hides_accounts(HideKind::Payable));
        assert!(options.hides_accounts(HideKind::Payroll));
        assert!(options.warn_unsaved);
        assert_eq!(options.secondary_sort, 0);
        assert!(options.no_page_length);
        assert!(options.remember_login);
        assert_eq!(COLOUR_SCHEMES[options.colour_scheme], "Sand");
        assert_eq!(options.partner_level, 1);
        assert!(options.ignore_internet);
        assert!(!options.report_doubled);
        assert_eq!(options.dictionary, "American English");
    }

    #[test]
    fn the_options_survive_a_save() {
        let db = company();
        let mut options = GlobalOptions::captured();
        options.hide_payable = true;
        options.colour_scheme = 4;
        options.store(&db).expect("store");
        let loaded = GlobalOptions::load(&db);
        assert!(loaded.hides_accounts(HideKind::Payable));
        assert_eq!(COLOUR_SCHEMES[loaded.colour_scheme], "Vibrant");
    }
}
