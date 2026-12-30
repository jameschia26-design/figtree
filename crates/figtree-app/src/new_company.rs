//! Create a New Company (captures p-96 to p-104).
//!
//! Nine pages, in the reference's order: product, company information, setup
//! method, business type, accounting method, posting method, accounting
//! periods, fiscal year and finish. Every sentence here is the capture's,
//! rebranded.

use figtree_core::period::{Period, PeriodSettings};

use serde::{Deserialize, Serialize};

pub const PAGES: [&str; 10] = [
    "Introduction",
    "Choice of Figtree Company",
    "Company Information",
    "Setup",
    "Business Type",
    "Accounting Method",
    "Posting Method",
    "Accounting Periods",
    "Fiscal Year",
    "Finish",
];
pub const PRODUCTS: [&str; 5] = [
    "Figtree Quantum Accounting 2010",
    "Figtree Premium Accounting 2010",
    "Figtree Complete Accounting 2010",
    "Figtree Pro Accounting 2010",
    "Figtree First Accounting 2010",
];
pub const PRODUCT_INTRO: &str =
    "You can create a company that is compatible with any Figtree product.";
pub const PRODUCT_LABEL: &str = "Choose a Figtree product:";
pub const INFO_TITLE: &str = "Enter your company information";
pub const INFO_NOTE: &str = "Note: You can edit this information after your company is created.";
pub const SETUP_TITLE: &str = "Select a method to create your company";
pub const SETUP_METHODS: [&str; 5] = [
    "Use a sample business type that closely matches your company (Most companies choose this)",
    "Copy settings from an existing Figtree Accounting company",
    "Convert a company from another accounting program",
    "Build your own chart of accounts (Designed for accountants and advanced users only)",
    "Consolidate existing Figtree Accounting companies",
];
pub const BUSINESS_TITLE: &str = "Select a business type";
pub const BUSINESS_INTRO: &str = "Each business type has a recommended chart of accounts, which is the list of categories (accounts) to which you assign transactions. Accountants sometimes refer to the chart of accounts as the general ledger.";
pub const BUSINESS_LABEL: &str = "Select a business type";
pub const SIMPLIFIED: [&str; 5] = [
    "Construction Company",
    "Distribution Company",
    "Manufacturing Company",
    "Retail Company",
    "Service Company",
];
pub const DETAILED: [&str; 4] = [
    "Accounting Agency",
    "Architectural Firm",
    "Consulting Firm",
    "Law Firm",
];
pub const BUSINESS_NOTE: &str = "Note: You can edit accounts after your company is created.";
pub const ACCOUNTING_TITLE: &str = "Choose an accounting method";
pub const ACCOUNTING_INTRO: &str =
    "The accounting method defines when you record income and expenses on your books.";
pub const ACCRUAL: &str = "Accrual  (Most companies choose this)";
pub const ACCRUAL_NOTE: &str = "Income is recorded when a sale occurs, regardless of when you actually receive the money. Expenses are recorded when you receive goods or services, even though you may not pay the bills for them until a later date.";
pub const CASH: &str = "Cash";
pub const CASH_NOTE: &str =
    "Income is recorded when you receive the money.  Expenses are recorded when you pay the bills.";
pub const ACCOUNTING_NOTE: &str = "Note: This cannot be changed after your company is created.";
pub const POSTING_TITLE: &str = "Choose a posting method";
pub const POSTING_INTRO: &str =
    "Posting is the process of recording a transaction on your company's books.";
pub const REALTIME: &str = "Real Time  (Most companies choose this)";
pub const REALTIME_NOTE: &str = "Each transaction is posted as it is entered and saved.";
pub const BATCH: &str = "Batch";
pub const BATCH_NOTE: &str = "Transactions are saved, then posted as a group in a second step. This gives you a chance to review for accuracy before posting.";
pub const POSTING_NOTE: &str = "Note: You can change the posting method at any time on the Maintain Company Information screen.";
pub const PERIOD_TITLE: &str = "Choose an accounting period structure";
pub const PERIOD_INTRO: &str =
    "Accounting periods are units of time that divide your fiscal year for reporting purposes.";
pub const MONTHLY: &str = "12 monthly accounting periods per year  (Most companies choose this)";
pub const NON_CALENDAR: &str = "Accounting periods that do not match the calendar months";
pub const FISCAL_TITLE: &str = "Choose the first period of your fiscal year";
pub const FISCAL_INTRO: &str = "A fiscal year is your accounting year, defined by when you open and close the books.  Most companies start their fiscal year in January.  Companies with a more seasonal business may choose to start their year in another month.";
pub const FISCAL_HINT: &str = "(Most companies start in January)";
pub const FISCAL_NOTE: &str = "Note: This cannot be changed after your company is created.";
pub const FINISH_TITLE: &str = "You are ready to create your company";
pub const FINISH_INTRO: &str = "After you click \"Finish\", your company data file will be created.  After that, you will see the Setup Guide which will help you enter your first records into Figtree.";
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub const NAME_REFUSAL: &str =
    "You must enter a value in the Company Name field before continuing.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewCompany {
    pub page: usize,
    pub product: usize,
    pub name: String,
    pub address1: String,
    pub address2: String,
    pub city_state_zip: String,
    pub country: String,
    pub telephone: String,
    pub fax: String,
    pub business_type_field: String,
    pub federal_id: String,
    pub state_id: String,
    pub unemployment_id: String,
    pub web_site: String,
    pub email: String,
    pub setup: usize,
    pub business_type: usize,
    pub detailed: bool,
    /// 0 accrual, 1 cash.
    pub accounting: usize,
    /// 0 real time, 1 batch.
    pub posting: usize,
    /// 0 monthly, 1 not calendar months.
    pub periods: usize,
    pub fiscal_month: usize,
    pub fiscal_year: String,
    #[serde(skip)]
    pub create_requested: bool,
    #[serde(skip)]
    pub cancel_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for NewCompany {
    fn default() -> Self {
        Self {
            page: 0,
            product: 0,
            name: String::new(),
            address1: String::new(),
            address2: String::new(),
            city_state_zip: String::new(),
            country: String::new(),
            telephone: String::new(),
            fax: String::new(),
            business_type_field: "Corporation".into(),
            federal_id: String::new(),
            state_id: String::new(),
            unemployment_id: String::new(),
            web_site: String::new(),
            email: String::new(),
            setup: 0,
            business_type: 4,
            detailed: false,
            accounting: 0,
            posting: 0,
            periods: 0,
            fiscal_month: 0,
            fiscal_year: "2026".into(),
            create_requested: false,
            cancel_requested: false,
            message: None,
        }
    }
}

impl NewCompany {
    pub fn title(&self) -> String {
        format!(
            "Create a New Company - {}",
            PAGES[self.page.min(PAGES.len() - 1)]
        )
    }

    pub fn business_type_name(&self) -> &'static str {
        if self.detailed {
            DETAILED[self.business_type.min(DETAILED.len() - 1)]
        } else {
            SIMPLIFIED[self.business_type.min(SIMPLIFIED.len() - 1)]
        }
    }

    /// The periods the company is created with: the chosen fiscal month, the
    /// chosen year, and the current period left at the first month.
    pub fn period_settings(&self) -> PeriodSettings {
        let year: i32 = self.fiscal_year.trim().parse().unwrap_or(2026);
        let month = (self.fiscal_month as u8).min(11) + 1;
        PeriodSettings::new(month, Period::new(year, month))
    }

    /// Next is refused while the company has no name (the reference marks the
    /// field with an asterisk).
    pub fn advance(&mut self) -> Result<(), String> {
        if self.page == 2 && self.name.trim().is_empty() {
            self.message = Some(NAME_REFUSAL.to_string());
            return Err(NAME_REFUSAL.to_string());
        }
        self.message = None;
        if self.page + 1 < PAGES.len() {
            self.page += 1;
        }
        Ok(())
    }

    pub fn back(&mut self) {
        self.page = self.page.saturating_sub(1);
        self.message = None;
    }
}

/// The chart every new company starts with: the numbers and names the
/// reference's Business Type page shows (capture p-99).
pub fn starter_chart() -> Vec<(
    &'static str,
    &'static str,
    figtree_core::account::AccountType,
)> {
    use figtree_core::account::AccountType as K;
    vec![
        ("1010", "Cash on Hand", K::Cash),
        ("1020", "Checking Account", K::Cash),
        ("1100", "Accounts Receivable", K::AccountsReceivable),
        (
            "1150",
            "Allowance for Doubtful Account",
            K::OtherCurrentAssets,
        ),
        ("1200", "Inventory", K::Inventory),
        ("1400", "Prepaid Expenses", K::OtherCurrentAssets),
        ("1500", "Property and Equipment", K::FixedAssets),
        (
            "1900",
            "Accum. Depreciation - Prop&Eq",
            K::AccumulatedDepreciation,
        ),
    ]
}

/// What the reference's first page says (capture p-95).
pub const INTRO_HEADING: &str = "Create a New Company";
pub const INTRO: &str =
    "This wizard will walk you through creating a new company.  You will be asked about your:";
pub const INTRO_ITEMS: [&str; 5] = [
    "Company name and address",
    "Business type",
    "Accounting method (cash or accrual)",
    "Accounting periods",
    "Fiscal year",
];

pub fn draw_new_company(ui: &mut egui::Ui, wizard: &mut NewCompany) {
    // The window title names the page (capture p-95); the page itself leads
    // with its own heading.
    match wizard.page {
        0 => {
            ui.heading(INTRO_HEADING);
            ui.label(INTRO);
            for item in INTRO_ITEMS {
                ui.label(format!("\u{2022}   {item}"));
            }
        }
        1 => {
            ui.label(PRODUCT_INTRO);
            ui.horizontal(|ui| {
                ui.label(PRODUCT_LABEL);
                egui::ComboBox::from_id_salt("new-company-product")
                    .selected_text(PRODUCTS[wizard.product])
                    .show_ui(ui, |ui| {
                        for (index, product) in PRODUCTS.iter().enumerate() {
                            ui.selectable_value(&mut wizard.product, index, *product);
                        }
                    });
            });
        }
        2 => {
            ui.label(INFO_TITLE);
            egui::Grid::new("new-company-info").show(ui, |ui| {
                ui.label("*Company Name:");
                ui.text_edit_singleline(&mut wizard.name);
                ui.label("Business Type:");
                ui.text_edit_singleline(&mut wizard.business_type_field);
                ui.end_row();
                ui.label("Address Line 1:");
                ui.text_edit_singleline(&mut wizard.address1);
                ui.label("Federal Employer ID:");
                ui.text_edit_singleline(&mut wizard.federal_id);
                ui.end_row();
                ui.label("Address Line 2:");
                ui.text_edit_singleline(&mut wizard.address2);
                ui.label("State Employer ID:");
                ui.text_edit_singleline(&mut wizard.state_id);
                ui.end_row();
                ui.label("City, State, Zip:");
                ui.text_edit_singleline(&mut wizard.city_state_zip);
                ui.label("St. Unemployment ID:");
                ui.text_edit_singleline(&mut wizard.unemployment_id);
                ui.end_row();
                ui.label("Country:");
                ui.text_edit_singleline(&mut wizard.country);
                ui.label("Web Site:");
                ui.text_edit_singleline(&mut wizard.web_site);
                ui.end_row();
                ui.label("Telephone:");
                ui.text_edit_singleline(&mut wizard.telephone);
                ui.label("E-mail:");
                ui.text_edit_singleline(&mut wizard.email);
                ui.end_row();
                ui.label("Fax:");
                ui.text_edit_singleline(&mut wizard.fax);
                ui.label("");
                ui.end_row();
            });
            ui.label(INFO_NOTE);
        }
        3 => {
            ui.label(SETUP_TITLE);
            for (index, method) in SETUP_METHODS.iter().enumerate() {
                ui.radio_value(&mut wizard.setup, index, *method);
            }
        }
        4 => {
            ui.label(BUSINESS_TITLE);
            ui.label(BUSINESS_INTRO);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.label(BUSINESS_LABEL);
                    ui.label("Simplified types");
                    for (index, name) in SIMPLIFIED.iter().enumerate() {
                        if ui
                            .selectable_label(
                                !wizard.detailed && wizard.business_type == index,
                                *name,
                            )
                            .clicked()
                        {
                            wizard.detailed = false;
                            wizard.business_type = index;
                        }
                    }
                    ui.label("Detailed types");
                    for (index, name) in DETAILED.iter().enumerate() {
                        if ui
                            .selectable_label(
                                wizard.detailed && wizard.business_type == index,
                                *name,
                            )
                            .clicked()
                        {
                            wizard.detailed = true;
                            wizard.business_type = index;
                        }
                    }
                });
                ui.vertical(|ui| {
                    ui.label("Chart of Accounts");
                    for (number, name, _) in starter_chart() {
                        ui.label(format!("{number} - {name}"));
                    }
                });
            });
            ui.label(BUSINESS_NOTE);
        }
        5 => {
            ui.label(ACCOUNTING_TITLE);
            ui.label(ACCOUNTING_INTRO);
            ui.radio_value(&mut wizard.accounting, 0, ACCRUAL);
            ui.label(ACCRUAL_NOTE);
            ui.radio_value(&mut wizard.accounting, 1, CASH);
            ui.label(CASH_NOTE);
            ui.label(ACCOUNTING_NOTE);
        }
        6 => {
            ui.label(POSTING_TITLE);
            ui.label(POSTING_INTRO);
            ui.radio_value(&mut wizard.posting, 0, REALTIME);
            ui.label(REALTIME_NOTE);
            ui.radio_value(&mut wizard.posting, 1, BATCH);
            ui.label(BATCH_NOTE);
            ui.label(POSTING_NOTE);
        }
        7 => {
            ui.label(PERIOD_TITLE);
            ui.label(PERIOD_INTRO);
            ui.radio_value(&mut wizard.periods, 0, MONTHLY);
            ui.radio_value(&mut wizard.periods, 1, NON_CALENDAR);
        }
        8 => {
            ui.label(FISCAL_TITLE);
            ui.label(FISCAL_INTRO);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("fiscal-month")
                    .selected_text(MONTHS[wizard.fiscal_month.min(11)])
                    .show_ui(ui, |ui| {
                        for (index, month) in MONTHS.iter().enumerate() {
                            ui.selectable_value(&mut wizard.fiscal_month, index, *month);
                        }
                    });
                ui.text_edit_singleline(&mut wizard.fiscal_year);
                ui.label(FISCAL_HINT);
            });
            ui.label(FISCAL_NOTE);
        }
        _ => {
            ui.label(FINISH_TITLE);
            ui.label(FINISH_INTRO);
            if ui.button("Finish").clicked() {
                wizard.create_requested = true;
            }
        }
    }
    if let Some(message) = &wizard.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("< Back").clicked() {
            wizard.back();
        }
        if ui.button("Next >").clicked() {
            let _ = wizard.advance();
        }
        if ui.button("Cancel").clicked() {
            wizard.cancel_requested = true;
        }
        let _ = ui.button("Help");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wizard_opens_on_the_introduction_page_with_every_page_named() {
        let wizard = NewCompany::default();
        assert_eq!(wizard.page, 0);
        assert_eq!(wizard.title(), "Create a New Company - Introduction");
        assert_eq!(wizard.product, 0);
        assert_eq!(PRODUCTS[0], "Figtree Quantum Accounting 2010");
        assert_eq!(PAGES.len(), 10);
    }

    #[test]
    fn a_company_without_a_name_cannot_move_past_the_information_page() {
        let mut wizard = NewCompany {
            page: 2,
            ..NewCompany::default()
        };
        assert_eq!(wizard.advance(), Err(NAME_REFUSAL.to_string()));
        assert_eq!(wizard.page, 2);
        wizard.name = "JAMES TRADING".into();
        assert_eq!(wizard.advance(), Ok(()));
        assert_eq!(wizard.page, 3);
    }

    #[test]
    fn the_fiscal_choice_becomes_the_company_periods() {
        let wizard = NewCompany {
            fiscal_month: 3,
            fiscal_year: "2027".into(),
            ..NewCompany::default()
        };
        let periods = wizard.period_settings();
        assert_eq!(periods.fiscal_start_month, 4);
        assert_eq!(periods.current, Period::new(2027, 4));
    }

    #[test]
    fn the_starter_chart_is_the_one_the_reference_shows() {
        let chart = starter_chart();
        assert_eq!(chart[0].0, "1010");
        assert_eq!(chart[0].1, "Cash on Hand");
        assert_eq!(chart.len(), 8);
    }

    #[test]
    fn back_stops_at_the_first_page() {
        let mut wizard = NewCompany {
            page: 1,
            ..NewCompany::default()
        };
        wizard.back();
        assert_eq!(wizard.page, 0);
        wizard.back();
        assert_eq!(wizard.page, 0);
    }
}
