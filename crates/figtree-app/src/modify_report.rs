//! Modify Report - General Ledger Trial Balance (capture p-146), and the same
//! window for the other stock GL reports.
//!
//! The window shares its shape across reports: dates, sorting and summary, the
//! Columns and Fonts links, and a filter list with the filters already on the
//! report. What changes per report is the sort column, the filter names and
//! whether the zero-amount and summarise ticks appear.
//!
//! Other Options carries the three links the captures show: Columns, Fonts and
//! Page Setup (p-409, p-648, p-652).

use figtree_core::arap::Date;
use serde::{Deserialize, Serialize};

pub const DATE_LABEL: &str = "Date:";
/// The General Ledger report labels the same row "Time Frame:" (capture p-648).
pub const TIME_FRAME_LABEL: &str = "Time Frame:";
/// Its summary row is a list with "Detail" in it, not the tick other reports use.
pub const SUMMARIZE_BY_LABEL: &str = "Summarize by:";
pub const DATE_CHOICES: [&str; 4] = [
    "Specific Period",
    "This Period",
    "This Year",
    "Year to Date",
];
pub const NO_DATES: &str = "No date options are available for this report";
pub const AS_OF: &str = "As of:";
pub const AS_OF_CHOICES: [&str; 3] = ["Current Period", "Today", "Chosen Date"];
pub const SORT_LABEL: &str = "Sort by:";
pub const SORTING: &str = "Sorting and Summary";
pub const OTHER_OPTIONS: &str = "Other Options";
pub const COLUMNS: &str = "Columns";
pub const FONTS: &str = "Fonts";
pub const FILTERS: &str = "Filters";
pub const SELECT_FILTER: &str = "Select a filter:";
pub const SELECT_OPTION: &str = "Select an option:";
pub const FILTERS_ON: &str = "Filters on report:";
pub const FILTER_COLUMNS: [&str; 2] = ["Filter", "Set To"];
pub const CLEAR_ALL: &str = "Clear All Filters";
pub const ZERO_AMOUNTS: &str = "Include accounts with zero amounts";
/// The two ticks under it on the General Ledger report (capture p-648).
pub const HIDE_SUBTOTALS: &str = "Hide period subtotals on multiple period report";
pub const SHORTEN_DESCRIPTION: &str = "Shorten description";
pub const SUMMARISE: &str = "Summarize report";
pub const BUTTONS: [&str; 3] = ["OK", "Cancel", "Help"];

/// False for the captured filters a cash report cannot honour, because the
/// company file does not record what they ask about.
pub fn cash_filter_works(name: &str) -> bool {
    !matches!(
        name,
        "Source" | "Printed" | "Payment Method" | "Approval Status"
    )
}

/// The report the window is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    TrialBalance,
    ChartOfAccounts,
    GeneralLedger,
    CheckRegister,
    PurchaseJournal,
    CashDisbursementsJournal,
    CashReceiptsJournal,
    InvoiceRegister,
    CustomerList,
    VendorList,
    VendorLedgers,
    CustomerLedgers,
    CashRequirements,
    Vendor1099,
    PayrollJournal,
    TransactionDetail,
}

impl Kind {
    /// The window title, which is the report's own name.
    pub fn title(self) -> &'static str {
        match self {
            Self::TrialBalance => "Modify Report - General Ledger Trial Balance",
            Self::ChartOfAccounts => "Modify Report - Chart of Accounts",
            Self::GeneralLedger => "Modify Report - General Ledger",
            Self::CheckRegister => "Modify Report - Check Register",
            Self::PurchaseJournal => "Modify Report - Purchase Journal",
            Self::CashDisbursementsJournal => "Modify Report - Cash Disbursements Journal",
            Self::CashReceiptsJournal => "Modify Report - Cash Receipts Journal",
            Self::InvoiceRegister => "Modify Report - Invoice Register",
            Self::CustomerList => "Modify Report - Customer List",
            Self::VendorList => "Modify Report - Vendor List",
            Self::VendorLedgers => "Modify Report - Vendor Ledgers",
            Self::CustomerLedgers => "Modify Report - Customer Ledgers",
            Self::CashRequirements => "Modify Report - Cash Requirements",
            Self::Vendor1099 => "Modify Report - 1099 Vendor Report",
            Self::PayrollJournal => "Modify Report - Payroll Journal",
            Self::TransactionDetail => "Modify Report - Transaction Detail Report",
        }
    }

    pub fn sort_choices(self) -> &'static [&'static str] {
        match self {
            Self::TrialBalance | Self::ChartOfAccounts => {
                &["GL Account ID", "GL Account Description", "Account Type"]
            }
            Self::GeneralLedger => &["GL Account ID", "GL Account Description"],
            Self::CashReceiptsJournal => &[
                "Check Date",
                "Customer ID",
                "Cash Account ID",
                "Reference Number",
            ],
            Self::InvoiceRegister => &[
                "Invoice / Credit Memo Number",
                "Date",
                "Customer ID",
                "AR Account ID",
            ],
            Self::CustomerList => &["Customer ID", "Customer Name", "Customer Type", "Balance"],
            Self::VendorList => &["Vendor ID", "Vendor Name", "Vendor Type", "Balance"],
            Self::VendorLedgers => &["Vendor ID", "Vendor Name"],
            Self::CustomerLedgers => &["Customer ID", "Customer Name"],
            Self::CashRequirements => &["Vendor ID", "Vendor Name", "Amount Due", "Due Date"],
            Self::Vendor1099 => &["Vendor ID", "Vendor Name", "1099 Amount"],
            Self::CheckRegister | Self::PurchaseJournal | Self::CashDisbursementsJournal => {
                &["Date", "Check Number", "Cash Account ID"]
            }
            // Only Check Date is observed (capture p-409); the rest is the
            // reference's own ordering for a payroll journal.
            Self::PayrollJournal => &["Check Date", "Employee ID", "Employee Name"],
            // The report prints "Report order is by Date" (capture p-431).
            Self::TransactionDetail => &["Date"],
        }
    }

    /// The filters the capture shows, in its order.
    pub fn filter_names(self) -> &'static [&'static str] {
        match self {
            Self::TrialBalance => &[
                "GL Account ID",
                "GL Account Description",
                "Department Mask",
                "Account Type",
                "Active/Inactive",
            ],
            Self::ChartOfAccounts => &[
                "GL Account ID",
                "GL Account Description",
                "Account Type",
                "Active/Inactive",
            ],
            Self::GeneralLedger => &["GL Account ID", "GL Account Description", "Account Type"],
            Self::CheckRegister => &[
                "Cash Account ID",
                "Check Number",
                "Source",
                "Printed",
                "Cust., Vend., or Emp. ID",
            ],
            Self::PurchaseJournal => &[
                "AP Account ID",
                "Invoice/CM Number",
                "Vendor ID",
                "Vendor Type",
                "Credit Memos",
                "1099 Type",
                "GL Account ID",
            ],
            Self::CashDisbursementsJournal => &[
                "Cash Account ID",
                "Check Number",
                "Vendor ID",
                "Vendor Name",
                "Vendor Type",
                "1099 Type",
                "GL Account ID",
            ],
            Self::CashReceiptsJournal => &[
                "Cash Account ID",
                "Reference Number",
                "Customer ID",
                "Customer Type",
                "Payment Method",
                "Approval Status",
                "Customer Name",
            ],
            Self::InvoiceRegister => &[
                "AR Account ID",
                "Invoice/CM Number",
                "Customer ID",
                "Customer Type",
                "Ship To Name/Contact",
                "Printed Status",
                "Credit Memos",
            ],
            Self::CustomerList => &[
                "Customer ID",
                "Customer Name",
                "Customer Type",
                "Active/Inactive",
                "Customer/Prospect",
                "Second Contact",
                "Reference",
            ],
            Self::VendorList => &[
                "Vendor ID",
                "Vendor Name",
                "1099 Type",
                "Vendor Type",
                "Active/Inactive",
                "Office Manager",
                "Account Rep",
            ],
            Self::VendorLedgers => &["Vendor ID", "Vendor Name", "Vendor Type"],
            Self::CustomerLedgers => &["Customer ID", "Customer Name", "Customer Type"],
            Self::CashRequirements => &[
                "AP Account ID",
                "Vendor ID",
                "Vendor Name",
                "Vendor Type",
                "Invoice Status",
                "Amount Due",
                "Aging Category",
            ],
            Self::Vendor1099 => &["Vendor ID", "Vendor Name", "Vendor Type", "1099 Type"],
            Self::PayrollJournal => &[
                "GL Cash Account ID",
                "Check Number",
                "Employee Type",
                "Employee ID",
                "Employee Name",
            ],
            // The report always covers all transaction types, so the window
            // offers no filter it would not honour.
            Self::TransactionDetail => &[],
        }
    }

    /// The GL reports print "As of"; the journal registers print From and To.
    /// The customer and vendor lists print no dates at all; the reference says
    /// so in the window instead of showing the From and To boxes.
    pub fn shows_dates(self) -> bool {
        !matches!(
            self,
            Self::CustomerList | Self::VendorList | Self::Vendor1099
        )
    }

    /// The 1099 report asks for a year to preview instead of a date range.
    pub fn shows_year(self) -> bool {
        self == Self::Vendor1099
    }

    /// The cash requirements window shows a bare as-of date, not the choice box.
    pub fn shows_as_of_date_only(self) -> bool {
        self == Self::CashRequirements
    }

    pub fn shows_range(self) -> bool {
        matches!(
            self,
            Self::CheckRegister
                | Self::PurchaseJournal
                | Self::CashDisbursementsJournal
                | Self::CashReceiptsJournal
                | Self::InvoiceRegister
                | Self::VendorLedgers
                | Self::CustomerLedgers
                | Self::PayrollJournal
                | Self::TransactionDetail
        )
    }

    /// The reports whose dates, sort and filters choose recorded cash
    /// transactions.
    pub fn is_cash(self) -> bool {
        matches!(
            self,
            Self::CheckRegister | Self::CashDisbursementsJournal | Self::CashReceiptsJournal
        )
    }

    /// The reports whose dates and sort OK keeps, and which cover the range
    /// they name.
    pub fn keeps_range(self) -> bool {
        self.is_cash() || self == Self::TransactionDetail
    }

    /// The settings key a report's kept dates and sort live under.
    pub fn options_key(self) -> String {
        self.filter_key()
            .replace("report.filters", "report.options")
    }

    /// The settings key each window's filters live under.
    pub fn filter_key(self) -> &'static str {
        match self {
            Self::TrialBalance | Self::ChartOfAccounts | Self::GeneralLedger => "report.filters.gl",
            Self::CheckRegister => "report.filters.check-register",
            Self::PurchaseJournal => "report.filters.purchase-journal",
            Self::CashDisbursementsJournal => "report.filters.cash-disbursements",
            Self::CashReceiptsJournal => "report.filters.cash-receipts",
            Self::InvoiceRegister => "report.filters.invoice-register",
            Self::CustomerList => "report.filters.customer-list",
            Self::VendorList => "report.filters.vendor-list",
            Self::VendorLedgers => "report.filters.vendor-ledgers",
            Self::CustomerLedgers => "report.filters.customer-ledgers",
            Self::CashRequirements => "report.filters.cash-requirements",
            Self::Vendor1099 => "report.filters.vendor-1099",
            Self::PayrollJournal => "report.filters.payroll-journal",
            Self::TransactionDetail => "report.filters.transaction-detail",
        }
    }

    /// The reference opens this window with these filters already set.
    pub fn starting_filters(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::PurchaseJournal => &[("Credit Memos", "Yes"), ("Include Drop Shipments", "Yes")],
            Self::InvoiceRegister => &[("Credit Memos", "Yes")],
            Self::CustomerList => &[("Customer/Prospect", "Customer")],
            Self::CashRequirements => &[("Invoice Status", "Invoices Due (no discount available)")],
            _ => &[],
        }
    }

    /// The ledger windows carry the no-activity tick; the reference opens it
    /// already set.
    pub fn no_activity_label(self) -> Option<&'static str> {
        match self {
            Self::VendorLedgers => Some("Include vendors with no activity and a zero balance"),
            Self::CustomerLedgers => Some("Include customers with no activity and a zero balance"),
            _ => None,
        }
    }

    /// Only the purchase journal carries the shorten-description tick.
    pub fn shows_shorten(self) -> bool {
        matches!(
            self,
            Self::PurchaseJournal | Self::CashDisbursementsJournal | Self::CashReceiptsJournal
        )
    }

    pub fn shows_zero_amounts(self) -> bool {
        self == Self::TrialBalance
    }

    /// The check register's window has no Summarize report tick (capture p-223).
    /// The transaction detail prints in summary format only.
    pub fn shows_summarise(self) -> bool {
        !matches!(
            self,
            Self::TrialBalance | Self::CheckRegister | Self::TransactionDetail
        )
    }

    /// The invoice register opens with Summarize report already ticked.
    pub fn default_summarise(self) -> bool {
        self == Self::InvoiceRegister
    }

    /// Which report a chosen name opens, if it is one of these.
    pub fn from_report_name(name: &str) -> Option<Self> {
        if name.contains("Trial Balance") {
            Some(Self::TrialBalance)
        } else if name.contains("Chart of Accounts") {
            Some(Self::ChartOfAccounts)
        } else if name.contains("1099 Vendor Report") {
            Some(Self::Vendor1099)
        } else if name.contains("Cash Requirements") {
            Some(Self::CashRequirements)
        } else if name.contains("Vendor Ledgers") {
            Some(Self::VendorLedgers)
        } else if name.contains("Customer Ledgers") {
            Some(Self::CustomerLedgers)
        } else if name.contains("Vendor List") {
            Some(Self::VendorList)
        } else if name.contains("Customer List") {
            Some(Self::CustomerList)
        } else if name.contains("Invoice Register") {
            Some(Self::InvoiceRegister)
        } else if name.contains("Cash Receipts Journal") {
            Some(Self::CashReceiptsJournal)
        } else if name.contains("Cash Disbursements Journal") {
            Some(Self::CashDisbursementsJournal)
        } else if name.contains("Purchase Journal") {
            Some(Self::PurchaseJournal)
        } else if name.contains("Payroll Journal") {
            Some(Self::PayrollJournal)
        } else if name.contains("Check Register") {
            Some(Self::CheckRegister)
        } else if name.contains("Transaction Detail Report") {
            Some(Self::TransactionDetail)
        } else if name.contains("General Ledger") && !name.contains("Summary") {
            Some(Self::GeneralLedger)
        } else {
            None
        }
    }
}

/// What OK keeps of a report's dates and sort, by the names on screen.
#[derive(Serialize, Deserialize)]
struct KeptOptions {
    dates: String,
    from: String,
    to: String,
    sort: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModifyReport {
    pub kind: Kind,
    pub date_choice: usize,
    pub as_of_choice: usize,
    pub sort: usize,
    pub zero_amounts: bool,
    pub summarise: bool,
    /// The as-of date the report will print; the reference fills it from the
    /// open period and lets it be changed.
    pub as_of_date: String,
    pub from: String,
    pub to: String,
    pub chosen_filter: usize,
    pub filters: Vec<(String, String)>,
    pub shorten_description: bool,
    /// Ticked for the General Ledger report, where the reference opens with it on
    /// (capture p-648).
    pub hide_period_subtotals: bool,
    /// "Detail" in the reference's Summarize by list (capture p-648).
    pub summarize_by: String,
    pub no_activity: bool,
    pub year: String,
    pub lower_limits: bool,
    #[serde(skip)]
    pub filter_value: String,
    #[serde(skip)]
    pub ok_requested: bool,
    #[serde(skip)]
    pub cancel_requested: bool,
    /// The Other Options group's two links (capture p-409).
    #[serde(skip)]
    pub columns_requested: bool,
    #[serde(skip)]
    pub fonts_requested: bool,
    /// The third link, Page Setup (capture p-652).
    #[serde(skip)]
    pub page_setup_requested: bool,
    /// The From and To behind each Date choice after the first, for the reports
    /// that select by them.
    #[serde(skip)]
    pub ranges: Vec<(String, String)>,
    #[serde(skip)]
    pub message: Option<String>,
}

impl ModifyReport {
    /// The window as the reference opens it: Specific Period, Current Period,
    /// the first sort column, no ticks and no filters on the report.
    pub fn new(kind: Kind, as_of_date: &str, from: &str, to: &str) -> Self {
        Self::with_year(kind, as_of_date, from, to, "")
    }

    /// The same window, with the year the 1099 report previews already filled.
    pub fn with_year(kind: Kind, as_of_date: &str, from: &str, to: &str, year: &str) -> Self {
        Self {
            kind,
            as_of_date: as_of_date.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            // The payroll journal and the cash reports open on This Period
            // (captures p-409, p-223, p-229 and p-247).
            date_choice: usize::from(kind == Kind::PayrollJournal || kind.is_cash()),
            as_of_choice: 0,
            sort: 0,
            zero_amounts: false,
            summarise: kind.default_summarise(),
            chosen_filter: 0,
            // The General Ledger report opens with shortened descriptions on, and
            // prints "with shortened descriptions" above its first line.
            shorten_description: kind == Kind::GeneralLedger,
            hide_period_subtotals: false,
            summarize_by: "Detail".to_string(),
            no_activity: kind.no_activity_label().is_some(),
            year: year.to_string(),
            lower_limits: kind == Kind::Vendor1099,
            filters: kind
                .starting_filters()
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            filter_value: String::new(),
            ok_requested: false,
            cancel_requested: false,
            columns_requested: false,
            fonts_requested: false,
            page_setup_requested: false,
            ranges: Vec::new(),
            message: None,
        }
    }

    /// Picks a Date choice and shows the range it stands for.
    pub fn choose_dates(&mut self, index: usize) {
        self.date_choice = index;
        let range = index.checked_sub(1).and_then(|at| self.ranges.get(at));
        if let Some((from, to)) = range {
            self.from.clone_from(from);
            self.to.clone_from(to);
        }
    }

    /// Typed dates are a range of their own, not the period or year picked
    /// before.
    pub fn dates_typed(&mut self) {
        if self.kind.keeps_range() {
            self.date_choice = 0;
        }
    }

    /// The inclusive range the report covers.
    pub fn range(&self) -> Result<(Date, Date), String> {
        let read = |text: &str| Date::parse(text.trim()).map_err(|_| "Invalid date".to_string());
        let (from, to) = (read(&self.from)?, read(&self.to)?);
        if from > to {
            return Err("The From date must not be after the To date.".into());
        }
        Ok((from, to))
    }

    pub fn sort_name(&self) -> &'static str {
        let choices = self.kind.sort_choices();
        choices[self.sort.min(choices.len() - 1)]
    }

    /// The dates and sort to keep, or why the range cannot be used.
    pub fn kept_options(&self) -> Result<String, String> {
        self.range()?;
        serde_json::to_string(&KeptOptions {
            dates: DATE_CHOICES[self.date_choice.min(DATE_CHOICES.len() - 1)].to_string(),
            from: self.from.clone(),
            to: self.to.clone(),
            sort: self.sort_name().to_string(),
        })
        .map_err(|error| error.to_string())
    }

    /// Puts kept choices back. Anything unreadable is said in `message`, so a
    /// report never runs on a wider choice than the one that was saved.
    pub fn restore(&mut self, options: Option<String>, filters: Option<String>) {
        let mut readable = true;
        if let Some(text) = options {
            let kept = serde_json::from_str::<KeptOptions>(&text).ok();
            let kept = kept.and_then(|kept| {
                let dates = DATE_CHOICES.iter().position(|name| *name == kept.dates)?;
                let sorts = self.kind.sort_choices();
                let sort = sorts.iter().position(|name| *name == kept.sort)?;
                Some((kept, dates, sort))
            });
            match kept {
                Some((kept, dates, sort)) => {
                    self.from = kept.from;
                    self.to = kept.to;
                    self.sort = sort;
                    // A named period follows the company, not the day it was
                    // saved.
                    self.choose_dates(dates);
                }
                None => readable = false,
            }
        }
        if let Some(text) = filters {
            match serde_json::from_str(&text) {
                Ok(filters) => self.filters = filters,
                Err(_) => readable = false,
            }
        }
        if !readable {
            self.message = Some("The saved options for this report cannot be read.".into());
        }
    }

    /// Names what is set here that the cash reports cannot honour, for the
    /// status line; empty when everything set takes effect.
    pub fn not_applied(&self) -> String {
        if !self.kind.is_cash() {
            return String::new();
        }
        let mut names: Vec<&str> = self
            .filters
            .iter()
            .map(|(name, _)| name.as_str())
            .filter(|name| !cash_filter_works(name))
            .collect();
        if self.summarise {
            names.push(SUMMARISE);
        }
        if names.is_empty() {
            String::new()
        } else {
            format!(". Not applied: {}", names.join(", "))
        }
    }
}

pub fn draw_modify_report(ui: &mut egui::Ui, window: &mut ModifyReport) {
    ui.group(|ui| {
        ui.label("Dates");
        if window.kind.shows_year() {
            ui.horizontal(|ui| {
                ui.label("Year to Preview:");
                ui.text_edit_singleline(&mut window.year);
            });
        } else if !window.kind.shows_dates() {
            ui.label(NO_DATES);
        } else {
            ui.horizontal(|ui| {
                ui.label(if window.kind == Kind::GeneralLedger {
                    TIME_FRAME_LABEL
                } else {
                    DATE_LABEL
                });
                egui::ComboBox::from_id_salt("modify-date")
                    .selected_text(DATE_CHOICES[window.date_choice.min(DATE_CHOICES.len() - 1)])
                    .show_ui(ui, |ui| {
                        for (index, choice) in DATE_CHOICES.iter().enumerate() {
                            if ui
                                .selectable_label(window.date_choice == index, *choice)
                                .clicked()
                            {
                                window.choose_dates(index);
                            }
                        }
                    });
            });
            if window.kind.shows_range() {
                ui.horizontal(|ui| {
                    ui.label("From:");
                    let from = ui.text_edit_singleline(&mut window.from).changed();
                    ui.label("To:");
                    let to = ui.text_edit_singleline(&mut window.to).changed();
                    if from || to {
                        window.dates_typed();
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label(AS_OF);
                    egui::ComboBox::from_id_salt("modify-as-of")
                        .selected_text(
                            AS_OF_CHOICES[window.as_of_choice.min(AS_OF_CHOICES.len() - 1)],
                        )
                        .show_ui(ui, |ui| {
                            for (index, choice) in AS_OF_CHOICES.iter().enumerate() {
                                ui.selectable_value(&mut window.as_of_choice, index, *choice);
                            }
                        });
                    if window.as_of_choice == 2 {
                        ui.text_edit_singleline(&mut window.as_of_date);
                    }
                });
            }
        }
    });
    ui.group(|ui| {
        ui.label(SORTING);
        ui.horizontal(|ui| {
            ui.label(SORT_LABEL);
            let choices = window.kind.sort_choices();
            egui::ComboBox::from_id_salt("modify-sort")
                .selected_text(choices[window.sort.min(choices.len() - 1)])
                .show_ui(ui, |ui| {
                    for (index, choice) in choices.iter().enumerate() {
                        ui.selectable_value(&mut window.sort, index, *choice);
                    }
                });
        });
        if window.kind == Kind::GeneralLedger {
            // The capture shows a list here, holding "Detail"; the tick below is
            // what the other reports use, so both stay and the matrix says which
            // one was seen where.
            ui.horizontal(|ui| {
                ui.label(SUMMARIZE_BY_LABEL);
                ui.label(window.summarize_by.clone());
            });
        } else if window.kind.shows_summarise() {
            ui.checkbox(&mut window.summarise, SUMMARISE);
        }
    });
    ui.group(|ui| {
        ui.label(OTHER_OPTIONS);
        if ui.link(COLUMNS).clicked() {
            window.columns_requested = true;
        }
        if ui.link(FONTS).clicked() {
            window.fonts_requested = true;
        }
        if ui.link(crate::page_setup::PAGE_SETUP_LINK).clicked() {
            window.page_setup_requested = true;
        }
    });
    let has_filters = !window.kind.filter_names().is_empty();
    let draw_filters = |ui: &mut egui::Ui| {
        ui.label(FILTERS);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label(SELECT_FILTER);
                for (index, name) in window.kind.filter_names().iter().enumerate() {
                    if ui
                        .selectable_label(window.chosen_filter == index, *name)
                        .clicked()
                    {
                        window.chosen_filter = index;
                    }
                }
            });
            ui.vertical(|ui| {
                ui.label(SELECT_OPTION);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut window.filter_value)
                            .hint_text("Set To")
                            .desired_width(140.0),
                    );
                    if ui.button("Add").clicked() && !window.filter_value.trim().is_empty() {
                        let name = window.kind.filter_names()[window
                            .chosen_filter
                            .min(window.kind.filter_names().len() - 1)]
                        .to_string();
                        let value = window.filter_value.trim().to_string();
                        window.filters.retain(|(existing, _)| existing != &name);
                        window.filters.push((name, value));
                        window.filter_value.clear();
                    }
                });
            });
        });
        if window.kind.shows_zero_amounts() {
            ui.checkbox(&mut window.zero_amounts, ZERO_AMOUNTS);
            ui.checkbox(&mut window.hide_period_subtotals, HIDE_SUBTOTALS);
            ui.checkbox(&mut window.shorten_description, SHORTEN_DESCRIPTION);
        }
        ui.horizontal(|ui| {
            ui.label(FILTERS_ON);
            egui::Grid::new("modify-filters").show(ui, |ui| {
                for heading in FILTER_COLUMNS {
                    ui.strong(heading);
                }
                ui.end_row();
                for (name, value) in &window.filters {
                    ui.label(name.clone());
                    ui.label(value.clone());
                    ui.end_row();
                }
            });
            if ui.button(CLEAR_ALL).clicked() {
                window.filters.clear();
            }
        });
    };
    if has_filters {
        ui.group(draw_filters);
    }
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button(BUTTONS[0]).clicked() {
            window.ok_requested = true;
        }
        // ponytail: Cancel answers for the Transaction Detail only; drop the
        // kind check when the other reports' Cancel is taken up.
        if ui.button(BUTTONS[1]).clicked() && window.kind == Kind::TransactionDetail {
            window.cancel_requested = true;
        }
        let _ = ui.button(BUTTONS[2]);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_general_ledger_report_opens_with_short_descriptions() {
        let window =
            ModifyReport::new(Kind::GeneralLedger, "12/31/2026", "12/1/2026", "12/31/2026");
        assert!(window.shorten_description, "capture p-648 has this ticked");
        assert_eq!(
            window.summarize_by, "Detail",
            "the capture's list says Detail"
        );
        assert!(!window.hide_period_subtotals);
        assert!(!window.zero_amounts);
        let trial = ModifyReport::new(Kind::TrialBalance, "12/31/2026", "", "");
        assert!(
            !trial.shorten_description,
            "only the ledger opens shortened"
        );
    }

    #[test]
    fn the_payroll_journal_window_opens_as_captured() {
        let window = ModifyReport::new(
            Kind::PayrollJournal,
            "Dec 31, 2026",
            "Dec 1, 2026",
            "Dec 31, 2026",
        );
        assert_eq!(window.kind.title(), "Modify Report - Payroll Journal");
        assert_eq!(DATE_CHOICES[window.date_choice], "This Period");
        assert_eq!(window.kind.sort_choices()[0], "Check Date");
        assert_eq!(
            window.kind.filter_names(),
            [
                "GL Cash Account ID",
                "Check Number",
                "Employee Type",
                "Employee ID",
                "Employee Name"
            ]
        );
        assert!(window.kind.shows_range());
    }

    #[test]
    fn the_trial_balance_window_opens_as_captured() {
        let window = ModifyReport::new(
            Kind::TrialBalance,
            "Dec 31, 2026",
            "Dec 1, 2026",
            "Dec 31, 2026",
        );
        assert_eq!(
            window.kind.title(),
            "Modify Report - General Ledger Trial Balance"
        );
        assert_eq!(DATE_CHOICES[window.date_choice], "Specific Period");
        assert_eq!(AS_OF_CHOICES[window.as_of_choice], "Current Period");
        assert_eq!(window.kind.sort_choices()[0], "GL Account ID");
        assert!(window.kind.shows_zero_amounts());
        assert!(!window.kind.shows_summarise());
        assert_eq!(
            window.kind.filter_names(),
            &[
                "GL Account ID",
                "GL Account Description",
                "Department Mask",
                "Account Type",
                "Active/Inactive"
            ]
        );
        assert!(window.filters.is_empty());
    }

    #[test]
    fn the_transaction_detail_window_answers_ok_and_cancel() {
        use egui_kittest::{kittest::Queryable, Harness};
        for (button, answer) in [("OK", (true, false)), ("Cancel", (false, true))] {
            let window = ModifyReport::new(
                Kind::TransactionDetail,
                "Dec 31, 2026",
                "Dec 7, 2026",
                "Dec 7, 2026",
            );
            assert_eq!(DATE_CHOICES[window.date_choice], "Specific Period");
            let mut harness = Harness::builder()
                .with_size(egui::vec2(900.0, 900.0))
                .build_ui_state(
                    |ui, window: &mut ModifyReport| draw_modify_report(ui, window),
                    window,
                );
            harness.run();
            assert!(harness.query_by_label(FILTERS).is_none());
            harness.get_by_label(button).click();
            harness.run();
            let window = harness.state();
            assert_eq!((window.ok_requested, window.cancel_requested), answer);
        }
    }

    #[test]
    fn report_names_choose_the_right_kind() {
        assert_eq!(
            Kind::from_report_name("<Standard> Trial Balance"),
            Some(Kind::TrialBalance)
        );
        assert_eq!(
            Kind::from_report_name("Chart of Accounts"),
            Some(Kind::ChartOfAccounts)
        );
        assert_eq!(
            Kind::from_report_name("<Standard> GL Account Summary"),
            None
        );
        assert_eq!(
            Kind::from_report_name("Transaction Detail Report"),
            Some(Kind::TransactionDetail)
        );
    }
}
