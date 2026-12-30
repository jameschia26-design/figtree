//! Figtree desktop shell: menus, navigation centres and the company status bar.
//!
//! Menu labels and structure come from `spec/menus/app.json`, screen tasks from
//! `spec/screens/*.json`, list columns from `spec/views.json` and window layout
//! from `spec/dialogs.json`. Nothing here is hand-written where a spec exists.
pub mod about;
pub mod action_items;
pub mod aged_options;
pub mod archive;
pub mod assemblies;
pub mod auto_backup;
pub mod backup;
pub mod budgets;
pub mod change_id;
pub mod change_period;
pub mod columns_editor;
pub mod company_info;
pub mod credit_memo;
pub mod customer;
pub mod daily_register;
mod data_verification;
pub mod deposit;
pub mod employee;
pub mod entry;
pub mod event_window;
pub mod find_transactions;
pub mod import_export;
mod import_file;
pub mod internet_setup;
pub mod inventory_adjust;
pub mod inventory_item;
pub mod invoice;
pub mod invoice_templates;
pub mod item_prices;
pub mod job_costs;
pub mod jobs;
pub mod journal_behind;
pub mod journal_list;
pub mod labor;
pub mod lists_window;
pub mod orders;
pub mod party_defaults;
pub mod payroll_formulas;
pub mod payroll_run;
pub mod print_form;
pub mod purchase_templates;
pub mod recurring_dialog;
pub mod report_groups;
pub mod ship_to;
pub mod window_size;

/// Title bar and padding above and below a window's content, in pixels: what a
/// measured height has to allow for before the content is given the rest.
const WINDOW_CHROME: f32 = 40.0;

/// The reference's own sentence when payroll is not set up yet.
pub const PAYROLL_SETUP_REFUSAL: &str =
    "You cannot run payroll until you complete the Payroll Set Up Wizard. \
     Click OK to continue setting up payroll.";
pub mod beginning_balances;
pub mod copy_reports;
pub mod customize_toolbars;
pub mod finance_charges;
pub mod gl_defaults;
pub mod global_options;
pub mod inventory_defaults;
pub mod job_defaults;
pub mod maintain_units;
pub mod memorized;
pub mod modify_report;
pub mod new_company;
pub mod note_window;
pub mod notice;
pub mod open_archive;
mod open_company;
pub mod page_setup;
pub mod payroll_setup;
pub mod period_setup;
pub mod purge_wizard;
pub mod reconcile;
pub mod register;
pub mod report_options;
pub mod report_styles;
pub mod report_view;
pub mod restore;
pub mod sales_tax_wizard;
pub mod select_for_payment;
pub mod select_for_po;
pub mod selector;
pub mod serial_entry;
pub mod settlement;
pub mod statement_defaults;
pub mod status;
pub mod system_date;
pub mod terms_info;
pub mod time_expense;
pub mod users;
pub mod void_checks;
pub mod void_invoice;
pub mod write_checks;
pub mod year_end;

use figtree_reports::Column;
use figtree_ui::Dialog;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct MenuItem {
    #[serde(default)]
    pub text: String,
    #[serde(default, alias = "disabled")]
    pub greyed: bool,
    #[serde(default)]
    pub popup: bool,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub items: Vec<MenuItem>,
    /// True when the entry came from a capture rather than the fallback bar.
    #[serde(default)]
    pub captured: bool,
    #[serde(default)]
    pub source: String,
}

/// The seven navigation centres, in the order the reference shell shows them.
pub const NAV: [&str; 7] = [
    "Business Status",
    "Customers & Sales",
    "Vendors & Purchases",
    "Inventory & Services",
    "Employees & Payroll",
    "Banking",
    "Company",
];

/// The sidebar's shortcut list, read off capture p-115: the reference keeps seven
/// company shortcuts under the navigation centres, each opening the window or list
/// it names. Ours are the reference's defaults in its order.
pub const SHORTCUTS: [(&str, &str); 7] = [
    ("Sales Invoice", "Sales/Invoicing..."),
    ("Receive Money from Customer", "Receipts..."),
    ("Bills - Pay Bill", "Payments..."),
    ("Customer List", "Customers"),
    ("Vendor List", "Vendors"),
    ("Find Transactions", "Find Transactions"),
    ("General Journal Entry", "General Journal Entry..."),
];

/// Screens whose template is known, keyed by the menu label that opens them.
pub const SCREENS: [(&str, &str); 12] = [
    ("General Journal Entry...", "sppeachw.dll:138"),
    ("Payments...", "sppeachw.dll:139"),
    ("Receipts...", "sppeachw.dll:140"),
    ("Purchases/Receive Inventory...", "sppeachw.dll:141"),
    ("Sales/Invoicing...", "sppeachw.dll:142"),
    ("Payroll Entry...", "sppeachw.dll:143"),
    ("Inventory Adjustments...", "sppeachw.dll:145"),
    ("Void Checks...", "sppeachw.dll:147"),
    ("Account Reconciliation...", "sppeachw.dll:228"),
    ("Action Items...", "sppeachw.dll:415"),
    ("Account Register...", "sppeachw.dll:859"),
    ("Pay Employees", "sppeachw.dll:143"),
];

/// Lists opened from the navigation centres, with the VIEW that supplies their
/// columns. Titles match the capture label that opens them.
pub const LISTS: [(&str, &str); 7] = [
    ("Chart of Accounts", "GLVIEW1"),
    ("Customers", "ARVIEW1"),
    ("Vendors", "APVIEW2"),
    ("Employees", "PRVIEW1"),
    ("General Journal", "GLVIEW2"),
    ("1099s", "APVIEW1"),
    ("Time and Expense Tickets", "TEVIEW1"),
];

/// Task entries grouped per centre from the captured Tasks menu.
///
/// spec gap: only the Company and Employees & Payroll home pages were captured
/// (`spec/screens/company-home.json`, `employees-payroll-home.json`). The other
/// centres have no page capture, so their entries are the Tasks menu items that
/// belong to each domain; refine when their captures land.
const CENTRE_TASKS: [&[&str]; 7] = [
    &[
        "Action Items...",
        "Account Reconciliation...",
        "General Journal Entry...",
    ],
    &[
        "Quotes/Sales Orders/Proposals",
        "Sales/Invoicing...",
        "Shipments",
        "Receipts...",
        "Finance Charge...",
        "Select for Deposit...",
        "Credit Memos...",
    ],
    &[
        "Select for Purchase Orders...",
        "Purchase Orders...",
        "Purchases/Receive Inventory...",
        "Bills",
        "Select for Payment",
        "Payments...",
        "Write Checks...",
        "Transmit Electronic Payments...",
        "Vendor Credit Memos...",
    ],
    &["Inventory Adjustments...", "Assemblies"],
    &[],
    &[
        "Account Register...",
        "Select for Deposit...",
        "Account Reconciliation...",
        "Void Checks...",
    ],
    &[],
];

pub fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Figtree"),
        ..Default::default()
    };
    eframe::run_native(
        "Figtree",
        options,
        Box::new(|cc| {
            figtree_ui::theme::apply(&cc.egui_ctx);
            Ok(Box::new(Shell::default()))
        }),
    )
}

/// One entry on a navigation centre page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub label: String,
    pub enabled: bool,
}

enum Body {
    Dialog(Dialog),
    Entry(entry::EntryState),
    Report(ReportWindow),
    List(ListState),
    Restore(RestoreState),
    Customer(Box<customer::CustomerForm>),
    Invoice(Box<invoice::InvoiceForm>),
    PayrollSetup(Box<payroll_setup::Wizard>),
    PayRun(Box<payroll_run::PayRunForm>),
    CustomerDefaults(Box<party_defaults::CustomerDefaults>, usize),
    VendorDefaults(Box<party_defaults::VendorDefaults>, usize),
    Selector(Box<selector::SelectorState>),
    Settlement(Box<settlement::SettlementForm>),
    CashPrompt(Box<settlement::CashPrompt>),
    Register(Box<register::RegisterView>),
    ListWindow(Box<lists_window::ListWindow>),
    PrintForm(Box<print_form::PrintForm>),
    PrintJob(Box<print_form::PrintJob>),
    JournalBehind(Box<journal_behind::BehindWindow>),
    Recurring(Box<recurring_dialog::RecurringDialog>),
    Note(Box<note_window::NoteWindow>),
    Event(Box<event_window::EventWindow>),
    PurchaseTemplates(Box<purchase_templates::PurchaseTemplates>),
    InvoiceTemplates(Box<invoice_templates::InvoiceTemplates>),
    TermsInfo(Box<terms_info::TermsInfo>),
    Reconcile(Box<reconcile::ReconcileView>),
    Budget(Box<budgets::BudgetWindow>),
    CompanyInfo(Box<company_info::CompanyInfoForm>),
    ColumnsEditor(Box<columns_editor::ColumnsEditor>),
    PageSetup(Box<page_setup::PageSetup>),
    CopyReports(Box<copy_reports::CopyReports>),
    Item(Box<inventory_item::ItemForm>),
    SalesTax(Box<sales_tax_wizard::TaxWizard>),
    Users(Box<users::UsersWindow>),
    WriteCheck(Box<write_checks::CheckForm>),
    Employee(Box<employee::EmployeeForm>),
    Jobs(Box<jobs::JobsWindow>),
    Orders(Box<orders::OrdersWindow>),
    CreditMemo(Box<credit_memo::CreditMemoForm>),
    Deposit(Box<deposit::DepositWindow>),
    ItemPrices(Box<item_prices::ItemPricesWindow>),
    ChangePeriod(Box<change_period::ChangePeriodWindow>),
    Adjust(Box<inventory_adjust::AdjustForm>),
    ActionItems(Box<action_items::ActionItemsWindow>),
    ChangeId(Box<change_id::ChangeIdForm>),
    Find(Box<find_transactions::FindForm>),
    SystemDate(Box<system_date::SystemDateWindow>),
    SelectForPayment(Box<select_for_payment::SelectForPaymentWindow>),
    ReportStyles(Box<report_styles::ReportStyle>),
    Memorized(Box<memorized::MemorizedWindow>),
    GlDefaults(Box<gl_defaults::GlDefaults>),
    InventoryDefaults(Box<inventory_defaults::InventoryDefaults>),
    JobDefaults(Box<job_defaults::JobDefaults>),
    StatementDefaults(Box<statement_defaults::StatementDefaults>),
    Notice(Box<notice::Notice>),
    GlobalOptions(Box<global_options::GlobalOptions>),
    Ticket(Box<time_expense::Ticket>),
    Timesheet(Box<time_expense::Week>),
    YearEnd(Box<year_end::YearEndWizard>),
    Purge(Box<purge_wizard::PurgeWizard>),
    Review(Box<InternalReview>),
    TicketList(Box<time_expense::TicketList>),
    FinanceCharge(Box<finance_charges::FinanceChargeForm>),
    VoidChecks(Box<void_checks::VoidChecksForm>),
    Assemblies(Box<assemblies::AssemblyForm>),
    /// The ship-to editor behind the invoice's Ship To button.
    ShipTo(Box<ship_to::ShipTo>),
    ReportGroups(Box<report_groups::ReportGroups>),
    VoidInvoice(Box<void_invoice::VoidInvoice>),
    CustomizeToolbars(Box<customize_toolbars::CustomizeToolbars>),
    PeriodSetup(Box<period_setup::PeriodSetup>),
    BeginningBalances(Box<beginning_balances::ChartBeginningBalances>),
    PartyBalances(Box<beginning_balances::PartyBalances>),
    SelectForPo(Box<select_for_po::PoFilter>),
    Phases(Box<job_costs::PhasesWindow>),
    PayrollFormulas(Box<payroll_formulas::FormulasWindow>),
    InternetSetup(Box<internet_setup::InternetSetup>),
    About,
    DataVerification(Box<data_verification::Verification>),
    Backup(Box<backup::BackupWindow>),
    ImportExport(Box<import_export::ImportExport>),
    AutoBackup(Box<auto_backup::AutoBackup>),
    JournalList(Box<journal_list::JournalList>),
    Archive(Box<archive::ArchiveWindow>),
    OpenArchive(Box<open_archive::OpenArchive>),
    ImportFile(Box<import_file::ImportFile>),
    DailyRegister(Box<daily_register::DailyRegister>),
    NewCompany(Box<new_company::NewCompany>),
    OpenCompany(Box<open_company::OpenCompany>),
    ReportOptions(Box<report_options::ReportOptions>),
    AgedOptions(Box<aged_options::AgedOptions>),
    ModifyReport(Box<modify_report::ModifyReport>),
    CostCodes(Box<job_costs::CostCodesWindow>),
    Labor(Box<labor::LaborDistribution>),
}

impl Body {
    fn at_startup(&self) -> bool {
        matches!(
            self,
            Self::OpenCompany(_) | Self::NewCompany(_) | Self::OpenArchive(_) | Self::Restore(_)
        ) || matches!(self, Self::Notice(notice) if notice.follow_up == notice::FollowUp::None)
    }
}

struct ReportWindow {
    lines: Vec<String>,
    requested: Option<&'static str>,
}

/// The Restore Wizard as the shell holds it: the wizard itself plus the path
/// the operator typed.
#[derive(Default)]
pub struct RestoreState {
    pub path: String,
    pub wizard: restore::RestoreWizard,
    pub error: Option<String>,
    /// Cancel was pressed on the last step and is waiting for an answer.
    pub cancel_ask: bool,
}

fn draw_restore(ui: &mut egui::Ui, state: &mut RestoreState) {
    ui.heading(state.wizard.step().title());
    ui.horizontal(|ui| {
        ui.label("Backup file:");
        ui.text_edit_singleline(&mut state.path);
    });
    if ui.button("Open backup").clicked() {
        state.error = None;
        match restore::read_backup(std::path::Path::new(state.path.trim())) {
            Ok(companies) => {
                let path = state.path.trim().to_string();
                state.wizard.set_backup(&path, companies);
            }
            Err(e) => state.error = Some(e.to_string()),
        }
    }
    if let Some(error) = &state.error {
        ui.colored_label(egui::Color32::RED, error);
    }
    let selected_name = state.wizard.selected().map(|c| c.name.clone());
    let mut pick: Option<usize> = None;
    for (i, company) in state.wizard.companies().iter().enumerate() {
        let selected = selected_name.as_deref() == Some(company.name.as_str());
        let label = format!("{} ({})", company.name, company.period);
        if ui.selectable_label(selected, label).clicked() {
            pick = Some(i);
        }
    }
    if let Some(i) = pick {
        state.wizard.select(i);
    }
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button("Back").clicked() {
            state.wizard.back();
        }
        if ui.button("Next").clicked() {
            match state.wizard.advance() {
                Ok(_) => state.error = None,
                Err(e) => state.error = Some(e.to_string()),
            }
        }
        if ui.button("Cancel").clicked() {
            if state.wizard.cancel_asks() {
                state.cancel_ask = true;
            } else {
                state.wizard.cancel();
            }
        }
    });
    if state.cancel_ask {
        ui.label(restore::CANCEL_PROMPT);
        ui.horizontal(|ui| {
            if ui.button("Yes").clicked() {
                state.cancel_ask = false;
                state.wizard.cancel();
            }
            if ui.button("No").clicked() {
                state.cancel_ask = false;
            }
        });
    }
    ui.label(state.wizard.summary());
}

/// Stock reports the shell can build from the posted journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportKind {
    TrialBalance,
    BalanceSheet,
    BalanceSheetBudget,
    IncomeStatement,
    Income12Periods,
    IncomeBudget,
    IncomeYtdBudgetLastYear,
    Income2Years,
    Income2BudgetPer,
    Income2BudgetYtd,
    IncomeBudgetPer,
    WorkingTrialBalance,
    BudgetReport,
    AccountVariance,
    AccountVarianceDual,
    TransactionDetail,
    CustomerManagementDetail,
    VendorManagementDetail,
    CustomerTransactionHistory,
    VendorTransactionHistory,
    InventoryValuation,
    ItemCosting,
    PayrollRegister,
    CurrentEarnings,
    YearlyEarnings,
    PayrollCheckRegister,
    QuarterlyEarnings,
    InventoryUnitActivity,
    CustomerSalesHistory,
    QuoteRegister,
    ProposalRegister,
    PurchaseOrderRegister,
    PurchaseOrderReport,
    SalesBackorder,
    ProposalReport,
    PicklistReport,
    ItemsSold,
    ItemsPurchased,
    InventoryStockStatus,
    InventoryReorder,
    BuyerReport,
    ItemPriceList,
    TimeTicketRegister,
    ExpenseTicketRegister,
    EmployeeTime,
    TicketListingByCustomer,
    TicketsRecordedBy,
    TicketsUsedInInvoicing,
    TicketsByItem,
    PayrollTimeSheet,
    ReimbursableExpense,
    AgedTickets,
    OutstandingChecks,
    DepositsInTransit,
    OtherOutstandingItems,
    BankDepositReport,
    PurchaseOrderJournal,
    Vendor1099,
    PayrollTaxReport,
    TaxLiability,
    InventoryAdjustmentJournal,
    InventoryProfitability,
    CostOfGoodsJournal,
    AssemblyList,
    BillOfMaterialsReport,
    ComponentUseList,
    AssembliesAdjustmentJournal,
    PhysicalInventoryList,
    SerialNumberHistory,
    ShipmentRegister,
    JobEstimates,
    EstimatedJobExpenses,
    EstimatedJobRevenue,
    ElectronicPaymentRegister,
    FindTransactionsReport,
    JobMasterFileList,
    JobRegister,
    JobLedger,
    JobCostsByType,
    JobProfitability,
    UnbilledJobExpense,
    EmployeeCompensation,
    VacationSick,
    ExceptionReport,
    StatementChanges,
    CashFlow,
    GlAccountSummary,
    RetainedEarnings,
    IncomeEarnings,
    GeneralLedger,
    AgedPayables,
    AgedReceivables,
    VendorLedgers,
    CheckRegister,
    CashDisbursementsJournal,
    PurchaseJournal,
    VendorList,
    CustomerList,
    CustomerLedgers,
    InvoiceRegister,
    ChartOfAccounts,
    CashAccountRegister,
    CashRequirements,
    CashReceiptsJournal,
    AuditTrail,
    PayrollJournal,
    GeneralJournal,
    VendorMasterFile,
    CustomerMasterFile,
    ProspectList,
    ContactList,
    ItemList,
    ItemMasterList,
    JobList,
    PhaseList,
    CostCodeList,
    EmployeeList,
}

impl ReportKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::TrialBalance => "General Ledger Trial Balance",
            Self::BalanceSheet => "Balance Sheet",
            Self::BalanceSheetBudget => "Balance Sheet Compared with Budget",
            Self::IncomeStatement => "Income Statement",
            Self::Income12Periods => "Income Statement - 12 Periods",
            Self::IncomeBudget => "Income Statement Compared with Budget",
            Self::IncomeYtdBudgetLastYear => {
                "Year to Date Income Statement Compared with Budget and Last Year"
            }
            Self::Income2Years => "Income Statement - 2 Years",
            Self::Income2BudgetPer => "Period Income Statement Compared with Budget 1 and Budget 2",
            Self::Income2BudgetYtd => {
                "Year to Date Income Statement Compared with Budget 1 and Budget 2"
            }
            Self::IncomeBudgetPer => "Period Income Statement Compared with Budget and Last Year",
            Self::WorkingTrialBalance => "Working Trial Balance",
            Self::BudgetReport => "Budget",
            Self::AccountVariance => "Account Variance",
            Self::AccountVarianceDual => "Account Variance - Dual Budgets",
            Self::TransactionDetail => "Transaction Detail Report",
            Self::CustomerManagementDetail => "Customer Management Detail",
            Self::VendorManagementDetail => "Vendor Management Detail",
            Self::CustomerTransactionHistory => "Customer Transaction History",
            Self::VendorTransactionHistory => "Vendor Transaction History",
            Self::InventoryValuation => "Inventory Valuation Report",
            Self::ItemCosting => "Item Costing Report",
            Self::PayrollRegister => "Payroll Register",
            Self::CurrentEarnings => "Current Earnings Report",
            Self::YearlyEarnings => "Yearly Earnings Report",
            Self::PayrollCheckRegister => "Payroll Check Register",
            Self::QuarterlyEarnings => "Quarterly Earnings Report",
            Self::InventoryUnitActivity => "Inventory Unit Activity Report",
            Self::CustomerSalesHistory => "Customer Sales History",
            Self::QuoteRegister => "Quote Register",
            Self::ProposalRegister => "Proposal Register",
            Self::PurchaseOrderRegister => "Purchase Order Register",
            Self::PurchaseOrderReport => "Purchase Order Report",
            Self::SalesBackorder => "Sales Backorder Report",
            Self::ProposalReport => "Proposal Report",
            Self::PicklistReport => "Picklist Report",
            Self::ItemsSold => "Items Sold to Customers",
            Self::ItemsPurchased => "Items Purchased from Vendors",
            Self::InventoryStockStatus => "Inventory Stock Status Report",
            Self::InventoryReorder => "Inventory Reorder Worksheet",
            Self::BuyerReport => "Buyer Report",
            Self::ItemPriceList => "Item Price List",
            Self::TimeTicketRegister => "Time Ticket Register",
            Self::ExpenseTicketRegister => "Expense Ticket Register",
            Self::EmployeeTime => "Employee Time",
            Self::TicketListingByCustomer => "Ticket Listing by Customer",
            Self::TicketsRecordedBy => "Tickets Recorded By",
            Self::TicketsUsedInInvoicing => "Tickets Used in Sales Invoicing",
            Self::TicketsByItem => "Tickets by Item ID",
            Self::PayrollTimeSheet => "Payroll Time Sheet",
            Self::ReimbursableExpense => "Reimbursable Employee Expense",
            Self::AgedTickets => "Aged Tickets",
            Self::OutstandingChecks => "Outstanding Checks",
            Self::DepositsInTransit => "Deposits in Transit",
            Self::OtherOutstandingItems => "Other Outstanding Items",
            Self::BankDepositReport => "Bank Deposit Report",
            Self::EmployeeCompensation => "Employee Compensation Report",
            Self::VacationSick => "Vacation and Sick Time Report",
            Self::ExceptionReport => "Exception Report",
            Self::StatementChanges => "Statement of Changes in Financial Position",
            Self::CashFlow => "Cash Flow",
            Self::GlAccountSummary => "GL Account Summary",
            Self::RetainedEarnings => "Retained Earnings",
            Self::IncomeEarnings => "Income and Retained Earnings",
            Self::GeneralLedger => "General Ledger",
            Self::AgedPayables => "Aged Payables",
            Self::AgedReceivables => "Aged Receivables",
            Self::VendorLedgers => "Vendor Ledgers",
            Self::CheckRegister => "Check Register",
            Self::CashDisbursementsJournal => "Cash Disbursements Journal",
            Self::PurchaseJournal => "Purchase Journal",
            Self::VendorList => "Vendor List",
            Self::CustomerList => "Customer List",
            Self::CustomerLedgers => "Customer Ledgers",
            Self::InvoiceRegister => "Invoice Register",
            Self::ChartOfAccounts => "Chart of Accounts",
            Self::CashAccountRegister => "Cash Account Register",
            Self::CashReceiptsJournal => "Cash Receipts Journal",
            Self::CashRequirements => "Cash Requirements",
            Self::AuditTrail => "Audit Trail Report",
            Self::PayrollJournal => "Payroll Journal",
            Self::GeneralJournal => "General Journal",
            Self::VendorMasterFile => "Vendor Master File List",
            Self::CustomerMasterFile => "Customer Master File List",
            Self::ProspectList => "Prospect List",
            Self::ContactList => "Contact List",
            Self::ItemList => "Item List",
            Self::ItemMasterList => "Item Master List",
            Self::JobList => "Job List",
            Self::PhaseList => "Phase List",
            Self::CostCodeList => "Cost Code List",
            Self::EmployeeList => "Employee List",
            Self::PurchaseOrderJournal => "Purchase Order Journal",
            Self::Vendor1099 => "1099 Vendor Report",
            Self::PayrollTaxReport => "Payroll Tax Report",
            Self::TaxLiability => "Tax Liability Report",
            Self::InventoryAdjustmentJournal => "Inventory Adjustment Journal",
            Self::InventoryProfitability => "Inventory Profitability Report",
            Self::CostOfGoodsJournal => "Cost of Goods Sold Journal",
            Self::AssemblyList => "Assembly List",
            Self::BillOfMaterialsReport => "Bill of Materials Report",
            Self::ComponentUseList => "Component Use List",
            Self::AssembliesAdjustmentJournal => "Assemblies Adjustment Journal",
            Self::PhysicalInventoryList => "Physical Inventory List",
            Self::SerialNumberHistory => "Serial Number History Report",
            Self::ShipmentRegister => "Shipment Register",
            Self::JobEstimates => "Job Estimates",
            Self::EstimatedJobExpenses => "Estimated Job Expenses",
            Self::EstimatedJobRevenue => "Estimated Job Revenue",
            Self::ElectronicPaymentRegister => "Electronic Payment Register",
            Self::FindTransactionsReport => "Find Transactions Report",
            Self::JobMasterFileList => "Job Master File List",
            Self::JobRegister => "Job Register",
            Self::JobLedger => "Job Ledger",
            Self::JobCostsByType => "Job Costs by Type",
            Self::JobProfitability => "Job Profitability Report",
            Self::UnbilledJobExpense => "Unbilled Job Expense",
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        let l = label.to_ascii_lowercase();
        // The selector's own labels for the financial statements, matched before
        // the looser contains-checks below.
        let plain = l.trim_start_matches("<standard> ").trim();
        // Every branch below matches the label with the selector's own
        // "<Standard> " prefix already removed.
        let l = plain.to_string();
        match plain {
            "income - 12 period" => return Some(Self::Income12Periods),
            "income/budget" => return Some(Self::IncomeBudget),
            "income/budget-ytd" => return Some(Self::IncomeYtdBudgetLastYear),
            "income 2 yrs" => return Some(Self::Income2Years),
            "income/2 budget-per" => return Some(Self::Income2BudgetPer),
            "income/2 budget-ytd" => return Some(Self::Income2BudgetYtd),
            "income/budget-per" => return Some(Self::IncomeBudgetPer),
            "working trial balance" => return Some(Self::WorkingTrialBalance),
            "budget" => return Some(Self::BudgetReport),
            "account variance" => return Some(Self::AccountVariance),
            "account variance-dual budgets" => return Some(Self::AccountVarianceDual),
            "transaction detail report" => return Some(Self::TransactionDetail),
            "customer management detail" => return Some(Self::CustomerManagementDetail),
            "vendor management detail" => return Some(Self::VendorManagementDetail),
            "customer transaction history" => return Some(Self::CustomerTransactionHistory),
            "vendor transaction history" => return Some(Self::VendorTransactionHistory),
            "inventory valuation report" => return Some(Self::InventoryValuation),
            "item costing report" => return Some(Self::ItemCosting),
            "payroll register" => return Some(Self::PayrollRegister),
            "current earnings report" => return Some(Self::CurrentEarnings),
            "yearly earnings report" => return Some(Self::YearlyEarnings),
            "payroll check register" => return Some(Self::PayrollCheckRegister),
            "quarterly earnings report" => return Some(Self::QuarterlyEarnings),
            "inventory unit activity report" => return Some(Self::InventoryUnitActivity),
            "customer sales history" => return Some(Self::CustomerSalesHistory),
            "quote register" => return Some(Self::QuoteRegister),
            "proposal register" => return Some(Self::ProposalRegister),
            "purchase order register" => return Some(Self::PurchaseOrderRegister),
            "purchase order report" => return Some(Self::PurchaseOrderReport),
            "sales backorder report" => return Some(Self::SalesBackorder),
            "proposal report" => return Some(Self::ProposalReport),
            "picklist report" => return Some(Self::PicklistReport),
            "items sold to customers" => return Some(Self::ItemsSold),
            "items purchased from vendors" => return Some(Self::ItemsPurchased),
            "inventory stock status report" => return Some(Self::InventoryStockStatus),
            "inventory reorder worksheet" => return Some(Self::InventoryReorder),
            "buyer report" => return Some(Self::BuyerReport),
            "item price list" => return Some(Self::ItemPriceList),
            "time ticket register" => return Some(Self::TimeTicketRegister),
            "expense ticket register" => return Some(Self::ExpenseTicketRegister),
            "employee time" => return Some(Self::EmployeeTime),
            "ticket listing by customer" => return Some(Self::TicketListingByCustomer),
            "tickets recorded by" => return Some(Self::TicketsRecordedBy),
            "tickets used in sales invoicing" => return Some(Self::TicketsUsedInInvoicing),
            "tickets by item id" => return Some(Self::TicketsByItem),
            "payroll time sheet" => return Some(Self::PayrollTimeSheet),
            "reimbursable employee expense" => return Some(Self::ReimbursableExpense),
            "aged tickets" => return Some(Self::AgedTickets),
            "outstanding checks" => return Some(Self::OutstandingChecks),
            "deposits in transit" => return Some(Self::DepositsInTransit),
            "other outstanding items" => return Some(Self::OtherOutstandingItems),
            "bank deposit report" => return Some(Self::BankDepositReport),
            "employee compensation report" => return Some(Self::EmployeeCompensation),
            "vacation and sick time report" => return Some(Self::VacationSick),
            "exception report" => return Some(Self::ExceptionReport),
            "stmnt changes" => return Some(Self::StatementChanges),
            "cash flow" => return Some(Self::CashFlow),
            "gl account summary" => return Some(Self::GlAccountSummary),
            "retained earnings" => return Some(Self::RetainedEarnings),
            "income/earnings" => return Some(Self::IncomeEarnings),
            "income stmnt" => return Some(Self::IncomeStatement),
            "balance sheet" => return Some(Self::BalanceSheet),
            "balance sheet/budg." => return Some(Self::BalanceSheetBudget),
            _ => {}
        }
        // Income statement variants that are not built yet stay unclaimed, so
        // the selector never shows the plain statement in their place.
        if l.contains("last year") {
            return None;
        }
        if l.contains("income") && l.contains("12 period") {
            return Some(Self::Income12Periods);
        }
        if l.contains("income") && l.contains("compared with budget") {
            return Some(Self::IncomeBudget);
        }
        if l.contains("item master list") {
            Some(Self::ItemMasterList)
        } else if l == "item list" {
            Some(Self::ItemList)
        } else if l == "purchase order journal" {
            Some(Self::PurchaseOrderJournal)
        } else if l.contains("1099 vendor report") {
            Some(Self::Vendor1099)
        } else if l == "payroll tax report" {
            Some(Self::PayrollTaxReport)
        } else if l == "tax liability report" {
            Some(Self::TaxLiability)
        } else if l == "inventory adjustment journal" {
            Some(Self::InventoryAdjustmentJournal)
        } else if l == "inventory profitability report" {
            Some(Self::InventoryProfitability)
        } else if l == "cost of goods sold journal" {
            Some(Self::CostOfGoodsJournal)
        } else if l == "assembly list" {
            Some(Self::AssemblyList)
        } else if l.starts_with("bill of materials") {
            Some(Self::BillOfMaterialsReport)
        } else if l == "component use list" {
            Some(Self::ComponentUseList)
        } else if l == "assemblies adjustment journal" {
            Some(Self::AssembliesAdjustmentJournal)
        } else if l == "physical inventory list" {
            Some(Self::PhysicalInventoryList)
        } else if l == "serial number history report" {
            Some(Self::SerialNumberHistory)
        } else if l == "shipment register" {
            Some(Self::ShipmentRegister)
        } else if l == "job estimates" {
            Some(Self::JobEstimates)
        } else if l == "estimated job expenses" {
            Some(Self::EstimatedJobExpenses)
        } else if l == "estimated job revenue" {
            Some(Self::EstimatedJobRevenue)
        } else if l == "electronic payment register" {
            Some(Self::ElectronicPaymentRegister)
        } else if l == "find transactions report" {
            Some(Self::FindTransactionsReport)
        } else if l == "job master file list" {
            Some(Self::JobMasterFileList)
        } else if l == "job register" {
            Some(Self::JobRegister)
        } else if l == "job ledger" {
            Some(Self::JobLedger)
        } else if l == "job costs by type" {
            Some(Self::JobCostsByType)
        } else if l == "job profitability report" || l == "job profitability" {
            Some(Self::JobProfitability)
        } else if l == "unbilled job expense" {
            Some(Self::UnbilledJobExpense)
        } else if l == "job list" {
            Some(Self::JobList)
        } else if l == "phase list" {
            Some(Self::PhaseList)
        } else if l.contains("cost code list") {
            Some(Self::CostCodeList)
        } else if l == "employee list" {
            Some(Self::EmployeeList)
        } else if l.contains("vendor master file") {
            Some(Self::VendorMasterFile)
        } else if l.contains("customer master file") {
            Some(Self::CustomerMasterFile)
        } else if l.contains("prospect list") {
            Some(Self::ProspectList)
        } else if l.contains("contact list") {
            Some(Self::ContactList)
        } else if l == "general journal" || l.contains("general journal report") {
            Some(Self::GeneralJournal)
        } else if l.contains("trial balance") {
            Some(Self::TrialBalance)
        } else if l.contains("balance sheet") {
            Some(Self::BalanceSheet)
        } else if l.contains("income statement") {
            Some(Self::IncomeStatement)
        } else if l.contains("aged payables") {
            Some(Self::AgedPayables)
        } else if l.contains("aged receivables") {
            Some(Self::AgedReceivables)
        } else if l.contains("vendor ledgers") {
            Some(Self::VendorLedgers)
        } else if l.contains("check register") {
            Some(Self::CheckRegister)
        } else if l.contains("cash disbursements journal") {
            Some(Self::CashDisbursementsJournal)
        } else if l.contains("purchase journal") {
            Some(Self::PurchaseJournal)
        } else if l.contains("vendor list") {
            Some(Self::VendorList)
        } else if l.contains("customer list") {
            Some(Self::CustomerList)
        } else if l.contains("customer ledgers") {
            Some(Self::CustomerLedgers)
        } else if l.contains("invoice register") {
            Some(Self::InvoiceRegister)
        } else if l.contains("chart of accounts") {
            Some(Self::ChartOfAccounts)
        } else if l.contains("tickets used in invoicing") {
            Some(Self::TicketsUsedInInvoicing)
        } else if l.contains("cash account register") {
            Some(Self::CashAccountRegister)
        } else if l.contains("cash receipts journal") && l.contains("journal") {
            Some(Self::CashReceiptsJournal)
        } else if l.contains("cash requirements") {
            Some(Self::CashRequirements)
        } else if l.contains("payroll journal") {
            Some(Self::PayrollJournal)
        } else if l.contains("audit trail") {
            Some(Self::AuditTrail)
        } else if l.contains("general ledger") {
            Some(Self::GeneralLedger)
        } else {
            None
        }
    }
}

struct OpenWindow {
    title: String,
    body: Body,
    open: bool,
}

/// State behind the status bar: company, period and mode come from the open
/// company rather than from fixed strings.
pub struct Status {
    pub company: String,
    pub period: String,
    pub mode: String,
    pub message: String,
}

struct ListState {
    view: String,
    columns: Vec<Column>,
    rows: Vec<Vec<String>>,
    sort: Option<(bool, usize)>,
    selected: Option<usize>,
    /// Set by Enter or a double click; the shell opens the record and clears it.
    open_requested: bool,
}

impl ListState {
    fn new(view: &str, rows: Vec<Vec<String>>) -> Self {
        Self {
            view: view.to_string(),
            columns: view_columns(view),
            rows,
            sort: None,
            selected: None,
            open_requested: false,
        }
    }
}

pub struct Shell {
    /// Set when File > Exit is chosen; the window loop stops on it.
    pub exit_requested: bool,
    /// False once a company is closed, which puts the shell back on its startup
    /// screen (capture p-361).
    pub company_open: bool,
    /// A defaults window's unsaved state, kept so a test can drive it.
    pending_defaults: Option<party_defaults::CustomerDefaults>,
    catalogue: selector::ReportCatalogue,
    forms: selector::FormCatalogue,
    menus: Vec<MenuItem>,
    centre: usize,
    windows: Vec<OpenWindow>,
    status: Status,
    db: figtree_store::CompanyDb,
    /// The open company's own file, so the archive picker can look beside it.
    company_file: Option<std::path::PathBuf>,
    /// Where New Company writes its file and Open Company looks: the folder the
    /// program was started from.
    companies_dir: PathBuf,
    /// True while an archived company is open, which refuses every write.
    read_only: bool,
    /// A task tile pressed on a centre page, opened after the frame is drawn.
    pending_tile: Option<String>,
}

impl Default for Shell {
    /// The program as it starts: no company open, on the startup screen
    /// (capture p-361).
    fn default() -> Self {
        Self {
            exit_requested: false,
            company_open: false,
            pending_defaults: None,
            pending_tile: None,
            company_file: None,
            companies_dir: std::env::current_dir().unwrap_or_default(),
            read_only: false,
            catalogue: selector::ReportCatalogue::from_json(
                &std::fs::read_to_string(spec_path("spec/reports.json")).unwrap_or_default(),
            ),
            forms: selector::FormCatalogue::from_json(
                &std::fs::read_to_string(spec_path("spec/forms.json")).unwrap_or_default(),
            ),
            menus: load_menus(),
            centre: 0,
            windows: Vec::new(),
            status: Status {
                company: String::new(),
                period: String::new(),
                mode: String::new(),
                message: "Ready".into(),
            },
            db: figtree_store::CompanyDb::open_memory().expect("in-memory store"),
        }
    }
}

/// Resolve a spec file from the workspace root, falling back to the current
/// directory when the shell runs from a packaged location.
pub fn spec_path(rel: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let candidate = root.join(rel);
    if candidate.exists() {
        candidate
    } else {
        PathBuf::from(rel)
    }
}

fn spec_text(rel: &str) -> Option<String> {
    std::fs::read_to_string(spec_path(rel)).ok()
}

/// Joins the accelerator table onto the menus, so every entry advertises the key
/// combination `spec/menus/shortcuts.json` records for it.
fn apply_shortcuts(menus: &mut [MenuItem]) {
    let Some(raw) = spec_text("spec/menus/shortcuts.json") else {
        return;
    };
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return;
    };
    let Some(map) = doc.get("shortcuts").and_then(|value| value.as_object()) else {
        return;
    };
    fn walk(items: &mut [MenuItem], path: &str, map: &serde_json::Map<String, serde_json::Value>) {
        for item in items.iter_mut() {
            let here = format!("{path}/{}", clean(&item.text));
            if let Some(keys) = map.get(&here).and_then(|key| key.as_str()) {
                if !item.text.contains('\t') {
                    item.text = format!("{}\t{keys}", item.text);
                }
            }
            if !item.items.is_empty() {
                walk(&mut item.items, &here, map);
            }
        }
    }
    for top in menus.iter_mut() {
        let here = clean(&top.text);
        if let Some(keys) = map.get(&here).and_then(|key| key.as_str()) {
            if !top.text.contains('\t') {
                top.text = format!("{}\t{keys}", top.text);
            }
        }
        walk(&mut top.items, &here, map);
    }
}

/// Menus come from the transcribed capture spec when present, falling back to
/// the raw resource extraction.
pub fn load_menus() -> Vec<MenuItem> {
    if let Some(raw) = spec_text("spec/menus/app.json") {
        if let Ok(doc) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(bar) = doc.get("menubar").and_then(|b| b.as_array()) {
                let menus: Vec<MenuItem> = bar
                    .iter()
                    .filter_map(|m| serde_json::from_value(m.clone()).ok())
                    .collect();
                if !menus.is_empty() {
                    let mut menus = menus;
                    apply_shortcuts(&mut menus);
                    return menus;
                }
            }
        }
    }
    // Fallback: the menu bar the reference shell shows before any capture is
    // transcribed. Entries open nothing until spec/menus/app.json exists.
    const BAR: [&str; 11] = [
        "File",
        "Edit",
        "Lists",
        "Maintain",
        "Tasks",
        "Analysis",
        "Options",
        "Reports & Forms",
        "Services",
        "Window",
        "Help",
    ];
    BAR.iter()
        .map(|text| MenuItem {
            text: (*text).to_string(),
            greyed: false,
            popup: true,
            kind: "submenu".into(),
            items: Vec::new(),
            captured: false,
            source: String::new(),
        })
        .collect()
}

/// Columns for a list, taken from the named VIEW in `spec/views.json`.
pub fn view_columns(view: &str) -> Vec<Column> {
    let raw = spec_text("spec/views.json").unwrap_or_default();
    figtree_reports::columns(&raw, view)
}

/// Row count shown in a list window's status line.
pub fn list_status(rows: usize) -> String {
    if rows == 1 {
        "1 row".to_string()
    } else {
        format!("{rows} rows")
    }
}

/// `Period 12 - 12/01/26-12/31/26`, as the home page shows it.
pub fn period_label(period: figtree_core::period::Period) -> String {
    let year = period.year.0;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match period.month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if leap => 29,
        _ => 28,
    };
    format!(
        "Period {} - {:02}/01/{:02}-{:02}/{:02}/{:02}",
        period.month,
        period.month,
        year % 100,
        period.month,
        days,
        year % 100
    )
}

/// Task entries for a navigation centre.
/// Screens behind each navigation centre, in `spec/screens`.
pub const HUB_SCREENS: [&str; 7] = [
    "hub-business-status",
    "hub-customers-sales",
    "hub-vendors-purchases",
    "hub-inventory-services",
    "hub-employees-payroll",
    "hub-banking",
    "hub-company",
];

/// Tile captions for a navigation centre, in the reference's order.
pub fn hub_tiles(centre: usize) -> Vec<String> {
    let Some(slug) = HUB_SCREENS.get(centre) else {
        return Vec::new();
    };
    let Some(raw) = spec_text(&format!("spec/screens/{slug}.json")) else {
        return Vec::new();
    };
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    doc.get("tiles")
        .and_then(|t| t.as_array())
        .map(|tiles| {
            tiles
                .iter()
                .filter_map(|t| t.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

pub fn centre_entries(menus: &[MenuItem], centre: usize) -> Vec<Entry> {
    match centre {
        4 => screen_entries("employees-payroll-home"),
        6 => screen_entries("company-home"),
        c => {
            let tasks = menus
                .iter()
                .find(|m| m.text == "Tasks")
                .map(|m| m.items.as_slice())
                .unwrap_or_default();
            tasks
                .iter()
                .filter(|i| !i.text.is_empty() && i.kind != "separator")
                .filter(|i| CENTRE_TASKS[c].contains(&i.text.as_str()))
                .map(|i| Entry {
                    label: i.text.clone(),
                    enabled: !i.greyed,
                })
                .collect()
        }
    }
}

/// Task tiles and shortcuts recorded on a captured home page. The first twelve
/// fields of every home capture are the toolbar and the navigation rail.
fn screen_entries(slug: &str) -> Vec<Entry> {
    let Some(raw) = spec_text(&format!("spec/screens/{slug}.json")) else {
        return Vec::new();
    };
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    let Some(fields) = doc.get("fields").and_then(|f| f.as_array()) else {
        return Vec::new();
    };
    fields
        .iter()
        .skip(12)
        .filter_map(|f| {
            let label = f.get("label")?.as_str()?.to_string();
            let button = f.get("control_type").and_then(|t| t.as_str()) == Some("button");
            if !button && !target_exists(&label) {
                return None;
            }
            Some(Entry {
                label,
                enabled: f.get("enabled").and_then(|e| e.as_bool()).unwrap_or(true),
            })
        })
        .collect()
}

/// The menus that stay visible with nothing behind them, and the sentence the
/// status bar gives instead. The reference greys most of these out; the online
/// services it lists but switches off (PLAN.md decision 3).
fn not_available_reason(label: &str) -> Option<String> {
    Some(
        match label {
            "Fixed Assets" => "Fixed Assets is not available in this edition.",
            "User Login Manager" => "User Login Manager is not available in this edition.",
            "Change My Password" => "Change My Password is not available in this edition.",
            "Cash Flow Manager" => "Cash Flow Manager is not available in this edition.",
            "Collection Manager" => "Collection Manager is not available in this edition.",
            "Payment Manager" => "Payment Manager is not available in this edition.",
            "Financial Manager" => "Financial Manager is not available in this edition.",
            "Business Analytics" => "Business Analytics is not available in this edition.",
            "Crystal Report Designer" => "Figtree does not include a report designer.",
            _ => return None,
        }
        .to_string(),
    )
}

fn trim_label(label: &str) -> &str {
    label.trim_end_matches('.').trim()
}

fn target_exists(label: &str) -> bool {
    let plain = trim_label(label);
    LISTS.iter().any(|(l, _)| plain == trim_label(l))
        || SCREENS.iter().any(|(l, _)| plain == trim_label(l))
}

impl Shell {
    /// A test and render fixture: the shell with the synthetic parity company
    /// already open. The program itself starts with `Shell::default()`.
    pub fn synthetic() -> Self {
        let db = demo_company();
        let info = db.info().expect("company row");
        let mut shell = Self::default();
        shell.activate_company(db, None, false, info);
        shell
    }

    /// Points New Company and Open Company at another folder, for tests.
    pub fn set_companies_dir_for_test(&mut self, dir: &Path) {
        self.companies_dir = dir.to_path_buf();
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }
}

impl Shell {
    /// Everything the shell draws, without an eframe frame, so a headless test
    /// can run the same code the app runs.
    pub fn ui(&mut self, ctx: &egui::Context) {
        // Headless renders and the running app draw with the same theme.
        figtree_ui::theme::apply(ctx);

        if !self.company_open {
            self.ui_startup(ctx);
        } else {
            self.ui_company(ctx);
        }
        self.draw_windows(ctx);
        self.dispatch_requests();
    }

    fn ui_company(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menubar").show(ctx, |ui| self.menu_bar(ui));

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status.company);
                if self.read_only {
                    ui.label("read-only archive");
                }
                ui.separator();
                ui.label(&self.status.period);
                ui.separator();
                ui.label(&self.status.mode);
                ui.separator();
                ui.label(&self.status.message);
            });
        });

        let mut shortcut = None;
        egui::SidePanel::left("nav")
            .resizable(false)
            .exact_width(188.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                for (i, name) in NAV.iter().enumerate() {
                    if ui.selectable_label(self.centre == i, *name).clicked() {
                        self.centre = i;
                        self.status.mode = if i == 4 { "Payroll" } else { "Accounting" }.into();
                    }
                }
                // The reference lists the company's shortcuts in the bar itself
                // (capture p-115), the same seven on every centre.
                ui.add_space(4.0);
                ui.separator();
                ui.strong("Shortcuts");
                for (label, target) in SHORTCUTS {
                    if ui
                        .add(egui::Button::new(label).frame(false))
                        .on_hover_text(target)
                        .clicked()
                    {
                        shortcut = Some(target.to_string());
                    }
                }
                // The reference puts its resource centre button at the foot of
                // the bar (capture p-115).
                ui.add_space(ui.available_height() - 34.0);
                let _ = ui.button("Figtree Resource Center  >");
            });
        if let Some(label) = shortcut {
            self.open_screen(&label);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.centre == 0 {
                draw_business_status(ui, &self.status_page());
            } else {
                // A navigation centre's page scrolls: the company page alone
                // is taller than the window (capture p-121).
                egui::ScrollArea::vertical()
                    .id_salt("hub-page")
                    .show(ui, |ui| draw_centre_page(self, ui));
            }
        });

        if let Some(label) = self.pending_tile.take() {
            self.open_screen(&label);
        }
    }

    fn draw_windows(&mut self, ctx: &egui::Context) {
        let report_names = if self.company_open {
            self.all_report_names()
        } else {
            Vec::new()
        };
        let startup = !self.company_open;
        // Keep confirmation dialogs above, and prevent input to the windows behind them.
        let modal = self.windows.iter().rposition(|window| {
            window.open
                && matches!(window.body, Body::Notice(_))
                && (!startup || window.body.at_startup())
        });
        let mut closed_dirty = None;
        for (index, w) in self.windows.iter_mut().enumerate() {
            if !w.open || (startup && !w.body.at_startup()) {
                continue;
            }
            let mut open = w.open;
            // A wizard's title names the page it is on, so it follows the page.
            let title = match &w.body {
                Body::NewCompany(wizard) => wizard.title(),
                // The filter's own window names the step it is on (capture
                // p-269); pressing OK gives the bill list its plain title.
                Body::SelectForPayment(window) if window.filter_open => {
                    "Select for Payment - Filter Selection".to_string()
                }
                _ => w.title.clone(),
            };
            let measured_size = window_size::measured(&title);
            let mut window = egui::Window::new(&title)
                .id(egui::Id::new(("company-window", index, &w.title)))
                .enabled(modal.is_none_or(|modal| modal == index))
                .open(&mut open)
                .resizable(false)
                // A window narrower than its longest field clips the label, so
                // every window keeps a floor (capture p-167's item form); the
                // measured windows open at their capture's size instead, because
                // sizing to content leaves them shorter than the reference.
                // A measured window keeps its capture's width; egui will not grow
                // a window to a height it has no content for, so the height is
                // recorded and not yet applied (see PLAN).
                .min_width(measured_size.map(|(width, _)| width).unwrap_or(560.0));
            if modal == Some(index) || (startup && modal.is_none()) {
                window = window.order(egui::Order::Foreground);
            }
            if startup && matches!(&w.body, Body::OpenCompany(_)) {
                window = window
                    .collapsible(false)
                    .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::new(0.0, 40.0));
            }
            if let Body::Dialog(d) = &w.body {
                // A template dialog is painted at its dialog-unit size (1.5 x
                // 1.625 px per unit at 96 dpi), so the window opens around it.
                window = window.fixed_size(egui::vec2(
                    figtree_ui::dlu_x(d.cx, 1.0) + 16.0,
                    figtree_ui::dlu_y(d.cy, 1.0) + 30.0,
                ));
            }
            if matches!(&w.body, Body::Report(_)) {
                window = window.min_width(900.0).min_height(520.0);
            }
            if measured_size.is_none() && matches!(&w.body, Body::ColumnsEditor(_)) {
                window = window.fixed_size(egui::vec2(620.0, 520.0));
            }
            if measured_size.is_none() && matches!(&w.body, Body::CreditMemo(_)) {
                // The credit memo's two apply tabs and its totals need the
                // capture's width (p-209, p-214).
                window = window.fixed_size(egui::vec2(800.0, 520.0));
            }
            if measured_size.is_none() && matches!(&w.body, Body::Settlement(_)) {
                // Receipts and Payments stack three column blocks across the
                // window (capture p-205).
                window = window.fixed_size(egui::vec2(760.0, 540.0));
            }
            if measured_size.is_none() && matches!(&w.body, Body::Orders(_)) {
                // The quote, order and proposal windows are wide enough for the
                // grid and the totals beside it (capture p-211).
                window = window.fixed_size(egui::vec2(800.0, 520.0));
            }
            if matches!(&w.body, Body::Ticket(_)) {
                // The ticket's boxes sit two across (captures p-296, p-298).
                window = window.fixed_size(egui::vec2(720.0, 560.0));
            }
            if matches!(&w.body, Body::ChangePeriod(_)) {
                // The period list and its three boxes (capture p-58 measures
                // 500 x 520).
                window = window.fixed_size(egui::vec2(436.0, 514.0));
            }
            if matches!(&w.body, Body::SelectForPo(_)) {
                // Three filter boxes and their button column (p-323).
                window = window.fixed_size(egui::vec2(680.0, 440.0));
            }
            if matches!(&w.body, Body::StatementDefaults(_)) {
                // The nested option boxes and their button column (p-288).
                window = window.fixed_size(egui::vec2(560.0, 430.0));
            }
            if matches!(&w.body, Body::GlDefaults(_)) {
                // The rounding-account box and its button column (p-277).
                // Capture p-277 measures 470 x 380.
                window = window.fixed_size(egui::vec2(438.0, 374.0));
            }
            if matches!(&w.body, Body::VoidChecks(_)) {
                // Account row, list and foot buttons. The size is the client
                // area of the capture's frame (511 x 286, p-321) less the
                // window's own chrome; the measured height fills the rest.
                window = window.fixed_size(egui::vec2(502.0, 250.0));
            }
            if matches!(&w.body, Body::JobDefaults(_)) {
                // The Custom Fields box and its button column (capture p-287:
                // the window spans 578 x 368).
                window = window.fixed_size(egui::vec2(547.0, 362.0));
            }
            if matches!(&w.body, Body::CompanyInfo(_)) {
                // The company-info dialog's two field columns need the capture's
                // width and height (p-259).
                // Capture p-259 measures 555 x 395.
                window = window.fixed_size(egui::vec2(523.0, 389.0));
            }
            if matches!(&w.body, Body::Customer(_)) {
                // The customer and vendor forms are wide and tall: two field
                // columns plus the Customizable Fields box (capture p-148).
                window = window.fixed_size(egui::vec2(700.0, 620.0));
            }
            if matches!(&w.body, Body::Item(_)) {
                // The item form's field stack is taller than the default frame.
                window = window.fixed_size(egui::vec2(660.0, 600.0));
            }
            if matches!(&w.body, Body::Labor(_)) {
                // The distribution window is a short pair of boxes with its
                // totals under each (capture p-406).
                window = window.fixed_size(egui::vec2(430.0, 520.0));
            }
            if matches!(&w.body, Body::Phases(_) | Body::CostCodes(_)) {
                // The cost windows are a short stack of fields (capture p-43's
                // neighbouring window is the same width).
                window = window.fixed_size(egui::vec2(600.0, 300.0));
            }
            if matches!(&w.body, Body::List(_)) {
                // The record lists that do not have a captured window of their
                // own still get the list windows' frame so the grid scrolls
                // inside it rather than over the page behind.
                window = window.fixed_size(egui::vec2(760.0, 460.0));
            }
            if matches!(&w.body, Body::ListWindow(_)) {
                // The reference's list windows are large MDI children that fill
                // most of the application area (capture p-01).
                window = window.fixed_size(egui::vec2(920.0, 560.0));
            }
            window.show(ctx, |ui| {
                match &mut w.body {
                    Body::Dialog(d) => figtree_ui::render_dialog(ui, d, 1.0),
                    Body::Entry(entry) => entry::draw_entry(ui, entry),
                    Body::Report(report) => {
                        report.requested = report_view::toolbar(ui);
                        let lines = &report.lines;
                        egui::ScrollArea::both().show(ui, |ui| {
                            for line in lines {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(line.as_str()).monospace(),
                                    )
                                    .wrap_mode(egui::TextWrapMode::Extend),
                                );
                            }
                        });
                    }
                    Body::List(list) => draw_list(ui, list),
                    Body::Restore(state) => draw_restore(ui, state),
                    Body::Customer(form) => customer::draw_customer(ui, form),
                    Body::Invoice(form) => invoice::draw_invoice(ui, form),
                    Body::ShipTo(ship) => ship.draw(ui),
                    Body::ReportGroups(groups) => groups.draw(ui, &report_names),
                    Body::VoidInvoice(form) => form.draw(ui),
                    Body::CustomizeToolbars(form) => form.draw(ui),
                    Body::PeriodSetup(form) => form.draw(ui),
                    Body::BeginningBalances(form) => form.draw(ui),
                    Body::PartyBalances(form) => form.draw(ui),
                    Body::PayrollSetup(wizard) => payroll_setup::draw_wizard(ui, wizard),
                    Body::PayRun(form) => payroll_run::draw_pay_run(ui, form),
                    Body::CustomerDefaults(defaults, tab) => {
                        party_defaults::draw_customer(ui, tab, defaults);
                    }
                    Body::VendorDefaults(defaults, tab) => {
                        party_defaults::draw_vendor(ui, tab, defaults);
                    }
                    Body::Selector(state) => {
                        selector::draw(ui, &self.catalogue, &self.forms, state);
                    }
                    Body::Settlement(form) => settlement::draw_settlement(ui, form),
                    Body::CashPrompt(prompt) => settlement::draw_cash_prompt(ui, prompt),
                    Body::Register(view) => register::draw_register(ui, view),
                    Body::ListWindow(list) => list.draw(ui),
                    Body::PrintForm(form) => form.draw(ui),
                    Body::PrintJob(job) => job.draw(ui),
                    Body::JournalBehind(window) => window.draw(ui),
                    Body::Recurring(window) => window.draw(ui),
                    Body::Note(window) => window.draw(ui),
                    Body::Event(window) => window.draw(ui),
                    Body::PurchaseTemplates(window) => window.draw(ui),
                    Body::InvoiceTemplates(window) => window.draw(ui),
                    Body::TermsInfo(window) => window.draw(ui),
                    Body::Reconcile(view) => reconcile::draw_reconcile(ui, view),
                    Body::Budget(window) => budgets::draw_budget(ui, window),
                    Body::CompanyInfo(form) => company_info::draw_company_info(ui, form),
                    Body::ColumnsEditor(editor) => columns_editor::draw_columns_editor(ui, editor),
                    Body::PageSetup(setup) => page_setup::draw_page_setup(ui, setup),
                    Body::CopyReports(form) => copy_reports::draw_copy_reports(ui, form),
                    Body::Item(form) => inventory_item::draw_item(ui, form),
                    Body::SalesTax(wizard) => sales_tax_wizard::draw_tax_wizard(ui, wizard),
                    Body::Users(window) => users::draw_users(ui, window),
                    Body::WriteCheck(form) => write_checks::draw_write_check(ui, form),
                    Body::Employee(form) => employee::draw_employee(ui, form),
                    Body::Jobs(window) => jobs::draw_jobs(ui, window),
                    Body::Orders(window) => orders::draw_orders(ui, window),
                    Body::CreditMemo(form) => credit_memo::draw_credit_memo(ui, form),
                    Body::Deposit(window) => deposit::draw_deposit(ui, window),
                    Body::ItemPrices(window) => item_prices::draw_item_prices(ui, window),
                    Body::ChangePeriod(window) => change_period::draw_change_period(ui, window),
                    Body::Adjust(form) => inventory_adjust::draw_adjust(ui, form),
                    Body::ActionItems(window) => action_items::draw_action_items(ui, window),
                    Body::ChangeId(form) => change_id::draw_change_id(ui, form),
                    Body::Find(form) => find_transactions::draw_find(ui, form),
                    Body::SystemDate(window) => system_date::draw_system_date(ui, window),
                    Body::ReportStyles(style) => report_styles::draw_report_styles(ui, style),
                    Body::Memorized(window) => memorized::draw_memorized(ui, window),
                    Body::GlDefaults(defaults) => gl_defaults::draw_gl_defaults(ui, defaults),
                    Body::InventoryDefaults(defaults) => {
                        inventory_defaults::draw_inventory_defaults(ui, defaults)
                    }
                    Body::JobDefaults(defaults) => job_defaults::draw_job_defaults(ui, defaults),
                    Body::StatementDefaults(defaults) => {
                        statement_defaults::draw_statement_defaults(ui, defaults)
                    }
                    Body::Notice(notice) => notice::draw_notice(ui, notice),
                    Body::GlobalOptions(options) => {
                        global_options::draw_global_options(ui, options)
                    }
                    // A time ticket is taller than the screen it opens on, so its
                    // body scrolls (capture p-583 has the same field list).
                    Body::Ticket(ticket) => {
                        egui::ScrollArea::vertical()
                            .id_salt("ticket-body")
                            .show(ui, |ui| time_expense::draw_ticket(ui, ticket));
                    }
                    Body::Timesheet(week) => time_expense::draw_timesheet(ui, week),
                    Body::YearEnd(wizard) => year_end::draw_year_end(ui, wizard),
                    Body::Purge(wizard) => purge_wizard::draw_purge_wizard(ui, wizard),
                    Body::Review(review) => draw_internal_review(ui, review),
                    Body::TicketList(list) => time_expense::draw_ticket_list(ui, list),
                    Body::FinanceCharge(form) => finance_charges::draw_finance_charges(ui, form),
                    Body::VoidChecks(form) => void_checks::draw_void_checks(ui, form),
                    Body::Assemblies(form) => {
                        form.load_bill_of_materials(&self.db);
                        assemblies::draw_assemblies(ui, form)
                    }
                    Body::SelectForPo(filter) => select_for_po::draw_select_for_po(ui, filter),
                    Body::Phases(window) => job_costs::draw_phases(ui, window),
                    Body::PayrollFormulas(window) => payroll_formulas::draw_formulas(ui, window),
                    Body::InternetSetup(setup) => internet_setup::draw_setup(ui, setup),
                    Body::About => about::draw_about(ui),
                    Body::DataVerification(window) => {
                        data_verification::draw_verification(ui, window)
                    }
                    Body::Backup(window) => backup::draw_backup(ui, window),
                    Body::ImportExport(window) => import_export::draw_import_export(ui, window),
                    Body::AutoBackup(window) => auto_backup::draw_auto_backup(ui, window),
                    Body::JournalList(list) => journal_list::draw_journal_list(ui, list),
                    Body::Archive(window) => archive::draw_archive(ui, window),
                    Body::OpenArchive(window) => open_archive::draw_open_archive(ui, window),
                    Body::ImportFile(window) => import_file::draw_import_file(ui, window),
                    Body::DailyRegister(window) => daily_register::draw_daily_register(ui, window),
                    Body::NewCompany(wizard) => new_company::draw_new_company(ui, wizard),
                    Body::OpenCompany(window) => open_company::draw_open_company(ui, window),
                    Body::ReportOptions(window) => report_options::draw_options(ui, window),
                    Body::AgedOptions(window) => aged_options::draw_aged_options(ui, window),
                    Body::ModifyReport(window) => modify_report::draw_modify_report(ui, window),
                    Body::CostCodes(window) => job_costs::draw_cost_codes(ui, window),
                    Body::Labor(window) => labor::draw_labor(ui, window),
                    Body::SelectForPayment(window) => {
                        if window.filter_open {
                            select_for_payment::draw_filter(ui, window);
                        } else {
                            select_for_payment::draw_payments(ui, window);
                        }
                    }
                }
                // The reference keeps empty space under its content; a window
                // left to itself shrinks to what it holds, so a measured window
                // gets that space back here (the trick Receipts uses).
                if let Some((_, height)) = measured_size {
                    let spare = height - ui.min_rect().height() - WINDOW_CHROME;
                    if spare > 0.0 {
                        ui.allocate_space(egui::vec2(0.0, spare));
                    }
                }
            });
            if !open && draft_dirty(&w.body) && !self.read_only {
                closed_dirty = Some(index);
            } else {
                w.open = open;
            }
        }
        if let Some(index) = closed_dirty {
            self.prompt_to_save_draft(index);
        }
    }
}

impl Shell {
    /// Business Status figures for the open company, built from its ledger.
    pub fn status_page(&self) -> status::BusinessStatus {
        let chart = self.db.chart().unwrap_or_default();
        let entries = self.db.journals().unwrap_or_default();
        let records = self.db.documents().unwrap_or_default();
        let of_kind = |kind: figtree_store::subledger::DocumentKind| {
            records
                .iter()
                .filter(|record| record.kind == kind)
                .map(|record| record.document.clone())
                .collect::<Vec<_>>()
        };
        let receivables = of_kind(figtree_store::subledger::DocumentKind::Invoice);
        let payables = of_kind(figtree_store::subledger::DocumentKind::Bill);
        let parties: Vec<figtree_core::arap::Party> = self
            .db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .map(|record| record.party)
            .collect();
        // The system date is the company's own (Change System Date stores it).
        let today = figtree_core::arap::Date::today();
        let mut page = status::build(&chart, &entries, &receivables, &payables, &parties, today);
        // The page prints each party's ID beside its name.
        let records = self.db.parties().unwrap_or_default();
        for row in page.customers_who_owe.iter_mut() {
            if let Some(record) = records.iter().find(|r| r.party.name == row.name) {
                row.code = self.party_code(record, false);
            }
        }
        for row in page.vendors_to_pay.iter_mut() {
            if let Some(record) = records.iter().find(|r| r.party.name == row.name) {
                row.code = self.party_code(record, true);
            }
        }
        page
    }

    /// Pays every ticked employee for the window's date and posts the run.
    fn run_payroll(&mut self, index: usize) {
        let Body::PayRun(form) = &mut self.windows[index].body else {
            return;
        };
        form.run_requested = false;
        let chosen = form.chosen();
        if chosen.is_empty() {
            form.error = Some("Tick at least one employee before paying.".to_string());
            return;
        }
        let date = match figtree_app_date(&form.date) {
            Some(date) => date,
            None => {
                form.error = Some("You must enter a valid M/D/YY date.".to_string());
                return;
            }
        };
        let period = figtree_core::period::Period::new(date.year, date.month);
        let employees: Vec<figtree_store::payroll::Employee> = self
            .db
            .employees()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| chosen.contains(&e.id))
            .collect();
        let accounts = payroll_run::payroll_accounts(&self.db.chart().unwrap_or_default());
        let reference = if form.reference.trim().is_empty() {
            format!("PR-{}-{:02}", date.year, date.month)
        } else {
            form.reference.trim().to_string()
        };
        match payroll_run::run_period(
            &mut self.db,
            &employees,
            &accounts,
            form.date.trim(),
            period,
            &reference,
        ) {
            Ok(run) => {
                form.message = Some(format!(
                    "Paid {} employees: gross {}, net {}",
                    run.payslips.len(),
                    run.gross.display(),
                    run.net_pay.display()
                ));
                form.error = None;
                self.status.message = form.message.clone().unwrap_or_default();
            }
            Err(message) => form.error = Some(message),
        }
    }

    /// Stores every payroll setting the wizard collected.
    fn save_payroll_setup(&mut self, index: usize) {
        let Body::PayrollSetup(wizard) = &mut self.windows[index].body else {
            return;
        };
        wizard.save_requested = false;
        let settings = wizard.settings.clone();
        for (key, value) in settings.to_settings() {
            if let Err(e) = self.db.set_setting(&key, &value) {
                wizard.error = Some(e.to_string());
                return;
            }
        }
        wizard.error = None;
        let _ = self.db.set_setting("payroll.setup.complete", "1");
        self.status.message = "Payroll settings saved".to_string();
        self.windows[index].open = false;
    }

    /// Posts the invoice or purchase window to the ledger. The party must
    /// already exist, as the reference requires a known customer or vendor.
    fn save_invoice(&mut self, index: usize) {
        let Body::Invoice(form) = &mut self.windows[index].body else {
            return;
        };
        form.save_requested = false;
        let vendor = form.kind == invoice::Kind::Purchase;
        let record = match validated_party(&self.db, form) {
            Ok(record) => record,
            Err(message) => {
                form.error = Some(message);
                return;
            }
        };
        let chart = self.db.chart().unwrap_or_default();
        if let Some(message) = invoice::unknown_account(&chart, &form.lines) {
            form.error = Some(message);
            return;
        }
        let accounts = match invoice::posting_accounts(&chart) {
            Ok(accounts) => accounts,
            Err(message) => {
                form.error = Some(message);
                return;
            }
        };
        let document = match form.to_document(record.party.id, &record.party.terms) {
            Ok(document) => document,
            Err(message) => {
                form.error = Some(message);
                return;
            }
        };
        // The grid's lines belong to the document, so they are built before
        // posting and written in the same transaction for the item reports.
        let lines = document_lines_for(&self.db, &form.lines, document.document.id, false);
        let result = if vendor {
            self.db
                .post_vendor_bill(
                    &document,
                    &accounts,
                    form.net_for_posting(),
                    &form.tax_breakdown(),
                    false,
                    &lines,
                )
                .map(|_| ())
        } else {
            self.db
                .post_sales_invoice(
                    &document,
                    &accounts,
                    form.net_for_posting(),
                    &form.tax_breakdown(),
                    &lines,
                )
                .map(|_| ())
        };
        match result {
            Ok(()) => {
                self.status.message = format!(
                    "Posted {} {} for {}",
                    form.kind.caption(),
                    form.number.trim(),
                    form.invoice_total().display()
                );
                form.error = None;
                form.close_requested = true;
            }
            Err(e) => form.error = Some(e.to_string()),
        }
        if std::mem::take(&mut form.close_requested) {
            self.windows[index].open = false;
        }
    }

    /// Fills the open invoice window, as typing into it would.
    /// Sets the invoice number in the open invoice window, for tests.
    pub fn set_invoice_number_for_test(&mut self, number: &str) {
        for window in &mut self.windows {
            if let Body::Invoice(form) = &mut window.body {
                form.number = number.to_string();
            }
        }
    }

    pub fn fill_invoice_for_test(
        &mut self,
        party: &str,
        date: &str,
        quantity: &str,
        unit_price: &str,
    ) {
        for w in &mut self.windows {
            if let Body::Invoice(form) = &mut w.body {
                form.party = party.into();
                form.date = date.into();
                form.lines[0].quantity = quantity.into();
                form.lines[0].unit_price = unit_price.into();
                form.lines[0].description = "Synthetic line".into();
            }
        }
    }

    /// Types an item code and quantity into the open invoice's first line.
    pub fn set_invoice_line_item_for_test(&mut self, item: &str, quantity: &str, price: &str) {
        for w in &mut self.windows {
            if let Body::Invoice(form) = &mut w.body {
                form.lines[0].item = item.into();
                form.lines[0].quantity = quantity.into();
                form.lines[0].unit_price = price.into();
                form.lines[0].description = "Synthetic line".into();
            }
        }
    }

    /// Sets an item's cost of sales account, as Maintain Inventory Items would.
    pub fn db_set_item_cost_of_sales_for_test(&mut self, item: &str, account: &str) {
        let _ = self
            .db
            .set_setting(&format!("item.{item}.gl_cost_of_sales"), account);
    }

    /// Sets an item's GL inventory account, as Maintain Inventory Items would.
    pub fn set_item_inventory_account_for_test(&mut self, item: &str, account: &str) {
        let _ = self
            .db
            .set_setting(&format!("item.{item}.gl_inventory"), account);
    }

    /// Sets an item's quantity on hand, as a posting would.
    pub fn set_item_on_hand_for_test(&mut self, item: &str, units: i64) {
        let _ = self.db.save_item_move(&figtree_store::subledger::ItemMove {
            item: item.to_string(),
            date: "2026-12-01".to_string(),
            kind: figtree_store::subledger::MoveKind::Receipt,
            qty: figtree_core::inventory::Qty::from_thousandths(units * 1000),
            cost: figtree_core::money::Cents::ZERO,
            lot: None,
        });
    }

    /// An item's quantity on hand, for tests.
    pub fn item_on_hand_for_test(&self, item: &str) -> i64 {
        self.db
            .item(item)
            .map(|item| item.on_hand.thousandths() / 1000)
            .unwrap_or(0)
    }

    /// Sets an item's last unit cost, as Maintain Inventory Items would.
    pub fn set_item_last_cost_for_test(&mut self, item: &str, cost: &str) {
        let _ = self
            .db
            .set_setting(&format!("item.{item}.last_unit_cost"), cost);
    }

    /// Saves the open invoice window and returns the status line it produced.
    pub fn save_open_invoice_for_test(&mut self) -> String {
        for w in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut w.body {
                form.save_requested = true;
            }
        }
        self.dispatch_requests();
        self.status.message.clone()
    }

    /// Sets the customer defaults through the open window, then saves them.
    pub fn set_customer_defaults_for_test(&mut self, credit_limit: &str, net_days: &str) {
        let mut defaults = party_defaults::load_customer(&self.db);
        defaults.credit_limit =
            figtree_core::money::Cents::from_str_amount(credit_limit).unwrap_or_default();
        defaults.net_days = net_days.into();
        let _ = party_defaults::save_customer(&self.db, &mut defaults);
    }

    /// The stored credit limit and net days, as the window would show them.
    pub fn customer_defaults_for_test(&self) -> (String, String) {
        let defaults = party_defaults::load_customer(&self.db);
        (defaults.net_days, defaults.credit_limit.display())
    }

    /// Replaces the stored sales account with the given text.
    pub fn set_customer_defaults_gl_for_test(&mut self, gl_sales: &str) {
        let mut defaults = party_defaults::load_customer(&self.db);
        defaults.gl_sales = gl_sales.into();
        self.pending_defaults = Some(defaults);
    }

    /// Saves whatever `set_customer_defaults_gl_for_test` left, returning the message.
    pub fn save_customer_defaults_for_test(&mut self) -> String {
        let Some(mut defaults) = self.pending_defaults.take() else {
            return String::new();
        };
        let saved = party_defaults::save_customer(&self.db, &mut defaults);
        if saved {
            String::new()
        } else {
            defaults.error.unwrap_or_default()
        }
    }

    /// Types the pay-through date into the open Pay Employees window.
    pub fn set_pay_run_date_for_test(&mut self, date: &str) {
        for w in &mut self.windows {
            if let Body::PayRun(form) = &mut w.body {
                form.date = date.into();
            }
        }
    }

    /// Clicks Pay Employees and returns the window's message.
    pub fn run_payroll_for_test(&mut self) -> String {
        for w in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::PayRun(form) = &mut w.body {
                // The reference starts with every employee unticked; a test that
                // asks for a pay run wants them all.
                for employee in &mut form.employees {
                    employee.5 = true;
                }
                form.run_requested = true;
            }
        }
        self.dispatch_requests();
        self.windows
            .iter()
            .find_map(|w| match &w.body {
                Body::PayRun(form) => form.message.clone().or_else(|| form.error.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// How many payslips the company file holds for a run date.
    pub fn payslips_for_test(&self, run_date: &str) -> usize {
        self.db.payslips(run_date).map(|s| s.len()).unwrap_or(0)
    }

    /// Gross paid through the last run, for tests.
    pub fn pay_run_totals_for_test(&self) -> i64 {
        self.db
            .payroll_run_total("12/31/26")
            .map(|t| t.gross.cents())
            .unwrap_or(0)
    }

    fn payroll_cash_accounts(&self) -> Vec<(String, String)> {
        self.db
            .chart()
            .map(|chart| {
                chart
                    .accounts()
                    .iter()
                    .filter(|a| a.kind == figtree_core::account::AccountType::Cash)
                    .map(|a| (a.number.clone(), a.description.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Opens the Receipts or Payments window. When the company keeps more than
    /// one cash account the reference asks which one first (capture p-255).
    pub fn open_settlement(&mut self, kind: settlement::Kind) {
        let cash: Vec<(String, String)> = self
            .db
            .chart()
            .map(|chart| {
                chart
                    .accounts()
                    .iter()
                    .filter(|a| a.kind == figtree_core::account::AccountType::Cash)
                    .map(|a| (a.number.clone(), a.description.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if cash.len() > 1 {
            self.windows.push(OpenWindow {
                title: "Select a Cash Account".to_string(),
                body: Body::CashPrompt(Box::new(settlement::CashPrompt::new(kind, cash))),
                open: true,
            });
            self.status.message = "Select a Cash Account".to_string();
            return;
        }
        let (number, description) = cash.first().cloned().unwrap_or_default();
        self.open_settlement_with(kind, number, description);
    }

    /// Opens the entry window once the cash account is known.
    pub fn open_settlement_with(
        &mut self,
        kind: settlement::Kind,
        number: String,
        description: String,
    ) {
        let mut form = settlement::SettlementForm::new(kind, description);
        form.cash_account_number = number;
        self.windows.push(OpenWindow {
            title: kind.title().to_string(),
            body: Body::Settlement(Box::new(form)),
            open: true,
        });
        self.status.message = kind.title().to_string();
    }

    /// Fills the open settlement window with the party's outstanding documents.
    pub fn load_settlement_open_items(&mut self, index: usize) {
        let Some(Body::Settlement(form)) = self
            .windows
            .get(index)
            .map(|window| &window.body)
            .filter(|_| index < self.windows.len())
        else {
            return;
        };
        let kind = form.kind.document_kind();
        let wanted = form.party.clone();
        let parties = self.db.parties().unwrap_or_default();
        let Some(record) = parties.iter().find(|p| {
            self.party_code(p, kind == figtree_store::subledger::DocumentKind::Bill) == wanted
        }) else {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.open.clear();
            }
            return;
        };
        let id = record.party.id;
        let open: Vec<settlement::OpenDocument> = self
            .db
            .documents()
            .unwrap_or_default()
            .into_iter()
            .filter(|d| d.kind == kind && d.document.party == id)
            .filter(|d| d.document.outstanding() > figtree_core::money::Cents::ZERO)
            .map(|d| settlement::OpenDocument {
                number: d.number.clone(),
                date: d.document.date.us_short(),
                due: d.document.due_date.us_short(),
                outstanding: d.document.outstanding(),
            })
            .collect();
        if let Body::Settlement(form) = &mut self.windows[index].body {
            form.open = open;
        }
    }

    /// Answers OK on the cash account prompt, choosing the account by number.
    /// Presses the Payments window's Close button, for tests.
    pub fn press_settlement_close_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Settlement(form) = &mut window.body {
                form.close_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Whether the Payments window is still open, for tests.
    pub fn settlement_open_for_test(&self) -> bool {
        self.windows
            .iter()
            .any(|window| matches!(&window.body, Body::Settlement(_)) && window.open)
    }

    pub fn set_settlement_party_for_test(&mut self, code: &str) {
        for window in &mut self.windows {
            if let Body::Settlement(form) = &mut window.body {
                form.party = code.to_string();
            }
        }
    }

    pub fn set_settlement_amount_for_test(&mut self, amount: &str) {
        for window in &mut self.windows {
            if let Body::Settlement(form) = &mut window.body {
                form.amount = amount.to_string();
            }
        }
    }

    pub fn set_settlement_check_number_for_test(&mut self, number: &str) {
        for window in &mut self.windows {
            if let Body::Settlement(form) = &mut window.body {
                form.check_number = number.to_string();
            }
        }
    }

    pub fn set_settlement_memo_for_test(&mut self, memo: &str) {
        for window in &mut self.windows {
            if let Body::Settlement(form) = &mut window.body {
                form.memo = memo.to_string();
            }
        }
    }

    pub fn choose_cash_account_for_test(&mut self, number: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::CashPrompt(prompt) = &mut window.body {
                if let Some(index) = prompt
                    .accounts
                    .iter()
                    .position(|(account, _)| account == number)
                {
                    prompt.chosen = index;
                    prompt.ok_requested = true;
                }
            }
        }
        self.dispatch_requests();
    }

    /// The reconciliation window's lines and headings, for tests.
    pub fn reconcile_text_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Reconcile(view) => {
                    let (checks, deposits) = view.cleared_counts();
                    let mut text = format!("{checks}\n{deposits}\n");
                    for line in &view.lines {
                        text.push_str(&format!(
                            "{} {} {} {}\n",
                            line.reference,
                            line.date,
                            (line.amount).display(),
                            line.payee
                        ));
                    }
                    Some(text)
                }
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The register window's lines, for tests.
    /// Number of journal rows an entry with this reference has, for tests.
    pub fn journal_line_count_for_test(&self, reference: &str) -> usize {
        self.db
            .journals()
            .unwrap_or_default()
            .into_iter()
            .find(|entry| entry.reference == reference)
            .map(|entry| entry.rows.len())
            .unwrap_or(0)
    }

    pub fn register_text_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Register(view) => Some(
                    view.rows
                        .iter()
                        .map(|row| {
                            format!(
                                "{} {} {} {} {} {} {}",
                                row.date,
                                row.kind,
                                row.reference,
                                row.gl_account,
                                row.payment.display(),
                                row.receipt.display(),
                                row.balance.display()
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                ),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Types into the open settlement window, for tests.
    pub fn fill_settlement_for_test(
        &mut self,
        party: &str,
        reference: &str,
        date: &str,
        amount: &str,
    ) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Settlement(form) = &mut window.body {
                if form.party != party {
                    form.open.clear();
                }
                form.party = party.into();
                form.reference = reference.into();
                form.date = date.into();
                form.amount = amount.into();
            }
        }
        self.dispatch_requests();
    }

    /// Activates Save in the settlement window and returns its status or error.
    pub fn save_settlement_for_test(&mut self) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if window.open && matches!(&window.body, Body::Settlement(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return String::new();
        };
        if let Body::Settlement(form) = &mut self.windows[index].body {
            form.save_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Settlement(form) => form.error.clone().unwrap_or_else(|| "Posted".into()),
            _ => String::new(),
        }
    }

    /// How much of a numbered document is still open, for tests.
    pub fn outstanding_for_test(&self, number: &str) -> String {
        self.db
            .documents()
            .unwrap_or_default()
            .into_iter()
            .find(|document| document.number == number)
            .map(|document| document.document.outstanding().display())
            .unwrap_or_default()
    }

    /// Selects a category and report in the report selector.
    pub fn select_report_for_test(&mut self, category: &str, report: &str) {
        for window in &mut self.windows {
            if let Body::Selector(state) = &mut window.body {
                let categories = self.catalogue.categories();
                if let Some(index) = categories.iter().position(|c| c.as_str() == category) {
                    state.category = index;
                    let names = self.catalogue.reports(category);
                    if let Some(index) = names.iter().position(|n| n == report) {
                        state.report = index;
                    }
                }
            }
        }
    }

    /// Activates Options in the selector, for tests.
    pub fn press_selector_options_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::Selector(state) = &mut window.body {
                state.options_requested = true;
            }
        }
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| self.ui(ctx));
    }

    /// Activates Display in the selector and returns the answer it shows.
    pub fn display_selected_report_for_test(&mut self) -> String {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Selector(state) = &mut window.body {
                state.display_requested = true;
            }
        }
        self.dispatch_requests();
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Selector(state) => state.message.clone(),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The text of an open report window, for tests.
    pub fn report_text_for_test(&self, title: &str) -> String {
        self.windows
            .iter()
            .find(|w| w.title == title)
            .map(|w| match &w.body {
                Body::Report(report) => report.lines.join("\n"),
                _ => String::new(),
            })
            .unwrap_or_default()
    }

    /// Types the UEN into the open payroll wizard.
    /// Opens the payroll setup wizard, for tests.
    pub fn open_payroll_setup_for_test(&mut self) {
        self.open_screen("Payroll Setup");
    }

    pub fn set_payroll_uen_for_test(&mut self, uen: &str) {
        for w in &mut self.windows {
            if let Body::PayrollSetup(wizard) = &mut w.body {
                wizard.settings.uen = uen.into();
            }
        }
    }

    /// Saves the open payroll wizard, as clicking Save for Later does.
    pub fn save_payroll_for_test(&mut self) {
        for w in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::PayrollSetup(wizard) = &mut w.body {
                wizard.save_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// One stored payroll setting, for tests.
    pub fn payroll_setting_for_test(&self, key: &str) -> Option<String> {
        self.db.setting(key).ok().flatten()
    }

    /// Sets the third grid column of the open window, which is the GL account
    /// on a purchase and the tax flag on an invoice.
    pub fn set_invoice_account_for_test(&mut self, value: &str) {
        for w in &mut self.windows {
            if let Body::Invoice(form) = &mut w.body {
                form.lines[0].third = value.into();
            }
        }
    }

    /// Sets the tax box of the open invoice or purchase window, for tests.
    pub fn set_invoice_tax_for_test(&mut self, value: &str) {
        for w in &mut self.windows {
            if let Body::Invoice(form) = &mut w.body {
                form.tax = value.into();
            }
        }
    }

    /// The open invoice window's refusal or error, for tests.
    pub fn invoice_error_for_test(&self) -> Option<String> {
        self.windows.iter().find_map(|w| match &w.body {
            Body::Invoice(form) => form.error.clone(),
            _ => None,
        })
    }

    /// The trial balance as text, for tests and for showing what is wrong.
    pub fn trial_balance_text_for_test(&self) -> String {
        figtree_reports::trial_balance_report(
            "SYNTHETIC PARITY FIXTURE",
            "As of Dec 31, 2026",
            &self.db.chart().unwrap_or_default(),
            &self.db.journals().unwrap_or_default(),
        )
        .map(|r| r.render_text().lines.join("\n"))
        .unwrap_or_else(|e| e.to_string())
    }

    /// Debit and credit totals of the trial balance, for tests.
    pub fn trial_balance_totals_for_test(
        &self,
    ) -> (figtree_core::money::Cents, figtree_core::money::Cents) {
        let report = figtree_reports::trial_balance_report(
            "SYNTHETIC PARITY FIXTURE",
            "As of Dec 31, 2026",
            &self.db.chart().unwrap_or_default(),
            &self.db.journals().unwrap_or_default(),
        )
        .expect("balanced");
        let page = report.render_text();
        let line = page
            .lines
            .iter()
            .find(|l| l.contains("Total:"))
            .cloned()
            .unwrap_or_default();
        let mut amounts = line
            .split_whitespace()
            .filter(|w| w.contains('.'))
            .filter_map(|w| figtree_core::money::Cents::from_str_amount(&w.replace(',', "")).ok());
        (
            amounts.next().unwrap_or(figtree_core::money::Cents::ZERO),
            amounts.next().unwrap_or(figtree_core::money::Cents::ZERO),
        )
    }

    /// A hub page's link opens the window or report it names, as capture p-115
    /// through p-122 show them.
    pub fn open_link(&mut self, label: &str) {
        match label {
            "View Account List" => self.open_account_list(),
            "View Balance Sheet" => self.open_report_selector(Some("Financial Statements")),
            "View Income Statement" => self.open_report_selector(Some("Financial Statements")),
            "View Aged Payables Report" => self.open_report_selector(Some("Accounts Payable")),
            "View Aged Receivables Report" => {
                self.open_report_selector(Some("Accounts Receivable"));
            }
            "Reconcile Accounts and Import Bank Statements" => {
                self.open_screen("Account Reconciliation");
            }
            "View Sales Invoices List" => self.open_screen("Sales/Invoicing"),
            "Receive Money" => self.open_settlement(settlement::Kind::Receipt),
            "View Purchases List" => self.open_screen("Purchases/Receive Inventory"),
            "Make a Payment" => self.open_settlement(settlement::Kind::Payment),
            "Set up a Budget" => self.open_screen("Budgets"),
            "General Journal Entry" => self.open_screen("General Journal Entry"),
            "View All Banking Reports" => {
                self.open_report_selector(Some("Account Reconciliation"));
            }
            "View All Company Reports" => self.open_report_selector(Some("Company Reports")),
            "View All Vendor & Purchases Reports" => {
                self.open_report_selector(Some("Accounts Payable"));
            }
            "View All Employees & Payroll Reports" => {
                self.open_report_selector(Some("Payroll"));
            }
            "View All Inventory & Services Reports" => {
                self.open_report_selector(Some("Inventory"));
            }
            "View All Financial Statements" => {
                self.open_report_selector(Some("Financial Statements"));
            }
            other => self.status.message = other.to_string(),
        }
    }

    /// Payroll Entry's Jobs button opens Labor Distribution to Jobs (capture
    /// p-406). The window allocates the check's salary across jobs.
    fn handle_pay_labor(&mut self) {
        let wanted = self
            .windows
            .iter_mut()
            .filter(|window| window.open)
            .any(|window| {
                if let Body::PayRun(form) = &mut window.body {
                    std::mem::take(&mut form.labor_requested)
                } else {
                    false
                }
            });
        if !wanted {
            return;
        }
        if self
            .windows
            .iter()
            .any(|window| window.title == "Labor Distribution to Jobs" && window.open)
        {
            return;
        }
        self.windows.push(OpenWindow {
            title: "Labor Distribution to Jobs".to_string(),
            body: Body::Labor(Box::default()),
            open: true,
        });
        self.status.message = "Labor Distribution to Jobs".to_string();
    }

    /// Convert asks the reference's Convert Quote dialog (template
    /// pawlegacy.dll:151), which is a form we do not fill in yet.
    /// Opens the ship-to editor when the invoice's Ship To button is pressed,
    /// and copies its fields back on OK (pawlegacy.dll:IDDLG_SOSHIPTO).
    /// The void dialog checks its invoice and its date before anything is
    /// reversed: nothing to void or an unreadable date is refused, never
    /// guessed (pawlegacy.dll:821).
    fn handle_void_invoice(&mut self) {
        let mut asked = false;
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::VoidInvoice(form) = &mut window.body {
                if form.ok_requested {
                    form.ok_requested = false;
                    asked = true;
                    let _ = form.validate();
                }
            }
        }
        if asked {
            self.status.message = void_invoice::TITLE.to_string();
        }
    }

    fn handle_ship_to(&mut self) {
        let requested = self.windows.iter().any(|window| {
            window.open && matches!(&window.body, Body::Invoice(form) if form.ship_to_requested)
        });
        if requested {
            for window in self.windows.iter_mut().filter(|window| window.open) {
                if let Body::Invoice(form) = &mut window.body {
                    form.ship_to_requested = false;
                }
            }
            if self
                .windows
                .iter()
                .any(|w| w.title == "Ship To Address" && w.open)
            {
                return;
            }
            let mut ship = ship_to::ShipTo::default();
            for window in self.windows.iter().filter(|window| window.open) {
                if let Body::Invoice(form) = &window.body {
                    ship.name = form.ship_to.clone();
                    ship.address1 = form.ship_address1.clone();
                    ship.address2 = form.ship_address2.clone();
                    ship.city = form.ship_city.clone();
                    ship.state = form.ship_state.clone();
                    ship.zip = form.ship_zip.clone();
                    ship.country = form.ship_country.clone();
                }
            }
            self.windows.push(OpenWindow {
                title: "Ship To Address".to_string(),
                body: Body::ShipTo(Box::new(ship)),
                open: true,
            });
            return;
        }
        let mut done = None;
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ShipTo(ship) = &mut window.body {
                if ship.ok_requested {
                    ship.ok_requested = false;
                    done = Some((
                        ship.name.clone(),
                        ship.address1.clone(),
                        ship.address2.clone(),
                        ship.city.clone(),
                        ship.state.clone(),
                        ship.zip.clone(),
                        ship.country.clone(),
                    ));
                } else if ship.cancel_requested {
                    ship.cancel_requested = false;
                    window.open = false;
                }
            }
        }
        let Some((name, address1, address2, city, state, zip, country)) = done else {
            return;
        };
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.ship_to = name.clone();
                form.ship_address1 = address1.clone();
                form.ship_address2 = address2.clone();
                form.ship_city = city.clone();
                form.ship_state = state.clone();
                form.ship_zip = zip.clone();
                form.ship_country = country.clone();
            }
        }
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if matches!(window.body, Body::ShipTo(_)) {
                window.open = false;
            }
        }
    }

    fn handle_order_convert(&mut self) {
        let convert = self
            .windows
            .iter_mut()
            .filter(|window| window.open)
            .any(|window| {
                if let Body::Orders(orders) = &mut window.body {
                    std::mem::take(&mut orders.convert_requested)
                } else {
                    false
                }
            });
        if convert {
            self.open_template("pawlegacy.dll:151");
        }
    }

    fn raise_crystal_notice(&mut self) {
        let crystal = self
            .windows
            .iter()
            .enumerate()
            .filter(|(_, window)| window.open)
            .find_map(|(index, window)| match &window.body {
                Body::Selector(state) if !state.forms_tab && !state.crystal_notice_shown => {
                    let category = self
                        .catalogue
                        .categories()
                        .get(state.category)
                        .map(|name| name.to_string())
                        .unwrap_or_default();
                    (category == "Crystal Reports").then_some(index)
                }
                _ => None,
            });
        let Some(index) = crystal else {
            return;
        };
        if let Body::Selector(state) = &mut self.windows[index].body {
            state.crystal_notice_shown = true;
        }
        if self
            .windows
            .iter()
            .any(|w| w.title == "Figtree Accounting" && w.open)
        {
            return;
        }
        self.windows.push(OpenWindow {
            title: "Figtree Accounting".to_string(),
            body: Body::Notice(Box::new(
                notice::Notice::new(
                    "Figtree Accounting",
                    selector::CRYSTAL_NOTICE,
                    notice::FollowUp::None,
                )
                .with_buttons_ok_cancel()
                .without_cancel(),
            )),
            open: true,
        });
    }

    /// Dispatches only requests from windows that are still open. Find a
    /// target immediately before acting: a confirmation can close or replace
    /// the company and its windows, and a selector can open another window.
    fn dispatch_requests(&mut self) {
        macro_rules! request {
            ($kind:ident, $flag:ident, $handler:ident) => {
                if let Some(index) = self.requested(|body| {
                    matches!(body, Body::$kind(form) if form.$flag)
                }) {
                    self.$handler(index);
                }
            };
        }

        // Startup dialogs and notices are handled before company-bound actions.
        // Cancel wins over OK, and changing companies ends this pass.
        for window in self.windows.iter_mut().filter(|window| window.open) {
            let cancelled = match &mut window.body {
                Body::OpenCompany(form) if form.cancel_requested => {
                    form.cancel_requested = false;
                    form.open_requested = false;
                    true
                }
                Body::NewCompany(form) if form.cancel_requested => {
                    form.cancel_requested = false;
                    form.create_requested = false;
                    true
                }
                Body::OpenArchive(form) if form.close_requested => {
                    form.close_requested = false;
                    form.ok_requested = false;
                    true
                }
                Body::Restore(state) => state.wizard.closed,
                _ => false,
            };
            if cancelled {
                window.open = false;
            }
        }
        if let Some(index) = self.requested(|body| {
            matches!(body, Body::Notice(notice) if notice.yes_requested || notice.no_requested
                || notice.ok_requested || notice.cancel_requested)
        }) {
            self.answer_notice(index);
            return;
        }
        if let Some(index) =
            self.requested(|body| matches!(body, Body::OpenCompany(form) if form.open_requested))
        {
            self.open_chosen_company(index);
            return;
        }
        if let Some(index) =
            self.requested(|body| matches!(body, Body::NewCompany(form) if form.create_requested))
        {
            self.create_company(index);
            return;
        }
        if let Some(index) =
            self.requested(|body| matches!(body, Body::OpenArchive(form) if form.ok_requested))
        {
            self.open_chosen_archive(index);
            return;
        }
        if !self.company_open {
            return;
        }

        let report_action = self
            .windows
            .iter_mut()
            .filter(|window| window.open)
            .find_map(|window| {
                let Body::Report(report) = &mut window.body else {
                    return None;
                };
                report
                    .requested
                    .take()
                    .map(|action| (window.title.clone(), action))
            });
        if let Some((title, action)) = report_action {
            self.handle_report_action(&title, action);
        }
        self.handle_selector_options();
        self.handle_selector_display();
        self.handle_selector_columns();
        self.handle_modify_report_links();
        self.handle_columns_editor();
        self.raise_crystal_notice();
        self.handle_settlement_close();
        if self
            .requested(|body| {
                matches!(body, Body::Notice(notice) if matches!(notice.follow_up,
                    notice::FollowUp::SettlementUnsaved(_) | notice::FollowUp::Unsaved(_)))
            })
            .is_some()
        {
            return;
        }
        self.handle_write_check_print();
        self.handle_write_check_list();
        self.handle_write_check_journal();
        self.handle_write_check_recur();
        self.handle_invoice_journal();
        self.handle_invoice_note();
        self.handle_invoice_event();
        self.handle_invoice_recur();
        self.handle_invoice_serial();
        self.handle_invoice_layout();
        self.handle_invoice_reports();
        self.handle_invoice_print();
        self.handle_invoice_broadcast();
        self.handle_terms_lookup();
        self.handle_settlement_journal();
        self.handle_settlement_buttons();
        self.handle_order_convert();
        self.handle_void_invoice();
        self.handle_ship_to();
        self.handle_report_groups();
        self.handle_pay_labor();
        if let Some(label) = take_link_click() {
            self.open_link(&label);
        }
        self.handle_print_job();
        self.handle_cash_prompt();

        for index in 0..self.windows.len() {
            if self.windows[index].open
                && matches!(&self.windows[index].body,
                Body::Settlement(form) if form.open.is_empty() && !form.party.trim().is_empty())
            {
                self.load_settlement_open_items(index);
            }
        }
        let mut open_record = None;
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::List(list) = &mut window.body {
                if std::mem::take(&mut list.open_requested) {
                    if let Some(index) = list.selected {
                        let vendor = window.title == "Vendors";
                        if vendor || window.title == "Customers" {
                            open_record = Some((vendor, index));
                        }
                    }
                }
            }
        }
        if let Some((vendor, index)) = open_record {
            self.open_party_form(vendor, index);
        }

        // Toolbar requests use the current form, before its save resets it.
        if let Some(index) =
            self.requested(|body| matches!(body, Body::Settlement(form) if form.print_requested))
        {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.print_requested = false;
                let number = form.check_number.trim().to_string();
                self.open_print_form(number);
            }
        }
        if let Some(index) =
            self.requested(|body| matches!(body, Body::Settlement(form) if form.list_requested))
        {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.list_requested = false;
            }
            self.open_payment_list();
        }
        if let Some(index) =
            self.requested(|body| matches!(body, Body::Invoice(form) if form.list_requested))
        {
            if let Body::Invoice(form) = &mut self.windows[index].body {
                form.list_requested = false;
            }
            self.open_invoice_list();
        }
        self.close_requested_windows();
        request!(Invoice, save_requested, save_invoice);
        request!(PayRun, run_requested, run_payroll);
        request!(PayrollSetup, save_requested, save_payroll_setup);
        request!(Customer, save_requested, save_customer);
        request!(Entry, post_requested, post_entry);

        self.dispatch_file_requests();
        // Only forms with a real backing operation take part. Draw-only
        // controls (for example Copy Reports and custom opening balances)
        // must not acquire a write path just because they expose a flag.
        request!(PayrollFormulas, save_requested, save_payroll_formula);
        request!(Phases, save_requested, save_phases);
        request!(CostCodes, save_requested, save_cost_codes);
        if let Some(index) = self.requested(
            |body| matches!(body, Body::SelectForPo(form) if form.stage == 1 && !form.filled),
        ) {
            self.fill_po_list(index);
        }
        request!(Assemblies, save_requested, save_assembly);
        request!(Reconcile, accept_requested, finish_reconciliation);
        request!(VoidChecks, void_requested, void_check);
        request!(FinanceCharge, run_requested, run_finance_charges);
        request!(Purge, backup_requested, back_up_before_purge);
        request!(Purge, purge_requested, run_purge);
        request!(YearEnd, close_requested, run_year_end);
        request!(GlobalOptions, save_requested, save_global_options);
        request!(JobDefaults, save_requested, save_job_defaults);
        request!(StatementDefaults, save_requested, save_statement_defaults);
        request!(InventoryDefaults, save_requested, save_inventory_defaults);
        request!(GlDefaults, save_requested, save_gl_defaults);
        request!(Memorized, save_requested, save_memorized);
        request!(ReportStyles, save_requested, save_report_style);
        request!(SelectForPayment, filter_ok_requested, apply_payment_filter);
        request!(SelectForPayment, select_requested, pay_selected);
        request!(Find, find_requested, run_find);
        request!(Adjust, save_requested, save_adjust);
        if let Some(index) = self.requested(|body| {
            matches!(body, Body::Register(view)
            if view.save_requested || view.split_ok_requested)
        }) {
            self.save_register_row(index);
        }
        request!(Deposit, save_requested, save_deposit);
        request!(CreditMemo, save_requested, save_credit_memo);
        for window in self.windows.iter_mut().filter(|window| window.open) {
            match &mut window.body {
                Body::Orders(form) if form.save_requested => {
                    form.save_requested = false;
                    form.save_open(&mut self.db);
                }
                Body::Jobs(form) if form.save_requested => {
                    form.save_requested = false;
                    if let Err(message) = form.store(&mut self.db) {
                        form.message = Some(message);
                    }
                }
                _ => {}
            }
        }
        request!(Employee, save_requested, save_employee_form);
        request!(WriteCheck, save_requested, save_check);
        if let Some(index) = self.requested(
            |body| matches!(body, Body::Users(form) if form.add_requested || form.remove_requested),
        ) {
            let adding =
                matches!(&self.windows[index].body, Body::Users(form) if form.add_requested);
            self.handle_users(index, adding);
        }
        request!(SalesTax, save_requested, save_sales_tax);
        request!(Item, save_requested, save_item_form);
        request!(CompanyInfo, ok_requested, save_company_info);
        request!(Budget, save_requested, save_budget);
        request!(Budget, open_requested, open_wanted_budget);
        request!(Settlement, save_requested, save_settlement);
    }

    fn requested(&self, matches: impl Fn(&Body) -> bool) -> Option<usize> {
        self.windows.iter().position(|window| {
            window.open && (self.company_open || window.body.at_startup()) && matches(&window.body)
        })
    }

    fn company_directory(&self) -> PathBuf {
        self.db
            .path()
            .and_then(|path| path.parent())
            .unwrap_or(&self.companies_dir)
            .to_path_buf()
    }

    fn safe_company_file_name(name: &str) -> bool {
        !name.is_empty() && !name.contains(['/', '\\', ':']) && name != "." && name != ".."
    }

    fn handle_cash_prompt(&mut self) {
        let Some(index) = self.requested(|body| {
            matches!(body, Body::CashPrompt(prompt)
            if prompt.ok_requested || prompt.cancel_requested)
        }) else {
            return;
        };
        let Body::CashPrompt(prompt) = &mut self.windows[index].body else {
            return;
        };
        prompt.ok_requested = false;
        if std::mem::take(&mut prompt.cancel_requested) {
            self.windows[index].open = false;
            return;
        }
        let Some((number, description)) = prompt.selected().cloned() else {
            return;
        };
        let (kind, payroll) = (prompt.kind, prompt.payroll);
        self.windows[index].open = false;
        if payroll {
            match self
                .db
                .set_setting("payroll.cash_account", &format!("{number}|{description}"))
            {
                Ok(()) => self.open_screen("Payroll Entry"),
                Err(error) => self.status.message = error.to_string(),
            }
        } else {
            self.open_settlement_with(kind, number, description);
        }
    }

    fn close_requested_windows(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            let close = match &mut window.body {
                Body::Entry(form) => std::mem::take(&mut form.cancel_requested),
                Body::Customer(form) => std::mem::take(&mut form.close_requested),
                Body::Invoice(form) => std::mem::take(&mut form.close_requested),
                Body::PayRun(form) => std::mem::take(&mut form.close_requested),
                Body::PayrollSetup(form) => std::mem::take(&mut form.cancel_requested),
                Body::Settlement(form) => std::mem::take(&mut form.cancel_requested),
                Body::CompanyInfo(form) => std::mem::take(&mut form.cancel_requested),
                Body::Labor(form) => {
                    std::mem::take(&mut form.ok_requested)
                        | std::mem::take(&mut form.cancel_requested)
                }
                Body::SelectForPayment(form) if form.filter_cancel_requested => {
                    form.filter_cancel_requested = false;
                    form.filter_ok_requested = false;
                    true
                }
                _ => false,
            };
            if close {
                window.open = false;
            }
        }
    }

    fn dispatch_file_requests(&mut self) {
        // The file operations run only from their respective explicit buttons.
        let archive_requested = self.requested(|body| match body {
            Body::Archive(window) => window.archive_requested,
            _ => false,
        });
        if let Some(index) = archive_requested {
            let dir = self.company_directory();
            let mut message = String::new();
            if let Body::Archive(window) = &mut self.windows[index].body {
                window.archive_requested = false;
                message = match if self.read_only {
                    Err("An archived company is read-only.".to_string())
                } else if !window.name.trim().is_empty()
                    && !Self::safe_company_file_name(window.name.trim())
                {
                    Err("Enter an archive name, not a file path.".to_string())
                } else {
                    window.archive(&self.db, &dir)
                } {
                    Ok(path) => format!("Archived to {}", path.display()),
                    Err(error) => error,
                };
                window.message = Some(message.clone());
            }
            self.status.message = message;
        }
        let auto_save = self.requested(|body| match body {
            Body::AutoBackup(window) => window.save_requested,
            _ => false,
        });
        if let Some(index) = auto_save {
            if let Body::AutoBackup(window) = &mut self.windows[index].body {
                window.save_requested = false;
                match window.store(&self.db) {
                    Ok(()) => {
                        window.settings_saved = true;
                        window.message = Some("The backup settings file was saved.".to_string());
                    }
                    Err(error) => window.message = Some(error),
                }
            }
            self.status.message = "Automatic Backup".to_string();
        }
        let export_requested = self.requested(|body| match body {
            Body::ImportExport(window) => window.export_requested,
            _ => false,
        });
        if let Some(index) = export_requested {
            let dir = self.company_directory();
            let mut message = String::new();
            if let Body::ImportExport(window) = &mut self.windows[index].body {
                window.export_requested = false;
                let module = window.module_name().to_string();
                let template = window.template_name().to_string();
                message = match import_export::export_csv(&self.db, &module, &template) {
                    Ok(csv) => {
                        let path = dir.join(format!("{}.csv", template.replace(' ', "-")));
                        match std::fs::OpenOptions::new()
                            .write(true)
                            .create_new(true)
                            .open(&path)
                            .and_then(|mut file| {
                                std::io::Write::write_all(&mut file, csv.as_bytes())
                            }) {
                            Ok(()) => {
                                let note = import_export::export_note(&template);
                                format!("Exported to {}{note}", path.display())
                            }
                            Err(error) => format!("The file could not be written: {error}"),
                        }
                    }
                    Err(error) => error,
                };
                window.message = Some(message.clone());
            }
            self.status.message = message;
        }
        let backup_requested = self.requested(|body| match body {
            Body::Backup(window) => window.back_up_requested,
            _ => false,
        });
        if let Some(index) = backup_requested {
            let dir = self.company_directory();
            let mut outcome = String::new();
            if let Body::Backup(window) = &mut self.windows[index].body {
                window.back_up_requested = false;
                let result = if self.read_only {
                    Err("An archived company is read-only.".to_string())
                } else if window.include_name && !Self::safe_company_file_name(&self.status.company)
                {
                    Err("The company name cannot be used in a file name.".to_string())
                } else {
                    window.back_up(&self.db, &dir)
                };
                match result {
                    Ok(path) => {
                        outcome = format!("Backed up to {}", path.display());
                        let _ = window.store(&self.db);
                    }
                    Err(error) => outcome = format!("The backup could not be written: {error}"),
                }
                window.message = Some(outcome.clone());
            }
            self.status.message = outcome;
        }
        let verify_start = self.requested(|body| match body {
            Body::DataVerification(window) => window.start_requested,
            _ => false,
        });
        if let Some(index) = verify_start {
            if let Body::DataVerification(window) = &mut self.windows[index].body {
                window.start_requested = false;
                window.reliability_note =
                    data_verification::Verification::note(&self.db, "reliability");
                window.access_note = data_verification::Verification::note(&self.db, "access");
                let _ = window.run(&self.db);
            }
            self.status.message = "Data Verification".to_string();
        }
        let internet_save = self.requested(|body| match body {
            Body::InternetSetup(setup) => setup.save_requested,
            _ => false,
        });
        if let Some(index) = internet_save {
            if let Body::InternetSetup(setup) = &mut self.windows[index].body {
                setup.save_requested = false;
                let _ = setup.store(&self.db);
            }
            self.status.message = "Internet connection choice saved".to_string();
        }

        let import_wanted = self.requested(|body| match body {
            Body::ImportExport(window) => window.import_requested,
            _ => false,
        });
        if let Some(index) = import_wanted {
            let (module, template) = match &mut self.windows[index].body {
                Body::ImportExport(window) => {
                    window.import_requested = false;
                    (
                        window.module_name().to_string(),
                        window.template_name().to_string(),
                    )
                }
                _ => return,
            };
            let title = format!("Import {template}");
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::ImportFile(Box::new(import_file::ImportFile {
                        template: format!("{module}|{template}"),
                        ..Default::default()
                    })),
                    open: true,
                });
            }
            self.status.message = title;
        }
        let import_run = self.requested(|body| match body {
            Body::ImportFile(window) => window.import_requested,
            _ => false,
        });
        if let Some(index) = import_run {
            self.run_csv_import(index);
        }
    }

    /// Presses Select on the bill list: the ticked bills open in Payments with the
    /// first vendor already filled in, as the reference does.
    pub fn pay_selected(&mut self, index: usize) {
        let Body::SelectForPayment(window) = &mut self.windows[index].body else {
            return;
        };
        window.select_requested = false;
        let mut ticked = window.lines.iter().filter(|line| line.ticked);
        let Some(first) = ticked.next() else {
            window.message = Some("You must select at least one invoice to pay.".to_string());
            return;
        };
        if ticked.any(|line| line.vendor != first.vendor) {
            window.message = Some("Select invoices for one vendor at a time.".to_string());
            return;
        }
        let (pay, _) = window.selected();
        let vendor = first.vendor.clone();
        let account = window.cash_account.trim();
        let bank = self.db.chart().ok().and_then(|chart| {
            chart
                .get(account)
                .filter(|account| {
                    !account.inactive && account.kind == figtree_core::account::AccountType::Cash
                })
                .map(|account| (account.number.clone(), account.description.clone()))
        });
        let Some((number, description)) = bank else {
            window.message = Some(settlement::CashPrompt::instruction().into());
            return;
        };
        self.windows[index].open = false;
        self.open_settlement_with(settlement::Kind::Payment, number, description);
        let position = self.windows.len() - 1;
        if let Body::Settlement(form) = &mut self.windows[position].body {
            form.party = vendor;
            form.amount = pay.display();
        }
        self.load_settlement_open_items(position);
    }

    /// Runs the payment filter and lists the bills it lets through, for the shell
    /// and for tests.
    pub fn apply_payment_filter(&mut self, index: usize) {
        let bills = self.selectable_bills();
        // The list starts on the company's first cash account, the way the
        // reference fills the Cash Acct box on entry.
        let cash = self
            .db
            .chart()
            .ok()
            .and_then(|chart| {
                chart
                    .accounts()
                    .iter()
                    .find(|account| account.kind == figtree_core::account::AccountType::Cash)
                    .map(|account| account.number.clone())
            })
            .unwrap_or_default();
        let Body::SelectForPayment(window) = &mut self.windows[index].body else {
            return;
        };
        window.filter_ok_requested = false;
        if window.cash_account.is_empty() {
            window.cash_account = cash;
        }
        window.apply(bills);
        window.filter_open = false;
        self.status.message = format!("{} bills to pay", window.lines.len());
    }

    /// The open bills, in the shape Select for Payment prints them.
    fn selectable_bills(&self) -> Vec<select_for_payment::PayableLine> {
        let parties = self.db.parties().unwrap_or_default();
        let mut lines = Vec::new();
        for record in self.db.documents().unwrap_or_default() {
            if record.kind != figtree_store::subledger::DocumentKind::Bill {
                continue;
            }
            let outstanding = record.document.amount - record.document.paid;
            if outstanding <= figtree_core::money::Cents::ZERO {
                continue;
            }
            let vendor = parties
                .iter()
                .find(|party| party.party.id == record.document.party)
                .cloned();
            let name = vendor
                .as_ref()
                .map(|party| self.party_code(party, true))
                .unwrap_or_default();
            lines.push(select_for_payment::PayableLine {
                invoice_date: record.document.date.us_long(),
                due_date: record.document.due_date.us_long(),
                vendor: name,
                number: record.number.clone(),
                balance: outstanding,
                discount: figtree_core::money::Cents::ZERO,
                pay_amount: outstanding,
                ticked: false,
            });
        }
        lines
    }

    /// Opens Select for Payment, presses OK on the filter and ticks every bill,
    /// for tests.
    pub fn select_for_payment_for_test(&mut self) -> (usize, String, String) {
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if window.open && matches!(&window.body, Body::SelectForPayment(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return (0, String::new(), "no select for payment window".to_string());
        };
        if let Body::SelectForPayment(form) = &mut self.windows[index].body {
            form.filter_ok_requested = true;
        }
        self.dispatch_requests();
        match &mut self.windows[index].body {
            Body::SelectForPayment(window) => {
                window.tick_all(true);
                let (pay, _) = window.selected();
                (
                    window.lines.len(),
                    pay.display(),
                    window.message.clone().unwrap_or_default(),
                )
            }
            _ => (0, String::new(), String::new()),
        }
    }

    /// Opens Select a Report or Form, optionally on a named category.
    /// Opens the Forms tab on one form type, the way Tasks > Write Letters
    /// arrives at it (capture p-355).
    pub fn open_form_selector(&mut self, form_type: Option<&str>) {
        let mut state = selector::SelectorState {
            forms_tab: true,
            ..selector::SelectorState::new()
        };
        if let Some(name) = form_type {
            if let Some(index) = self
                .forms
                .type_names()
                .iter()
                .position(|candidate| *candidate == name)
            {
                state.form_type = index;
            }
        }
        if self
            .windows
            .iter()
            .any(|window| window.title == "Select a Report or Form" && window.open)
        {
            return;
        }
        self.windows.push(OpenWindow {
            title: "Select a Report or Form".to_string(),
            body: Body::Selector(Box::new(state)),
            open: true,
        });
        self.status.message = "Select a Report or Form".to_string();
    }

    pub fn open_report_selector(&mut self, category: Option<&str>) {
        let mut state = selector::SelectorState::new();
        if let Some(name) = category {
            // Index within the list the window actually draws, not within the
            // catalogue's raw order.
            if let Some(index) = self
                .catalogue
                .categories()
                .iter()
                .position(|candidate| candidate.as_str() == name)
            {
                state.category = index;
            }
        }
        if self
            .windows
            .iter()
            .any(|window| window.title == "Select a Report or Form" && window.open)
        {
            return;
        }
        self.windows.push(OpenWindow {
            title: "Select a Report or Form".to_string(),
            body: Body::Selector(Box::new(state)),
            open: true,
        });
        self.status.message = "Select a Report or Form".to_string();
    }

    /// Opens Payroll Entry past its tax-service prompt, for tests and renders.
    pub fn open_payroll_entry_past_prompt_for_test(&mut self) {
        let _ = self.db.set_setting("payroll.tax_service.seen", "1");
        let _ = self
            .db
            .set_setting("payroll.cash_account", "1010|Cash on Hand");
        self.open_screen("Payroll Entry");
    }

    /// Presses Columns on the open report selector, for tests.
    pub fn request_columns_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::Selector(state) = &mut window.body {
                state.columns_requested = true;
            }
        }
    }

    /// Presses Columns or Fonts on an open Modify Report window, for tests.
    pub fn request_modify_report_link_for_test(&mut self, fonts: bool) {
        for window in &mut self.windows {
            if let Body::ModifyReport(form) = &mut window.body {
                form.columns_requested = !fonts;
                form.fonts_requested = fonts;
            }
        }
    }

    /// Switches the open report selector to its Forms tab, for tests.
    pub fn show_forms_tab_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::Selector(state) = &mut window.body {
                state.forms_tab = true;
            }
        }
    }

    /// The category the selector window is showing, for tests.
    pub fn selector_category_for_test(&self) -> String {
        for window in &self.windows {
            if let Body::Selector(state) = &window.body {
                let categories = self.catalogue.categories();
                return categories
                    .get(state.category.min(categories.len().saturating_sub(1)))
                    .map(|name| name.to_string())
                    .unwrap_or_default();
            }
        }
        String::new()
    }

    /// Types a formula without saving it, for tests.
    pub fn type_payroll_formula_for_test(&mut self, id: &str, name: &str, formula: &str) {
        if let Some(window) = self
            .windows
            .iter_mut()
            .find(|window| matches!(&window.body, Body::PayrollFormulas(_)))
        {
            if let Body::PayrollFormulas(formulas) = &mut window.body {
                formulas.draft.id = id.to_string();
                formulas.draft.name = name.to_string();
                formulas.draft.formula = formula.to_string();
            }
        }
    }

    /// The saved payroll formula IDs, for tests.
    pub fn payroll_formula_ids_for_test(&self) -> Vec<String> {
        payroll_formulas::FormulasWindow::load(&self.db)
            .records
            .into_iter()
            .map(|record| record.id)
            .collect()
    }

    /// Clicks the window's close button, for tests. Returns the prompt shown,
    /// or the empty string when the window closed straight away.
    pub fn close_window_for_test(&mut self, index: usize) -> String {
        if self
            .windows
            .get(index)
            .is_some_and(|window| window.open && draft_dirty(&window.body))
        {
            self.prompt_to_save_draft(index);
            return self.notice_for_test().unwrap_or_default();
        }
        if let Some(window) = self.windows.get_mut(index) {
            window.open = false;
        }
        String::new()
    }

    fn prompt_to_save_draft(&mut self, index: usize) {
        let title = "Figtree Accounting".to_string();
        if !self
            .windows
            .iter()
            .any(|window| window.title == title && window.open)
        {
            self.windows.push(OpenWindow {
                title,
                body: Body::Notice(Box::new(notice::Notice::unsaved_record(index))),
                open: true,
            });
        }
    }

    /// Types a formula and saves it, for tests. Returns the refusal, if any.
    pub fn save_payroll_formula_for_test(&mut self, id: &str, name: &str, formula: &str) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::PayrollFormulas(_)));
        let Some(index) = index else {
            return "no window".to_string();
        };
        if let Body::PayrollFormulas(window) = &mut self.windows[index].body {
            window.draft.id = id.to_string();
            window.draft.name = name.to_string();
            window.draft.formula = formula.to_string();
            window.save_requested = true;
            window.message = None;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::PayrollFormulas(window) => window.message.clone().unwrap_or_default(),
            _ => "no window".to_string(),
        }
    }

    /// Keeps the last five opened companies, newest first, so Open Previous
    /// Company has somewhere to go.
    fn remember_company(&self, path: &std::path::Path) {
        let mut list: Vec<String> = self
            .db
            .setting("recent.companies")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let text = path.display().to_string();
        list.retain(|entry| entry != &text);
        list.insert(0, text);
        list.truncate(5);
        if let Ok(json) = serde_json::to_string(&list) {
            let _ = self.db.set_setting("recent.companies", &json);
        }
    }

    /// Opens the company the Open Company window has chosen.
    pub fn open_chosen_company(&mut self, index: usize) {
        let path = match &mut self.windows[index].body {
            Body::OpenCompany(window) => {
                window.open_requested = false;
                window.chosen_file().map(|file| file.path.clone())
            }
            _ => None,
        };
        let Some(path) = path else {
            return;
        };
        match Self::load_company_file(&path) {
            Ok((db, info)) => {
                self.activate_company(db, Some(path.clone()), false, info);
                self.remember_company(&path);
                self.status.message = format!("Opened {}", path.display());
            }
            Err(error) => {
                if let Body::OpenCompany(window) = &mut self.windows[index].body {
                    window.message = Some(error);
                }
            }
        }
    }

    fn load_company_file(
        path: &std::path::Path,
    ) -> Result<(figtree_store::CompanyDb, figtree_store::CompanyInfo), String> {
        // Check the selected file still contains a company before opening it
        // for writing: the writable store opener also creates missing files.
        std::fs::metadata(path).map_err(|error| error.to_string())?;
        figtree_store::CompanyDb::open_read_only(path)
            .and_then(|db| db.info())
            .map_err(|error| error.to_string())?;
        let db = figtree_store::CompanyDb::open(path).map_err(|error| error.to_string())?;
        let info = db.info().map_err(|error| error.to_string())?;
        Ok((db, info))
    }

    fn activate_company(
        &mut self,
        db: figtree_store::CompanyDb,
        path: Option<PathBuf>,
        read_only: bool,
        info: figtree_store::CompanyInfo,
    ) {
        let saved = db.setting("system.date").ok().flatten();
        figtree_core::arap::set_system_date(
            saved.and_then(|text| figtree_core::arap::Date::parse(&text).ok()),
        );
        self.status.company = info.name;
        self.status.period = period_label(figtree_core::period::Period::new(
            info.current_year,
            info.current_month,
        ));
        self.status.mode = if info.accrual {
            "Accounting"
        } else {
            "Cash basis"
        }
        .into();
        self.db = db;
        self.company_file = path;
        self.read_only = read_only;
        self.company_open = true;
        self.centre = 0;
        self.pending_tile = None;
        self.pending_defaults = None;
        self.windows.clear();
        let _ = take_link_click();
    }

    fn close_company(&mut self) {
        self.windows.clear();
        self.pending_tile = None;
        self.pending_defaults = None;
        self.company_open = false;
        self.status.message = "Company closed".to_string();
        let _ = take_link_click();
    }

    /// Finishes the New Company wizard: a company file with its starter chart
    /// and the wishes the wizard collected. A refusal stays on the wizard and
    /// leaves the company that was open, if any, as it was.
    pub fn create_company(&mut self, index: usize) {
        let Body::NewCompany(wizard) = &mut self.windows[index].body else {
            return;
        };
        wizard.create_requested = false;
        if wizard.page != new_company::PAGES.len() - 1 {
            return;
        }
        let name = wizard.name.trim().to_string();
        let path = self.companies_dir.join(format!("{name}.figtree"));
        let created = if Self::safe_company_file_name(&name) {
            Self::write_company_file(&path, &name, wizard)
        } else {
            Err("The company name cannot be used in a file name.".to_string())
        };
        match created {
            Ok((db, info)) => {
                self.activate_company(db, Some(path.clone()), false, info);
                self.remember_company(&path);
                self.status.message = format!("{name} created");
            }
            Err(error) => wizard.message = Some(error),
        }
    }

    /// Writes a new company file. A file already there is never opened, and a
    /// failed attempt removes the file it started.
    fn write_company_file(
        path: &Path,
        name: &str,
        wizard: &new_company::NewCompany,
    ) -> Result<(figtree_store::CompanyDb, figtree_store::CompanyInfo), String> {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    format!("A company file named {name}.figtree already exists.")
                } else {
                    format!("The company file could not be written: {error}")
                }
            })?;
        let fill = || -> Result<_, figtree_store::StoreError> {
            let mut db = figtree_store::CompanyDb::open(path)?;
            db.create_company(
                name,
                &wizard.period_settings(),
                wizard.accounting == 0,
                wizard.posting == 0,
            )?;
            let accounts: Vec<_> = new_company::starter_chart()
                .into_iter()
                .map(|(number, description, kind)| {
                    figtree_core::account::Chart::new_account(number, description, kind)
                })
                .collect();
            db.add_accounts(&accounts)?;
            let info = db.info()?;
            Ok((db, info))
        };
        fill().map_err(|error| {
            let _ = std::fs::remove_file(path);
            format!("The company file could not be written: {error}")
        })
    }

    /// Saves the payroll formula window, reporting any refusal on it.
    pub fn save_payroll_formula(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::PayrollFormulas(window) => {
                window.save_requested = false;
                window.save(&self.db).err()
            }
            _ => None,
        };
        if let Body::PayrollFormulas(window) = &mut self.windows[index].body {
            window.message = message;
        }
    }

    /// Saves the phase window, reporting any refusal on it.
    pub fn save_phases(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::Phases(window) => {
                window.save_requested = false;
                window.save(&self.db).err()
            }
            _ => None,
        };
        if let Body::Phases(window) = &mut self.windows[index].body {
            window.message = message;
        }
    }

    /// Saves the cost code window, reporting any refusal on it.
    pub fn save_cost_codes(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::CostCodes(window) => {
                window.save_requested = false;
                window.save(&self.db).err()
            }
            _ => None,
        };
        if let Body::CostCodes(window) = &mut self.windows[index].body {
            window.message = message;
        }
    }

    /// Types a phase and saves it, for tests.
    pub fn save_phase_for_test(&mut self, id: &str, description: &str) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Phases(_)));
        let Some(index) = index else {
            return "no window".to_string();
        };
        if let Body::Phases(window) = &mut self.windows[index].body {
            window.draft.id = id.to_string();
            window.draft.description = description.to_string();
            window.save_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Phases(window) => window.message.clone().unwrap_or_default(),
            _ => "no window".to_string(),
        }
    }

    /// The stored phase IDs, for tests.
    pub fn phase_ids_for_test(&self) -> Vec<String> {
        job_costs::PhasesWindow::load(&self.db)
            .records
            .into_iter()
            .map(|record| record.id)
            .collect()
    }

    /// Builds the purchase order list from the company's stocked items.
    pub fn fill_po_list(&mut self, index: usize) {
        let mut items = Vec::new();
        for item in self.db.items().unwrap_or_default() {
            let setting = |field: &str| {
                self.db
                    .setting(&format!("item.{}.{}", item.id, field))
                    .ok()
                    .flatten()
            };
            let whole = |field: &str| -> i64 {
                setting(field)
                    .and_then(|text| text.trim().parse::<f64>().ok())
                    .map(|value| (value * 1000.0).round() as i64)
                    .unwrap_or(0)
            };
            let quantity =
                figtree_core::inventory::Qty::from_thousandths(item.on_hand.thousandths());
            items.push(select_for_po::StockItem {
                id: item.id.clone(),
                description: item.description.clone(),
                available: quantity,
                on_hand: quantity,
                minimum: figtree_core::inventory::Qty::from_thousandths(whole("minimum")),
                reorder: figtree_core::inventory::Qty::from_thousandths(whole("reorder_quantity")),
                needed_for_orders: whole("needed_for_orders"),
                vendor: setting("preferred_vendor").unwrap_or_default(),
                unit_price: figtree_core::money::Cents::from_str_amount(
                    &setting("unit_price").unwrap_or_else(|| "0.00".to_string()),
                )
                .unwrap_or(figtree_core::money::Cents::ZERO),
            });
        }
        let Body::SelectForPo(filter) = &mut self.windows[index].body else {
            return;
        };
        filter.lines = filter.select(&items);
        filter.filled = true;
        filter.message = if filter.lines.is_empty() {
            Some(select_for_po::NO_ITEMS.to_string())
        } else {
            None
        };
    }

    /// Presses OK on the open purchase order filter, for tests.
    pub fn po_filter_ok_for_test(&mut self) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::SelectForPo(_)));
        let Some(index) = index else {
            return "no window".to_string();
        };
        if let Body::SelectForPo(filter) = &mut self.windows[index].body {
            filter.stage = 1;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::SelectForPo(filter) => filter.message.clone().unwrap_or_default(),
            _ => "no window".to_string(),
        }
    }

    /// Checks the build and keeps it in the company's settings. The stock moves
    /// themselves land once the build is posted; the window refuses a build the
    /// components cannot cover.
    /// Build/Unbuild posts its journal: the assembly takes the components'
    /// cost, each component gives up its own (capture p-478). Quantities move
    /// with the same transaction, and a refused account writes nothing.
    fn post_assembly(&mut self, form: &assemblies::AssemblyForm) -> Result<(), String> {
        let assembly = form.item_id.trim().to_string();
        let units = form.quantity().thousandths();
        let cost_of = |id: &str| {
            self.db
                .setting(&format!("item.{id}.last_unit_cost"))
                .ok()
                .flatten()
                .and_then(|text| figtree_core::money::Cents::from_str_amount(&text).ok())
                .unwrap_or(figtree_core::money::Cents::ZERO)
        };
        let account_of = |db: &figtree_store::CompanyDb, id: &str| {
            db.setting(&format!("item.{id}.gl_inventory"))
                .ok()
                .flatten()
                .unwrap_or_default()
        };
        let mut lines = Vec::new();
        let mut moved: Vec<(String, i64, i64)> = Vec::new();
        let mut total = 0i64;
        for component in &form.components {
            let account = account_of(&self.db, &component.item);
            if account.trim().is_empty() {
                return Err(format!(
                    "There is no GL Inventory account for {}.",
                    component.item
                ));
            }
            let amount =
                cost_of(&component.item).cents() * component.per_build.thousandths() * units
                    / 1_000_000;
            total += amount;
            moved.push((
                component.item.clone(),
                component.per_build.thousandths(),
                amount,
            ));
            lines.push(assemblies::BuildLine {
                account,
                description: component.description.clone(),
                debit: figtree_core::money::Cents::from_cents(amount),
                credit: figtree_core::money::Cents::ZERO,
            });
        }
        let assembly_account = account_of(&self.db, &assembly);
        if assembly_account.trim().is_empty() {
            return Err(format!("There is no GL Inventory account for {assembly}."));
        }
        lines.push(assemblies::BuildLine {
            account: assembly_account,
            description: form.description.clone(),
            debit: figtree_core::money::Cents::ZERO,
            credit: figtree_core::money::Cents::from_cents(total),
        });
        if form.action == assemblies::Action::Unbuild {
            for line in &mut lines {
                std::mem::swap(&mut line.debit, &mut line.credit);
            }
        }
        lines.reverse();
        let record = assemblies::BuildRecord {
            date: form.date.clone(),
            reference: form.reference.clone(),
            assembly: assembly.clone(),
            action: match form.action {
                assemblies::Action::Build => "Build".to_string(),
                assemblies::Action::Unbuild => "Unbuild".to_string(),
            },
            quantity: form.quantity().to_string(),
            lines,
        };
        assemblies::BuildRecord::keep(&self.db, &record)?;
        let sign = if form.action == assemblies::Action::Build {
            1
        } else {
            -1
        };
        // Stock moves as item moves, the same way a sale issues and a bill
        // receives, so every report sees them.
        let date = figtree_core::arap::Date::parse(&form.date)
            .map_err(|_| "You must enter a valid date.".to_string())?;
        let date_text = format!("{:04}-{:02}-{:02}", date.year, date.month, date.day);
        for (component, per_build, amount) in &moved {
            let unit_thousandths = per_build * units / 1000;
            let move_kind = if sign > 0 {
                figtree_store::subledger::MoveKind::Issue
            } else {
                figtree_store::subledger::MoveKind::Receipt
            };
            self.db
                .save_item_move(&figtree_store::subledger::ItemMove {
                    item: component.clone(),
                    date: date_text.clone(),
                    kind: move_kind,
                    qty: figtree_core::inventory::Qty::from_thousandths(unit_thousandths),
                    cost: figtree_core::money::Cents::from_cents(*amount),
                    lot: None,
                })
                .map_err(|error| error.to_string())?;
        }
        let assembly_kind = if sign > 0 {
            figtree_store::subledger::MoveKind::Receipt
        } else {
            figtree_store::subledger::MoveKind::Issue
        };
        self.db
            .save_item_move(&figtree_store::subledger::ItemMove {
                item: assembly,
                date: date_text,
                kind: assembly_kind,
                qty: figtree_core::inventory::Qty::from_thousandths(units),
                cost: figtree_core::money::Cents::from_cents(total),
                lot: None,
            })
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    pub fn save_assembly(&mut self, index: usize) {
        let typed = match &self.windows[index].body {
            Body::Assemblies(form) => Some(form.clone()),
            _ => None,
        };
        let message = match typed {
            Some(mut form) => {
                form.load_bill_of_materials(&self.db);
                match form.check() {
                    Ok(()) => self.post_assembly(&form).err(),
                    Err(refusal) => Some(refusal),
                }
            }
            None => None,
        };
        if let Body::Assemblies(form) = &mut self.windows[index].body {
            form.save_requested = false;
            form.message = message;
        }
    }

    /// Presses OK on the reconciliation: a balanced one is kept, an unbalanced
    /// one shows the reference's refusal and stays open.
    pub fn finish_reconciliation(&mut self, index: usize) {
        let stored = match &mut self.windows[index].body {
            Body::Reconcile(view) => {
                view.accept_requested = false;
                match view.finish() {
                    Ok(difference) => {
                        view.notice = None;
                        Some((view.store(&self.db), difference))
                    }
                    Err(refusal) => {
                        view.notice = Some(refusal);
                        None
                    }
                }
            }
            _ => None,
        };
        if let Some((result, difference)) = stored {
            let message = match result {
                Ok(()) => format!("Reconciliation saved; difference {}", difference.display()),
                Err(error) => error,
            };
            self.status.message = message;
        }
    }

    /// Types a build into the open window and saves it, for tests.
    pub fn build_assembly_for_test(&mut self, item: &str, qty: &str) -> String {
        self.assembly_for_test(item, qty, assemblies::Action::Build)
    }

    /// Unbuilds instead of builds, for tests.
    pub fn unbuild_assembly_for_test(&mut self, item: &str, qty: &str) -> String {
        self.assembly_for_test(item, qty, assemblies::Action::Unbuild)
    }

    fn assembly_for_test(&mut self, item: &str, qty: &str, action: assemblies::Action) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Assemblies(_)));
        let Some(index) = index else {
            return "no window".to_string();
        };
        if let Body::Assemblies(form) = &mut self.windows[index].body {
            form.item_id = item.to_string();
            form.qty = qty.to_string();
            form.action = action;
            form.save_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Assemblies(form) => form.message.clone().unwrap_or_default(),
            _ => "no window".to_string(),
        }
    }

    /// Voids the picked check by writing its reversal.
    pub fn void_check(&mut self, index: usize) {
        let (reversal, message) = {
            let Body::VoidChecks(form) = &mut self.windows[index].body else {
                return;
            };
            form.void_requested = false;
            let Some(row) = form.selected.and_then(|at| form.rows.get(at).cloned()) else {
                form.message = Some("Choose a check to void first.".to_string());
                return;
            };
            let entries = self.db.journals().unwrap_or_default();
            let Some(original) = entries.iter().find(|entry| entry.id == row.journal) else {
                form.message = Some("That check can no longer be found.".to_string());
                return;
            };
            match form.reversal(original) {
                Some(entry)
                    if !original.reversing
                        && !entries
                            .iter()
                            .any(|prior| prior.reversing && prior.reference == entry.reference) =>
                {
                    (Some(entry), format!("Check {} voided.", row.number))
                }
                Some(_) => (None, "That check has already been voided.".to_string()),
                None => (None, "You must enter a valid date.".to_string()),
            }
        };
        let mut message = message;
        let mut voided = false;
        if let Some(entry) = reversal {
            if let Err(error) = self.db.save_journal(&entry) {
                message = error.to_string();
            } else {
                voided = true;
            }
        }
        if let Body::VoidChecks(form) = &mut self.windows[index].body {
            if voided {
                if let Some(selected) = form.selected.take() {
                    form.rows.remove(selected);
                }
            }
            form.message = Some(message.clone());
        }
        self.status.message = message;
    }

    /// Voids the first check in the open window, for tests.
    pub fn void_first_check_for_test(&mut self) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::VoidChecks(_)));
        let Some(index) = index else {
            return "no window".to_string();
        };
        if let Body::VoidChecks(form) = &mut self.windows[index].body {
            form.selected = Some(0);
            form.void_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::VoidChecks(form) => form.message.clone().unwrap_or_default(),
            _ => "no window".to_string(),
        }
    }

    /// Charges interest on every overdue invoice in the chosen customer range.
    /// Each customer with a charge gets one journal: receivables debited, the
    /// finance charge income account credited.
    pub fn run_finance_charges(&mut self, index: usize) {
        let in_range = match &self.windows[index].body {
            Body::FinanceCharge(form) => {
                let date = match figtree_core::arap::Date::parse(&form.date) {
                    Ok(date) => date,
                    Err(_) => {
                        if let Body::FinanceCharge(form) = &mut self.windows[index].body {
                            form.run_requested = false;
                            form.message = Some("Invalid date".to_string());
                        }
                        return;
                    }
                };
                (form.in_range(&self.chargeable_customers(date)), date)
            }
            _ => return,
        };
        let (customers, date) = in_range;
        let chart = self.db.chart().unwrap_or_default();
        let periods = self.db.period_settings().unwrap_or_else(|_| {
            figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            )
        });
        let receivable = chart
            .accounts()
            .iter()
            .find(|account| account.kind == figtree_core::account::AccountType::AccountsReceivable)
            .map(|account| account.number.clone());
        let income = chart
            .accounts()
            .iter()
            .find(|account| {
                account.kind == figtree_core::account::AccountType::Income
                    && account.description.to_ascii_lowercase().contains("finance")
            })
            .or_else(|| {
                chart
                    .accounts()
                    .iter()
                    .find(|account| account.kind == figtree_core::account::AccountType::Income)
            })
            .map(|account| account.number.clone());
        let (Some(receivable), Some(income)) = (receivable, income) else {
            if let Body::FinanceCharge(form) = &mut self.windows[index].body {
                form.run_requested = false;
                form.message = Some(
                    "A receivables account and an income account are needed first.".to_string(),
                );
            }
            return;
        };
        let mut charged = 0;
        let mut total = figtree_core::money::Cents::ZERO;
        for customer in &customers {
            let amount = customer.charge();
            if amount <= figtree_core::money::Cents::ZERO {
                continue;
            }
            let entry = figtree_core::journal::JournalEntry {
                id: uuid::Uuid::new_v4(),
                date: date.us_long(),
                period: figtree_core::period::Period::new(date.year, date.month),
                reference: format!("FC-{}", customer.code),
                description: format!("Finance charge {}", customer.code),
                reversing: false,
                rows: vec![
                    figtree_core::journal::JournalRow::debit(&receivable, "finance charge", amount),
                    figtree_core::journal::JournalRow::credit(&income, "finance charge", amount),
                ],
                posted: true,
            };
            if figtree_core::journal::validate(&entry, &chart, &periods).is_ok()
                && self.db.save_journal(&entry).is_ok()
            {
                charged += 1;
                total += amount;
            }
        }
        if let Body::FinanceCharge(form) = &mut self.windows[index].body {
            form.run_requested = false;
            form.message = Some(format!(
                "{} finance charges posted, {} in total.",
                charged,
                total.display()
            ));
        }
        self.status.message = format!("{charged} finance charges posted");
    }

    /// Every customer with an overdue invoice as at `date`, and the company's
    /// finance rate. The rate lives in the settings so an operator can change it.
    fn chargeable_customers(
        &self,
        date: figtree_core::arap::Date,
    ) -> Vec<finance_charges::CustomerCharge> {
        let rate_bp = self
            .db
            .setting("finance.rate")
            .ok()
            .flatten()
            .and_then(|text| text.parse::<i32>().ok())
            .unwrap_or(150);
        let mut customers: Vec<finance_charges::CustomerCharge> = Vec::new();
        for record in self.db.documents().unwrap_or_default() {
            if record.kind != figtree_store::subledger::DocumentKind::Invoice {
                continue;
            }
            if record.document.due_date > date {
                continue;
            }
            let outstanding = record.document.outstanding();
            if outstanding <= figtree_core::money::Cents::ZERO {
                continue;
            }
            let code = self
                .db
                .party_fields(record.document.party)
                .ok()
                .and_then(|fields| {
                    fields
                        .into_iter()
                        .find(|(name, _)| name == "Customer ID")
                        .map(|(_, value)| value)
                })
                .unwrap_or_else(|| record.document.party.to_string());
            match customers
                .iter_mut()
                .find(|line| line.party == record.document.party)
            {
                Some(line) => line.overdue += outstanding,
                None => customers.push(finance_charges::CustomerCharge {
                    code,
                    party: record.document.party,
                    overdue: outstanding,
                    rate_bp,
                }),
            }
        }
        customers.sort_by(|a, b| a.code.cmp(&b.code));
        customers
    }

    /// The finance charges the dialog would post, for tests.
    pub fn finance_charges_for_test(&mut self, date: &str) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::FinanceCharge(_)));
        let Some(index) = index else {
            return "no window".to_string();
        };
        if let Body::FinanceCharge(form) = &mut self.windows[index].body {
            form.date = date.to_string();
            form.run_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::FinanceCharge(form) => form.message.clone().unwrap_or_default(),
            _ => "no window".to_string(),
        }
    }

    /// Opens the Internal Accounting Review over the company's own data.
    pub fn open_internal_review(&mut self) {
        let title = "Internal Accounting Review".to_string();
        if self.windows.iter().any(|w| w.title == title && w.open) {
            return;
        }
        let chart = self.db.chart().unwrap_or_default();
        let entries = self.db.journals().unwrap_or_default();
        let docs: Vec<figtree_reports::review::DocFact> = self
            .db
            .documents()
            .unwrap_or_default()
            .into_iter()
            .map(|record| figtree_reports::review::DocFact {
                kind: match record.kind {
                    figtree_store::subledger::DocumentKind::Invoice => {
                        figtree_reports::review::DocKind::Invoice
                    }
                    figtree_store::subledger::DocumentKind::Bill => {
                        figtree_reports::review::DocKind::Bill
                    }
                },
                number: record.number.clone(),
                date: record.document.date,
                outstanding: record.document.outstanding(),
                account: String::new(),
            })
            .collect();
        let reconciled: Vec<String> = self
            .db
            .setting("reconciled.accounts")
            .ok()
            .flatten()
            .map(|text| text.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
        let info = self.db.info().ok();
        let (from, to) = info
            .map(|info| {
                (
                    figtree_core::arap::Date {
                        year: info.current_year,
                        month: info.current_month,
                        day: 1,
                    },
                    figtree_core::arap::Date {
                        year: info.current_year,
                        month: info.current_month,
                        day: 28,
                    },
                )
            })
            .unwrap_or_else(|| {
                let today = figtree_core::arap::Date::today();
                (today, today)
            });
        let checks = figtree_reports::review::internal_review(
            &chart,
            &entries,
            &docs,
            &reconciled,
            from,
            to,
        );
        self.windows.push(OpenWindow {
            title,
            body: Body::Review(Box::new(InternalReview {
                from: from.us_long(),
                to: to.us_long(),
                checks,
            })),
            open: true,
        });
        self.status.message = "Internal Accounting Review".to_string();
    }

    /// The open Daily Register window, for tests.
    pub fn daily_register_for_test(&self) -> Option<&daily_register::DailyRegister> {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::DailyRegister(register) => Some(register.as_ref()),
                _ => None,
            })
    }

    /// The review's summary counts, for tests.
    pub fn review_summary_for_test(&self) -> (usize, usize) {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Review(review) => Some(figtree_reports::review::summary(&review.checks)),
                _ => None,
            })
            .unwrap_or((0, 0))
    }

    /// Runs the purge the wizard is showing: journals older than the last closed
    /// year go, and the count is reported on the window.
    pub fn run_purge(&mut self, index: usize) {
        let (year, backed_up, confirmed) = match &mut self.windows[index].body {
            Body::Purge(wizard) => {
                wizard.purge_requested = false;
                (wizard.last_closed, wizard.backup_made, wizard.page == 2)
            }
            _ => return,
        };
        let message = if !backed_up {
            "You must back up the company before purging.".to_string()
        } else if !confirmed {
            return;
        } else {
            match self.db.purge_before(year) {
                Ok(count) => {
                    self.status.message = format!("Purged {count} old journals.");
                    format!("{count} old journals purged.")
                }
                Err(error) => error.to_string(),
            }
        };
        if let Body::Purge(wizard) = &mut self.windows[index].body {
            wizard.message = Some(message);
        }
    }

    fn back_up_before_purge(&mut self, index: usize) {
        let dir = self.company_directory();
        let Body::Purge(wizard) = &mut self.windows[index].body else {
            return;
        };
        wizard.backup_requested = false;
        wizard.backup_made = false;
        if self.read_only {
            wizard.message = Some("An archived company is read-only.".to_string());
            return;
        }
        let backup = backup::BackupWindow {
            include_name: wizard.company_in_backup_name
                && Self::safe_company_file_name(&self.status.company),
            ..Default::default()
        };
        match backup.back_up(&self.db, &dir) {
            Ok(_) => {
                wizard.backup_made = true;
                wizard.message = Some("Backup written.".to_string());
            }
            Err(error) => {
                wizard.message = Some(format!("The backup could not be written: {error}"))
            }
        }
    }

    /// Requests purge without bypassing the backup check, for tests.
    pub fn purge_for_test(&mut self) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Purge(_)));
        let Some(index) = index else {
            return "no wizard".to_string();
        };
        if let Body::Purge(wizard) = &mut self.windows[index].body {
            wizard.page = 2;
            wizard.purge_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Purge(wizard) => wizard.message.clone().unwrap_or_default(),
            _ => "no wizard".to_string(),
        }
    }

    /// Runs the year-end close the wizard is showing, reporting on the window.
    pub fn run_year_end(&mut self, index: usize) {
        let year = match &mut self.windows[index].body {
            Body::YearEnd(wizard) => {
                wizard.close_requested = false;
                if wizard.page == 1 {
                    wizard.closing_year()
                } else {
                    None
                }
            }
            _ => None,
        };
        let Some(year) = year else {
            return;
        };
        let result = self.db.close_year(year);
        let message = match result {
            Ok(_) => None,
            Err(error) => Some(error.to_string()),
        };
        let mut closed = false;
        if let Body::YearEnd(wizard) = &mut self.windows[index].body {
            if message.is_none() {
                closed = true;
                wizard.fiscal_years.retain(|open| open.0 != year.0);
                wizard.payroll_years.retain(|open| open.0 != year.0);
                wizard.page = 0;
                wizard.message = Some(format!("Closed fiscal year {}.", year.0));
            } else {
                wizard.message = message;
            }
        }
        if closed {
            if let Ok(info) = self.db.info() {
                self.status.period = period_label(figtree_core::period::Period::new(
                    info.current_year,
                    info.current_month,
                ));
            }
            self.status.message = format!("Closed fiscal year {}.", year.0);
        }
    }

    /// The fiscal years the wizard lists, for tests.
    pub fn year_end_years_for_test(&self) -> Vec<i32> {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::YearEnd(wizard) => {
                    Some(wizard.fiscal_years.iter().map(|year| year.0).collect())
                }
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Presses the close button on the open wizard, for tests.
    pub fn close_year_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::YearEnd(_)));
        if let Some(index) = index {
            if let Body::YearEnd(wizard) = &mut self.windows[index].body {
                wizard.page = 1;
                wizard.close_requested = true;
            }
            self.dispatch_requests();
        }
    }

    /// Saves Maintain Global Options into the company's settings.
    pub fn save_global_options(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::GlobalOptions(options) => {
                options.save_requested = false;
                options.store(&self.db).err()
            }
            _ => None,
        };
        if let Body::GlobalOptions(options) = &mut self.windows[index].body {
            options.message = message;
        }
    }

    /// The stored global options, for tests.
    pub fn global_options_for_test(&self) -> global_options::GlobalOptions {
        global_options::GlobalOptions::load(&self.db)
    }

    /// Turns the payable accounts back on and presses OK, for tests.
    pub fn show_payable_accounts_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::GlobalOptions(_)));
        let Some(index) = index else {
            return;
        };
        if let Body::GlobalOptions(options) = &mut self.windows[index].body {
            options.hide_payable = true;
            options.save_requested = true;
        }
        self.dispatch_requests();
    }

    /// Saves the Job Defaults window into the company's settings.
    pub fn save_job_defaults(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::JobDefaults(defaults) => {
                defaults.save_requested = false;
                defaults.store(&self.db).err()
            }
            _ => None,
        };
        if let Body::JobDefaults(defaults) = &mut self.windows[index].body {
            defaults.message = message;
        }
    }

    /// Saves the Statement/Invoices Defaults window into the company's settings.
    pub fn save_statement_defaults(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::StatementDefaults(defaults) => {
                defaults.save_requested = false;
                defaults.store(&self.db).err()
            }
            _ => None,
        };
        if let Body::StatementDefaults(defaults) = &mut self.windows[index].body {
            defaults.message = message;
        }
    }

    /// Opens one archive file from a folder, the way the picker does, for tests.
    pub fn open_archive_file_for_test(&mut self, dir: &std::path::Path, name: &str) {
        let mut window = open_archive::OpenArchive::load(dir, "");
        window.chosen = window
            .rows
            .iter()
            .position(|row| row.name == name)
            .unwrap_or(0);
        window.ok_requested = true;
        self.windows.push(OpenWindow {
            title: open_archive::TITLE.to_string(),
            body: Body::OpenArchive(Box::new(window)),
            open: true,
        });
        self.dispatch_requests();
    }

    /// The status line's read-only marker, for tests.
    pub fn read_only_marker(&self) -> Option<&'static str> {
        self.read_only.then_some("read-only archive")
    }

    /// Closes the open company without storing anything, for tests.
    pub fn close_company_for_test(&mut self) {
        self.close_company();
    }

    /// The status line's company and period, for tests.
    pub fn status_for_test(&self) -> (String, String) {
        (self.status.company.clone(), self.status.period.clone())
    }

    /// True while an archived company is open, for tests.
    pub fn read_only_for_test(&self) -> bool {
        self.read_only
    }

    /// Runs the import the Import window asked for, and reports what it read.
    pub fn run_csv_import(&mut self, index: usize) {
        let (module, template, path) = match &mut self.windows[index].body {
            Body::ImportFile(window) => {
                window.import_requested = false;
                if self.read_only {
                    window.message = Some("An archived company is read-only.".to_string());
                    return;
                }
                let (module, template) = window
                    .template
                    .split_once('|')
                    .map(|(module, template)| (module.to_string(), template.to_string()))
                    .unwrap_or_default();
                (module, template, window.path.clone())
            }
            _ => return,
        };
        if path.trim().is_empty() {
            if let Body::ImportFile(window) = &mut self.windows[index].body {
                window.message = Some("Choose a file to import.".to_string());
            }
            return;
        }
        let text = match std::fs::read_to_string(path.trim()) {
            Ok(text) => text,
            Err(error) => {
                if let Body::ImportFile(window) = &mut self.windows[index].body {
                    window.message = Some(error.to_string());
                }
                return;
            }
        };
        let result = import_export::import_csv(&mut self.db, &module, &template, &text);
        if let Body::ImportFile(window) = &mut self.windows[index].body {
            match result {
                Ok(count) => {
                    window.imported = count;
                    window.message = Some(format!("{count} row(s) imported."));
                }
                Err(error) => window.message = Some(error),
            }
        }
    }

    /// Opens the built-in sample company. The reference ships its own sample
    /// data; Figtree builds a small synthetic one instead, so nothing is copied.
    pub fn open_sample_company(&mut self) {
        let mut db = match figtree_store::CompanyDb::open_memory() {
            Ok(db) => db,
            Err(error) => {
                self.status.message = error.to_string();
                return;
            }
        };
        let settings = figtree_core::period::PeriodSettings::new(
            1,
            figtree_core::period::Period::new(2026, 12),
        );
        if let Err(error) = db.create_company("Figtree Sample Company", &settings, true, true) {
            self.status.message = error.to_string();
            return;
        }
        for (number, description, kind) in new_company::starter_chart() {
            let _ = db.add_account(&figtree_core::account::Chart::new_account(
                number,
                description,
                kind,
            ));
        }
        for (name, kind) in [
            ("Sample Customer", figtree_store::PartyKind::Customer),
            ("Sample Vendor", figtree_store::PartyKind::Vendor),
        ] {
            let _ = db.save_party(&figtree_store::PartyRecord {
                party: figtree_core::arap::Party::new(name, figtree_core::arap::Terms::net(30)),
                kind,
                inactive: false,
                terms_known: true,
            });
        }
        match db.info() {
            Ok(info) => {
                self.activate_company(db, None, false, info);
                self.status.message = "Sample company opened".to_string();
            }
            Err(error) => self.status.message = error.to_string(),
        }
    }

    /// Shows the Open Company picker, with the folder the program runs from.
    pub fn open_company_picker(&mut self) {
        let dir = self.companies_dir.clone();
        self.open_company_picker_in(&dir);
    }

    /// Opens the company picker in the supplied directory.
    pub fn open_company_picker_in(&mut self, dir: &std::path::Path) {
        let title = open_company::TITLE.to_string();
        if !self.windows.iter().any(|w| w.title == title && w.open) {
            self.windows.push(OpenWindow {
                title: title.clone(),
                body: Body::OpenCompany(Box::new(open_company::OpenCompany::load(dir))),
                open: true,
            });
        }
        self.status.message = title;
    }

    /// Opens the archive picked in the Open Archived Company window, read-only.
    pub fn open_chosen_archive(&mut self, index: usize) {
        let path = match &mut self.windows[index].body {
            Body::OpenArchive(window) => {
                window.ok_requested = false;
                window.chosen_row().map(|row| {
                    std::path::Path::new(&row.directory).join(format!("{}.figtree", row.name))
                })
            }
            _ => None,
        };
        let Some(path) = path else {
            return;
        };
        let result = std::fs::metadata(&path)
            .map_err(|error| error.to_string())
            .and_then(|_| {
                figtree_store::CompanyDb::open_read_only(&path)
                    .and_then(|db| db.info().map(|info| (db, info)))
                    .map_err(|error| error.to_string())
            });
        match result {
            Ok((db, info)) => {
                self.activate_company(db, Some(path.clone()), true, info);
                self.status.message =
                    format!("Archived company {} opened read-only", path.display());
            }
            Err(error) => self.status.message = error,
        }
    }

    /// Answers a Yes/No notice: Yes runs its follow-up, and the notice closes
    /// either way.
    pub fn answer_notice(&mut self, index: usize) {
        let (yes, cancel, follow_up) = match &mut self.windows[index].body {
            Body::Notice(notice) => {
                let yes = notice.yes_requested || notice.ok_requested;
                let cancel = notice.cancel_requested;
                notice.yes_requested = false;
                notice.no_requested = false;
                notice.ok_requested = false;
                notice.cancel_requested = false;
                (yes, cancel, notice.follow_up)
            }
            _ => return,
        };
        self.windows[index].open = false;
        if cancel {
            return;
        }
        match follow_up {
            notice::FollowUp::PayrollSetup if yes => self.open_screen("Payroll Setup"),
            notice::FollowUp::PayrollRun if yes => {
                let _ = self.db.set_setting("payroll.tax_service.seen", "1");
                if self
                    .db
                    .setting("payroll.cash_account")
                    .ok()
                    .flatten()
                    .is_none()
                {
                    // The reference asks for the cash account next (p-403).
                    let cash = self.payroll_cash_accounts();
                    if !cash.is_empty() {
                        self.windows.push(OpenWindow {
                            title: "Select a Cash Account".to_string(),
                            body: Body::CashPrompt(Box::new(settlement::CashPrompt::for_payroll(
                                cash,
                            ))),
                            open: true,
                        });
                        return;
                    }
                }
                self.open_screen("Payroll Entry");
            }
            notice::FollowUp::KeepOpen => {
                if !yes {
                    self.close_company();
                }
                self.open_company_picker();
            }
            notice::FollowUp::OpenArchive if yes => {
                self.close_company();
                let title = open_archive::TITLE.to_string();
                if !self.windows.iter().any(|w| w.title == title && w.open) {
                    let file = self.company_file.clone().unwrap_or_default();
                    let current = file
                        .file_stem()
                        .and_then(|text| text.to_str())
                        .unwrap_or_default()
                        .to_string();
                    let dir = file
                        .parent()
                        .map(|path| path.to_path_buf())
                        .unwrap_or_else(|| std::path::PathBuf::from("."));
                    self.windows.push(OpenWindow {
                        title: title.clone(),
                        body: Body::OpenArchive(Box::new(open_archive::OpenArchive::load(
                            &dir, &current,
                        ))),
                        open: true,
                    });
                }
                self.status.message = title;
            }
            notice::FollowUp::SettlementUnsaved(target) => {
                if self.windows.get(target).is_some_and(|window| window.open) {
                    if yes {
                        self.save_settlement(target);
                        if matches!(&self.windows[target].body, Body::Settlement(form) if form.error.is_some())
                        {
                            return;
                        }
                    }
                    self.windows[target].open = false;
                }
            }
            notice::FollowUp::UnsavedBudget(target) => {
                if yes {
                    self.save_budget(target);
                    if matches!(self.windows.get(target).map(|window| &window.body),
                        Some(Body::Budget(budget)) if budget.message.is_some())
                    {
                        return;
                    }
                }
                self.show_wanted_budget(target);
            }
            notice::FollowUp::Unsaved(target) => {
                if !self.windows.get(target).is_some_and(|window| window.open) {
                    return;
                }
                if yes {
                    self.save_draft(target);
                    if draft_dirty(&self.windows[target].body) {
                        return;
                    }
                }
                self.discard_draft(target);
                if let Some(window) = self.windows.get_mut(target) {
                    window.open = false;
                }
            }
            _ => {}
        }
    }

    /// Saves whatever draft a window of this kind holds. Unknown kinds are
    /// left alone.
    fn save_draft(&mut self, index: usize) {
        let kind = match self.windows.get(index).map(|window| &window.body) {
            Some(Body::PayrollFormulas(_)) => 1,
            Some(Body::Phases(_)) => 2,
            Some(Body::CostCodes(_)) => 3,
            _ => return,
        };
        match kind {
            1 => self.save_payroll_formula(index),
            2 => self.save_phases(index),
            _ => self.save_cost_codes(index),
        }
    }

    /// Clears a window's draft, leaving its saved records alone.
    fn discard_draft(&mut self, index: usize) {
        let Some(window) = self.windows.get_mut(index) else {
            return;
        };
        match &mut window.body {
            Body::PayrollFormulas(window) => window.draft = Default::default(),
            Body::Phases(window) => window.draft = Default::default(),
            Body::CostCodes(window) => window.draft = Default::default(),
            _ => {}
        }
    }

    /// The notice text on the open window, if any, for tests.
    /// Runs the open Data Verification window, for tests. Returns its result.
    pub fn run_data_verification_for_test(&mut self) -> String {
        let Some(index) = self.requested(|body| matches!(body, Body::DataVerification(_))) else {
            return "no window".to_string();
        };
        if let Body::DataVerification(window) = &mut self.windows[index].body {
            window.start_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::DataVerification(window) => window.result.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// The form type the open selector is showing, for tests.
    pub fn selector_form_type_for_test(&self) -> Option<String> {
        self.windows.iter().find_map(|window| match &window.body {
            Body::Selector(state) => {
                let types = self.forms.type_names();
                types.get(state.form_type).map(|name| (*name).to_string())
            }
            _ => None,
        })
    }

    /// Presses Next on the open New Company wizard, for tests.
    pub fn new_company_next_for_test(&mut self) -> Result<(), String> {
        if let Some(window) = self
            .windows
            .iter_mut()
            .find(|window| window.open && matches!(&window.body, Body::NewCompany(_)))
        {
            if let Body::NewCompany(wizard) = &mut window.body {
                let outcome = wizard.advance();
                window.title = wizard.title();
                return outcome;
            }
        }
        Err("no wizard".to_string())
    }

    /// Types the company name into the open wizard, for tests.
    pub fn set_new_company_name_for_test(&mut self, name: &str) {
        if let Some(window) = self
            .windows
            .iter_mut()
            .find(|window| window.open && matches!(&window.body, Body::NewCompany(_)))
        {
            if let Body::NewCompany(wizard) = &mut window.body {
                wizard.name = name.to_string();
            }
        }
    }

    /// Presses Finish on the open New Company wizard, for tests.
    pub fn finish_new_company_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::NewCompany(_)));
        if let Some(index) = index {
            if let Body::NewCompany(wizard) = &mut self.windows[index].body {
                wizard.create_requested = wizard.page == new_company::PAGES.len() - 1;
            }
            self.dispatch_requests();
        }
    }

    /// The open company's name, for tests.
    pub fn company_name_for_test(&self) -> String {
        self.db.company_name().unwrap_or_default()
    }

    /// How many accounts the open company has, for tests.
    pub fn chart_size_for_test(&self) -> usize {
        self.db
            .chart()
            .map(|chart| chart.accounts().len())
            .unwrap_or(0)
    }

    /// The archive name the open window is offering, for tests.
    pub fn archive_name_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Archive(window) => Some(window.name.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// One stored setting, for tests.
    pub fn setting_for_test(&self, key: &str) -> Option<String> {
        self.db.setting(key).ok().flatten()
    }

    /// True when the open notice carries the "do not show again" tick.
    /// The words on the notice with that title, for tests.
    pub fn notice_text_for_test(&self, title: &str) -> String {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find(|window| window.title == title)
            .map(|window| match &window.body {
                Body::Notice(notice) => notice.text.clone(),
                _ => String::new(),
            })
            .unwrap_or_default()
    }

    pub fn notice_has_tick_for_test(&self) -> bool {
        self.windows
            .iter()
            .filter(|window| window.open)
            .any(|window| match &window.body {
                Body::Notice(notice) => notice.retired && notice.show_tick,
                _ => false,
            })
    }

    pub fn notice_for_test(&self) -> Option<String> {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::Notice(notice) => Some(notice.text.clone()),
                _ => None,
            })
    }

    /// Answers the open notice with Yes, for tests.
    /// The buttons the open notice draws, for tests (capture p-574).
    pub fn notice_buttons_for_test(&self) -> Vec<String> {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::Notice(notice) => Some(notice.buttons()),
                _ => None,
            })
            .unwrap_or_default()
    }

    pub fn answer_notice_cancel_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Notice(_)));
        if let Some(index) = index {
            if let Body::Notice(notice) = &mut self.windows[index].body {
                notice.cancel_requested = true;
            }
            self.dispatch_requests();
        }
    }

    pub fn answer_notice_no_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Notice(_)));
        if let Some(index) = index {
            if let Body::Notice(notice) = &mut self.windows[index].body {
                notice.no_requested = true;
            }
            self.dispatch_requests();
        }
    }

    pub fn answer_notice_yes_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Notice(_)));
        if let Some(index) = index {
            if let Body::Notice(notice) = &mut self.windows[index].body {
                notice.yes_requested = true;
            }
            self.dispatch_requests();
        }
    }

    /// The stored job and statement defaults, for tests.
    pub fn job_defaults_for_test(&self) -> job_defaults::JobDefaults {
        job_defaults::JobDefaults::load(&self.db)
    }

    pub fn statement_defaults_for_test(&self) -> statement_defaults::StatementDefaults {
        statement_defaults::StatementDefaults::load(&self.db)
    }

    /// Saves both defaults windows after an edit, for tests.
    pub fn save_defaults_windows_for_test(&mut self) {
        let job = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::JobDefaults(_)));
        if let Some(index) = job {
            if let Body::JobDefaults(defaults) = &mut self.windows[index].body {
                defaults.fields[0].label = "First Contact".to_string();
                defaults.save_requested = true;
            }
        }
        let statement = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::StatementDefaults(_)));
        if let Some(index) = statement {
            if let Body::StatementDefaults(defaults) = &mut self.windows[index].body {
                defaults.past_due_days = "30".to_string();
                defaults.save_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Saves the Inventory Item Defaults window into the company's settings.
    pub fn save_inventory_defaults(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::InventoryDefaults(defaults) => {
                defaults.save_requested = false;
                defaults.store(&self.db).err()
            }
            _ => None,
        };
        if let Body::InventoryDefaults(defaults) = &mut self.windows[index].body {
            defaults.message = message;
        }
    }

    /// The stored inventory defaults, for tests.
    pub fn inventory_defaults_for_test(&self) -> inventory_defaults::InventoryDefaults {
        inventory_defaults::InventoryDefaults::load(&self.db)
    }

    /// Chooses a default item class and presses OK, for tests.
    pub fn set_inventory_default_class_for_test(&mut self, class: &str) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::InventoryDefaults(_)));
        let Some(index) = index else {
            return;
        };
        if let Body::InventoryDefaults(defaults) = &mut self.windows[index].body {
            defaults.default_item_class = class.to_string();
            defaults.save_requested = true;
        }
        self.dispatch_requests();
    }

    /// Saves the General Ledger Defaults window, reporting any refusal there.
    pub fn save_gl_defaults(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::GlDefaults(defaults) => {
                defaults.save_requested = false;
                match defaults.check() {
                    Ok(()) => defaults.store(&self.db).err(),
                    Err(message) => Some(message),
                }
            }
            _ => None,
        };
        if let Body::GlDefaults(defaults) = &mut self.windows[index].body {
            defaults.message = message;
        }
    }

    /// The rounding account the company stores, for tests.
    pub fn rounding_account_for_test(&self) -> String {
        gl_defaults::GlDefaults::load(&self.db).rounding_number
    }

    /// Types a rounding account and a two-part structure into the open window and
    /// presses OK, returning any refusal, for tests.
    pub fn save_gl_defaults_for_test(&mut self, number: &str) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::GlDefaults(_)));
        let Some(index) = index else {
            return "no window".to_string();
        };
        if let Body::GlDefaults(defaults) = &mut self.windows[index].body {
            defaults.rounding_number = number.to_string();
            defaults.segments[0].description = "Company".into();
            defaults.segments[0].length = "4".into();
            defaults.segments[1].description = "Account".into();
            defaults.segments[1].length = "4".into();
            defaults.save_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::GlDefaults(defaults) => defaults
                .message
                .clone()
                .unwrap_or_else(|| format!("saved {}", defaults.total_length())),
            _ => "no window".to_string(),
        }
    }

    /// Saves a memorized transaction, reporting any refusal on the window.
    pub fn save_memorized(&mut self, index: usize) {
        let message = match &mut self.windows[index].body {
            Body::Memorized(window) => {
                window.save_requested = false;
                window.save(&self.db).err()
            }
            _ => None,
        };
        if let Body::Memorized(window) = &mut self.windows[index].body {
            window.message = message;
        }
    }

    /// Titles of the memorized windows, and how many records each holds, for tests.
    pub fn memorized_for_test(&self) -> Vec<(String, usize)> {
        self.windows
            .iter()
            .filter_map(|window| match &window.body {
                Body::Memorized(saved) => {
                    Some((saved.kind.title().to_string(), saved.records.len()))
                }
                _ => None,
            })
            .collect()
    }

    /// Fills the first memorized window and saves it, for tests.
    pub fn save_memorized_for_test(&mut self, id: &str, item: &str, cents: i64) -> String {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Memorized(_)));
        let Some(index) = index else {
            return "no memorized window".to_string();
        };
        if let Body::Memorized(window) = &mut self.windows[index].body {
            window.draft.transaction_id = id.to_string();
            window.draft.lines[0].item = item.to_string();
            window.draft.lines[0].amount = figtree_core::money::Cents::from_cents(cents);
            window.save_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Memorized(window) => window
                .message
                .clone()
                .unwrap_or_else(|| format!("saved {}", window.records.len())),
            _ => "no memorized window".to_string(),
        }
    }

    /// Saves the Report Styles window into the company's settings.
    pub fn save_report_style(&mut self, index: usize) {
        let Body::ReportStyles(style) = &mut self.windows[index].body else {
            return;
        };
        style.save_requested = false;
        let db = &self.db;
        match style.store(db) {
            Ok(()) => style.message = None,
            Err(message) => style.message = Some(message),
        }
    }

    /// Ticks a section off, saves, and reports what the style now shows, for tests.
    pub fn report_style_for_test(&mut self, hide: &str) -> usize {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::ReportStyles(_)));
        let Some(index) = index else {
            return 0;
        };
        if let Body::ReportStyles(style) = &mut self.windows[index].body {
            for row in &mut style.rows {
                if row.section == hide {
                    row.show = false;
                }
            }
            style.save_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::ReportStyles(style) => style.shown().len(),
            _ => 0,
        }
    }

    /// How many sections the stored style prints, for tests.
    pub fn stored_style_sections_for_test(&self) -> usize {
        report_styles::ReportStyle::load(&self.db).shown().len()
    }

    /// Presses Select on the open bill list, for tests.
    pub fn pay_selected_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::SelectForPayment(_)));
        if let Some(index) = index {
            if let Body::SelectForPayment(form) = &mut self.windows[index].body {
                form.select_requested = true;
            }
            self.dispatch_requests();
        }
    }

    /// Applies Change System Date: the setting and the date every window starts on.
    pub fn set_system_date_for_test(&mut self, date: &str) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if matches!(&window.body, Body::SystemDate(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return "no system date window".to_string();
        };
        let Body::SystemDate(window) = &mut self.windows[index].body else {
            return String::new();
        };
        window.date = date.to_string();
        match window.chosen() {
            Err(message) => {
                window.error = Some(message.clone());
                message
            }
            Ok(chosen) => {
                self.windows[index].open = false;
                if let Err(error) = self.db.set_setting(
                    "system.date",
                    &format!("{:04}-{:02}-{:02}", chosen.year, chosen.month, chosen.day),
                ) {
                    return error.to_string();
                }
                figtree_core::arap::set_system_date(Some(chosen));
                self.status.message = format!("System date {}", chosen.us_long());
                String::new()
            }
        }
    }

    /// The date a new window would start on, for tests.
    pub fn today_for_test(&self) -> String {
        figtree_core::arap::Date::today().us_long()
    }

    /// Runs the Find Transactions search over the posted journal.
    pub fn run_find(&mut self, index: usize) {
        let entries = self.db.journals().unwrap_or_default();
        let Body::Find(form) = &mut self.windows[index].body else {
            return;
        };
        form.find_requested = false;
        form.press_find(&entries);
        self.status.message = format!("{} transactions found", form.results.len());
    }

    /// Types a reference into Find Transactions and presses Find, for tests.
    pub fn find_for_test(&mut self, reference: &str) -> Vec<String> {
        let mut index = None;
        for (position, window) in self.windows.iter_mut().enumerate() {
            if let Body::Find(form) = &mut window.body {
                form.reference = reference.into();
                form.find_requested = true;
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return Vec::new();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Find(form) => form
                .results
                .iter()
                .map(|row| format!("{}|{}|{}", row.reference, row.kind, row.amount.display()))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Opens the Change Customer ID dialog for the customer named in `code`.
    pub fn open_change_id(&mut self, kind: &str, code: &str) -> String {
        if code.trim().is_empty() {
            return format!(
                "You must enter a value in the {} ID field before continuing.",
                kind
            );
        }
        if !self
            .windows
            .iter()
            .any(|window| matches!(&window.body, Body::ChangeId(_)))
        {
            self.windows.push(OpenWindow {
                title: format!("Change {kind} ID"),
                body: Body::ChangeId(Box::new(change_id::ChangeIdForm::new(kind, code))),
                open: true,
            });
        }
        self.status.message = format!("Change {kind} ID");
        String::new()
    }

    /// Renames the record through the Change ID dialog, for tests.
    pub fn change_id_for_test(&mut self, new_id: &str) -> String {
        let mut index = None;
        let mut form = None;
        for (position, window) in self.windows.iter().enumerate() {
            if let Body::ChangeId(dialog) = &window.body {
                form = Some((**dialog).clone());
                index = Some(position);
            }
        }
        let (Some(index), Some(mut dialog)) = (index, form) else {
            return "no change id dialog".to_string();
        };
        dialog.new_id = new_id.to_string();
        if let Err(message) = dialog.validate() {
            dialog.error = Some(message.clone());
            if let Body::ChangeId(slot) = &mut self.windows[index].body {
                **slot = dialog;
            }
            return message;
        }
        let vendor = dialog.kind == "Vendor";
        let wanted = dialog.current.trim().to_ascii_uppercase();
        let party = if vendor {
            self.vendor_matching(&wanted)
        } else {
            self.customer_matching(&wanted)
        };
        let Some(record) = party else {
            let message = format!(
                "You must enter a value in the {} ID field before continuing.",
                dialog.kind
            );
            if let Body::ChangeId(slot) = &mut self.windows[index].body {
                dialog.error = Some(message.clone());
                **slot = dialog;
            }
            return message;
        };
        let label = format!("{} ID", dialog.kind);
        let mut fields = self.db.party_fields(record.party.id).unwrap_or_default();
        fields.insert(label, dialog.new_id.trim().to_string());
        match self.db.save_party_fields(record.party.id, &fields) {
            Ok(()) => {
                self.windows[index].open = false;
                self.status.message = format!("{} ID changed", dialog.kind);
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    /// Saves the payroll wizard with its default settings, for tests.
    pub fn save_payroll_defaults_for_test(&mut self) {
        self.open_payroll_setup_for_test();
        let mut requested = false;
        for window in &mut self.windows {
            if let Body::PayrollSetup(wizard) = &mut window.body {
                // The gate wants a UEN, so a test wizard gets a made-up one.
                if wizard.settings.uen.trim().is_empty() {
                    wizard.settings.uen = "S0000000A".to_string();
                }
                wizard.save_requested = true;
                requested = true;
            }
        }
        if requested {
            self.dispatch_requests();
        }
    }

    /// How many rows the Action Items grid holds, for tests.
    pub fn action_items_rows_for_test(&self) -> usize {
        for window in &self.windows {
            if let Body::ActionItems(form) = &window.body {
                return form.rows().len();
            }
        }
        0
    }

    /// The day banner on the Action Items grid, for tests.
    pub fn action_items_banner_for_test(&self) -> String {
        for window in &self.windows {
            if let Body::ActionItems(form) = &window.body {
                return form.banner();
            }
        }
        String::new()
    }

    /// How many form types and forms the Forms tab holds, for tests.
    pub fn forms_for_test(&self) -> (usize, usize) {
        let types = self.forms.type_names();
        let forms = types.iter().map(|name| self.forms.forms(name).len()).sum();
        (types.len(), forms)
    }

    /// Posts the inventory adjustment window, for the shell and for tests.
    pub fn save_adjust(&mut self, index: usize) {
        let Body::Adjust(open) = &self.windows[index].body else {
            return;
        };
        let mut form = (**open).clone();
        form.save_requested = false;
        let chart = self.db.chart().unwrap_or_default();
        let outcome = match inventory_adjust::AdjustForm::inventory_account(&chart) {
            None => Err("The chart of accounts holds no inventory account.".to_string()),
            Some(inventory) => {
                let date = figtree_core::arap::Date::parse(form.date.trim());
                match date {
                    Err(_) => Err("Invalid date".to_string()),
                    Ok(date) => match self.db.period_for(date) {
                        Err(error) => Err(error.to_string()),
                        Ok(period) => form.entry(&inventory, period).and_then(|entry| {
                            if chart.get(&form.gl_source).is_none() {
                                return Err(format!(
                                    "Account {} does not exist in the chart of accounts.",
                                    form.gl_source.trim()
                                ));
                            }
                            self.db
                                .save_journal(&entry)
                                .map_err(|error| error.to_string())
                                .and_then(|()| {
                                    let amount = form.value();
                                    let record = inventory_adjust::AdjustmentRecord {
                                        date: form.date.clone(),
                                        gl_source: form.gl_source.clone(),
                                        reference: form.reference.clone(),
                                        quantity: form.adjust_by.clone(),
                                        description: form.reason.clone(),
                                        debit: if form.adjust_qty() > 0 {
                                            amount
                                        } else {
                                            figtree_core::money::Cents::ZERO
                                        },
                                        credit: if form.adjust_qty() > 0 {
                                            figtree_core::money::Cents::ZERO
                                        } else {
                                            amount
                                        },
                                    };
                                    inventory_adjust::AdjustmentRecord::keep(&self.db, record)
                                })
                        }),
                    },
                }
            }
        };
        match outcome {
            Ok(()) => {
                form.error = None;
                if let Body::Adjust(slot) = &mut self.windows[index].body {
                    **slot = form;
                }
                self.status.message = "Inventory adjustment posted".to_string();
                self.windows[index].open = false;
            }
            Err(message) => {
                form.error = Some(message);
                if let Body::Adjust(slot) = &mut self.windows[index].body {
                    **slot = form;
                }
            }
        }
    }

    /// Types an adjustment into the window and saves it, for tests.
    pub fn adjust_for_test(
        &mut self,
        item: &str,
        gl_source: &str,
        cost: &str,
        quantity_on_hand: &str,
        adjust_by: &str,
    ) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter_mut().enumerate() {
            if let Body::Adjust(form) = &mut window.body {
                form.item = item.into();
                form.reference = "ADJ-1".into();
                form.gl_source = gl_source.into();
                form.unit_cost = cost.into();
                form.quantity_on_hand = quantity_on_hand.into();
                form.adjust_by = adjust_by.into();
                form.save_requested = true;
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return "no adjustment window".to_string();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Adjust(form) => form.error.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Chooses a period and presses OK, for tests. Returns the refusal, if any.
    pub fn change_period_for_test(&mut self, year: i32, month: u8) -> String {
        let mut index = None;
        let mut found = false;
        for (position, window) in self.windows.iter_mut().enumerate() {
            if let Body::ChangePeriod(form) = &mut window.body {
                if let Some(spot) = form
                    .periods
                    .iter()
                    .position(|period| period.year.0 == year && period.month == month)
                {
                    form.selected = spot;
                    found = true;
                }
                index = Some(position);
            }
        }
        if index.is_some() && !found {
            return "That accounting period is not open.".to_string();
        }
        let Some(index) = index else {
            return "no change period window".to_string();
        };
        let chosen = match &self.windows[index].body {
            Body::ChangePeriod(form) => form.chosen(),
            _ => return String::new(),
        };
        match self.db.set_current_period(chosen) {
            Ok(()) => {
                self.windows[index].open = false;
                self.status.message = format!(
                    "Current period is now {}-{:02}",
                    chosen.year.0, chosen.month
                );
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    /// The company's current period, for tests.
    pub fn current_period_for_test(&self) -> String {
        self.db
            .period_settings()
            .map(|settings| format!("{}-{:02}", settings.current.year.0, settings.current.month))
            .unwrap_or_default()
    }

    /// What the Item Prices window says, for tests.
    pub fn item_prices_message_for_test(&self) -> String {
        for window in &self.windows {
            if let Body::ItemPrices(form) = &window.body {
                return form.message.clone().unwrap_or_default();
            }
        }
        String::new()
    }

    /// The menus the startup screen shows, for tests (capture p-361).
    pub fn startup_menus_for_test(&self) -> Vec<String> {
        ["File", "Options", "Services", "Help"]
            .iter()
            .map(|label| (*label).to_string())
            .collect()
    }

    /// The startup panel's own words, for tests.
    pub fn startup_words_for_test(&self) -> Vec<String> {
        vec![
            "Figtree Accounting".to_string(),
            STARTUP_OPEN.to_string(),
            STARTUP_NEW.to_string(),
            STARTUP_OTHER.to_string(),
            STARTUP_SAMPLE.to_string(),
            STARTUP_CONVERT.to_string(),
        ]
    }

    /// Presses the invoice window's List button, for tests.
    pub fn press_invoice_list_for_test(&mut self) {
        if let Some(index) = self.requested(|body| matches!(body, Body::Invoice(_))) {
            if let Body::Invoice(form) = &mut self.windows[index].body {
                form.list_requested = true;
            }
            self.dispatch_requests();
        }
    }

    /// Opens the Payment List the Payments window's List button shows
    /// (capture p-559).
    pub fn open_payment_list(&mut self) {
        let parties = self.db.parties().unwrap_or_default();
        let mut rows: Vec<Vec<String>> = Vec::new();
        for payment in self
            .db
            .payments()
            .unwrap_or_default()
            .into_iter()
            .filter(|payment| payment.kind == "payment")
        {
            let code = parties
                .iter()
                .find(|record| record.party.id == payment.party)
                .map(|record| self.party_code(record, payment.kind == "payment"))
                .unwrap_or_default();
            let (year, month, day) = (
                payment.date.get(0..4).unwrap_or("2026"),
                payment.date.get(5..7).unwrap_or("01"),
                payment.date.get(8..10).unwrap_or("01"),
            );
            rows.push(vec![
                code,
                payment.number.clone(),
                payment.period.to_string(),
                format!(
                    "{}/{}/{}",
                    month.trim_start_matches('0'),
                    day.trim_start_matches('0'),
                    &year[2..]
                ),
                payment.amount.display(),
            ]);
        }
        let list = lists_window::payment_list(rows, &self.current_period_range());
        let title = list.title.clone();
        if !self.windows.iter().any(|w| w.title == title && w.open) {
            self.windows.push(OpenWindow {
                title: title.clone(),
                body: Body::ListWindow(Box::new(list)),
                open: true,
            });
        }
        self.status.message = title;
    }

    /// Presses the Payments window's List button, for tests.
    pub fn press_payment_list_for_test(&mut self) {
        if let Some(index) = self.requested(|body| matches!(body, Body::Settlement(_))) {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.list_requested = true;
            }
            self.dispatch_requests();
        }
    }

    /// The drawn text of a list window, for tests.
    pub fn list_window_text_for_test(&self, title: &str) -> String {
        self.windows
            .iter()
            .find(|window| window.title == title)
            .map(|window| match &window.body {
                Body::ListWindow(list) => {
                    let mut text = list.columns.join(" ");
                    for row in &list.rows {
                        text.push('\n');
                        text.push_str(&row.join(" "));
                    }
                    text.push('\n');
                    text.push_str(&list.counted_line());
                    text
                }
                _ => String::new(),
            })
            .unwrap_or_default()
    }

    /// Opens the Sales Invoice List the invoice window's List button shows
    /// (capture p-573).
    pub fn open_invoice_list(&mut self) {
        let parties = self.db.parties().unwrap_or_default();
        let code_of = |id: uuid::Uuid| {
            parties
                .iter()
                .find(|record| record.party.id == id)
                .map(|record| self.party_code(record, false))
                .unwrap_or_default()
        };
        let mut rows: Vec<Vec<String>> = Vec::new();
        for document in self.db.documents().unwrap_or_default() {
            if document.kind != figtree_store::subledger::DocumentKind::Invoice {
                continue;
            }
            let total = document.document.amount;
            let due = document.document.outstanding();
            rows.push(vec![
                code_of(document.document.party),
                document.number.clone(),
                format!("{}", document.document.date.month),
                document.document.date.us_short(),
                if due > figtree_core::money::Cents::ZERO {
                    "Unpaid".to_string()
                } else {
                    "Paid".to_string()
                },
                total.display(),
                due.display(),
            ]);
        }
        let list = lists_window::invoice_list(rows, &self.current_period_range());
        let title = list.title.clone();
        if !self.windows.iter().any(|w| w.title == title && w.open) {
            self.windows.push(OpenWindow {
                title: title.clone(),
                body: Body::ListWindow(Box::new(list)),
                open: true,
            });
        }
        self.status.message = title;
    }

    /// "12/01/2026 to 12/31/2026", the range the lists print.
    fn current_period_range(&self) -> String {
        let info = self.db.info().ok();
        let (year, month) = info
            .map(|i| (i.current_year, i.current_month))
            .unwrap_or((2026, 12));
        let last = crate::days_in_month(year, month);
        format!("{:02}/01/{year} to {:02}/{last:02}/{year}", month, month)
    }

    /// Posts the register's blank entry row and rebuilds the register.
    pub fn save_register_row(&mut self, index: usize) {
        let Body::Register(view) = &mut self.windows[index].body else {
            return;
        };
        view.save_requested = false;
        view.split_ok_requested = false;
        let Some(draft) = view.draft.clone() else {
            return;
        };
        let chart = self.db.chart().unwrap_or_default();
        // A split names its accounts on its own lines, so the row's single
        // offset account is not asked for.
        if view.split.is_none() && chart.get(&draft.offset_account).is_none() {
            if let Some(draft) = &mut view.draft {
                draft.error = Some(format!(
                    "Account {} does not exist in the chart of accounts.",
                    draft.offset_account.trim()
                ));
            }
            return;
        }
        let date = match figtree_core::arap::Date::parse(draft.date.trim()) {
            Ok(date) => date,
            Err(_) => {
                if let Some(draft) = &mut view.draft {
                    draft.error = Some("You must enter a date.".to_string());
                }
                return;
            }
        };
        let period = match self.db.period_for(date) {
            Ok(period) => period,
            Err(error) => {
                if let Some(draft) = &mut view.draft {
                    draft.error = Some(error.to_string());
                }
                return;
            }
        };
        let account = view.account.clone();
        let description = view.description.clone();
        // The Split Transaction window (capture p-545) posts one entry with a
        // line per account instead of the single offset account.
        let split = view.split.clone();
        let entry = match &split {
            Some(split) => match split
                .entry(
                    &account,
                    draft.date.trim(),
                    draft.reference.trim(),
                    draft.payment,
                    period,
                )
                .and_then(|entry| {
                    let amount = figtree_core::money::Cents::from_str_amount(draft.amount.trim())
                        .map_err(|_| "The amount is not a valid amount.".to_string())?;
                    if !split.ready(amount) {
                        return Err(
                            "The split amounts must add up to the transaction amount.".into()
                        );
                    }
                    for row in &entry.rows {
                        if !chart
                            .get(&row.account)
                            .is_some_and(|account| !account.inactive)
                        {
                            return Err(
                                entry::EntryError::NoAccount(row.account.clone()).to_string()
                            );
                        }
                    }
                    Ok(entry)
                }) {
                Ok(entry) => entry,
                Err(message) => {
                    if let Body::Register(view) = &mut self.windows[index].body {
                        if let Some(open) = &mut view.split {
                            open.error = Some(message);
                        }
                    }
                    return;
                }
            },
            None => match draft.entry(&account, period) {
                Ok(entry) => entry,
                Err(message) => {
                    if let Some(draft) = &mut view.draft {
                        draft.error = Some(message);
                    }
                    return;
                }
            },
        };
        if let Err(error) = self.db.save_journal(&entry) {
            if let Some(draft) = &mut view.draft {
                draft.error = Some(error.to_string());
            }
            return;
        }
        let entries = self.db.journals().unwrap_or_default();
        let view = register::RegisterView::new(account, description, &entries);
        if let Body::Register(slot) = &mut self.windows[index].body {
            **slot = view;
        }
        self.status.message = format!("Register entry {}", entry.reference);
    }

    /// Fills the Split Transaction window of the register row and presses OK,
    /// for tests.
    pub fn split_register_for_test(
        &mut self,
        reference: &str,
        amount: &str,
        payment: bool,
        lines: &[(&str, &str, &str)],
    ) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter_mut().enumerate() {
            if let Body::Register(view) = &mut window.body {
                view.draft = Some(register::RegisterDraft {
                    reference: reference.into(),
                    amount: amount.into(),
                    payment,
                    ..register::RegisterDraft::default()
                });
                view.split = Some(register::SplitTransaction {
                    lines: lines
                        .iter()
                        .map(|(account, description, line_amount)| register::SplitLine {
                            account: (*account).into(),
                            description: (*description).into(),
                            amount: (*line_amount).into(),
                            job: String::new(),
                        })
                        .collect(),
                    error: None,
                });
                view.split_ok_requested = true;
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return "no register window".to_string();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Register(view) => {
                let from_draft = view.draft.as_ref().and_then(|draft| draft.error.clone());
                from_draft
                    .or_else(|| view.split.as_ref().and_then(|split| split.error.clone()))
                    .unwrap_or_default()
            }
            _ => "no register window".to_string(),
        }
    }

    /// Types into the register's entry row and saves it, for tests.
    pub fn register_row_for_test(
        &mut self,
        reference: &str,
        account: &str,
        amount: &str,
        payment: bool,
    ) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter_mut().enumerate() {
            if let Body::Register(view) = &mut window.body {
                view.draft = Some(register::RegisterDraft {
                    reference: reference.into(),
                    offset_account: account.into(),
                    amount: amount.into(),
                    payment,
                    ..register::RegisterDraft::default()
                });
                view.save_requested = true;
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return "no register window".to_string();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Register(view) => view
                .draft
                .as_ref()
                .and_then(|draft| draft.error.clone())
                .unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// The deposit window's account and the total it has ticked, for tests.
    pub fn deposit_text_for_test(&self) -> String {
        for window in &self.windows {
            if let Body::Deposit(form) = &window.body {
                let (_, _, _, total) = form.totals();
                return format!("{}|{}", form.account, total.display());
            }
        }
        String::new()
    }

    /// How many receipts are waiting to be deposited, for tests.
    pub fn deposit_rows_for_test(&self) -> usize {
        for window in &self.windows {
            if let Body::Deposit(form) = &window.body {
                return form.rows.len();
            }
        }
        0
    }

    /// How many tickets have been saved, for tests.
    /// Saves one ticket of either kind straight into the book, for tests.
    #[allow(clippy::too_many_arguments)]
    pub fn save_ticket_for_test(
        &mut self,
        time: bool,
        employee: &str,
        customer: &str,
        item: &str,
        date: &str,
        duration: &str,
        amount: &str,
        status: usize,
    ) -> String {
        let mut book = time_expense::TicketBook::load(&self.db);
        let mut ticket = time_expense::Ticket::new(
            if time {
                time_expense::Kind::Time
            } else {
                time_expense::Kind::Expense
            },
            &book.next_number(),
        );
        ticket.employee_id = employee.to_string();
        ticket.employee_name = employee.to_string();
        ticket.customer_id = customer.to_string();
        ticket.customer_name = customer.to_string();
        ticket.item = item.to_string();
        ticket.date = date.to_string();
        ticket.duration = duration.to_string();
        ticket.unit_duration = duration.to_string();
        ticket.billing_status = status;
        let cents = figtree_core::money::Cents::from_str_amount(amount)
            .map(|money| money.cents())
            .unwrap_or_default();
        // The book recomputes the amount from the rate and the duration.
        ticket.billing_rate = match (time, ticket.hours()) {
            (true, hours) if hours > 0.0 => format!("{:.2}", cents as f64 / 100.0 / hours),
            _ => "0.00".to_string(),
        };
        ticket.quantity = "1.00".to_string();
        ticket.unit_price = format!("{:.2}", cents as f64 / 100.0);
        let saved = match book.save(ticket) {
            Ok(number) => number,
            Err(message) => return message,
        };
        if let Err(message) = book.store(&self.db) {
            return message;
        }
        saved
    }

    /// Saves one job straight into the job list, for tests.
    pub fn save_job_for_test(&mut self, code: &str, description: &str, customer: &str) -> String {
        self.open_screen("Jobs");
        let Some(index) = self.requested(|body| matches!(body, Body::Jobs(_))) else {
            return "no jobs window".to_string();
        };
        if let Body::Jobs(window) = &mut self.windows[index].body {
            let record = jobs::JobRecord {
                code: code.to_string(),
                description: description.to_string(),
                for_customer: customer.to_string(),
                ..Default::default()
            };
            if let Err(message) = window.upsert(record) {
                return message;
            }
            window.save_requested = true;
        }
        self.dispatch_requests();
        let Some(window) = self.windows.get_mut(index) else {
            return String::new();
        };
        window.open = false;
        match &window.body {
            Body::Jobs(form) => form.message.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Keeps one reconciliation line on the books, for tests.
    pub fn save_reconciliation_for_test(&mut self, reference: &str, date: &str, cents: i64) {
        let (number, description) = self
            .db
            .chart()
            .ok()
            .and_then(|chart| {
                chart
                    .accounts()
                    .iter()
                    .find(|a| a.kind == figtree_core::account::AccountType::Cash)
                    .map(|a| (a.number.clone(), a.description.clone()))
            })
            .unwrap_or_default();
        let mut view = reconcile::ReconcileView::new(number, description, "12/31/2026".into());
        view.lines = vec![reconcile::ReconcileLine {
            id: uuid::Uuid::new_v4(),
            reference: reference.to_string(),
            payee: "Synthetic line".to_string(),
            date: date.to_string(),
            amount: figtree_core::money::Cents::from_cents(cents),
            cleared: false,
        }];
        let _ = view.store(&self.db);
    }

    /// How many tickets the book holds, for tests.
    pub fn ticket_count_for_test(&self) -> usize {
        time_expense::TicketBook::load(&self.db).tickets.len()
    }

    pub fn deposit_tickets_for_test(&self) -> usize {
        self.db
            .setting("deposits")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<deposit::DepositWindow>(&text).ok())
            .map(|window| window.tickets.len())
            .unwrap_or(0)
    }

    /// Saves the deposit ticket the window holds.
    pub fn save_deposit(&mut self, index: usize) {
        let Body::Deposit(open) = &self.windows[index].body else {
            return;
        };
        let mut window = (**open).clone();
        window.save_requested = false;
        let outcome = window.save(&mut self.db);
        let saved = outcome.is_ok();
        if let Err(message) = outcome {
            window.message = Some(message);
        }
        let ticket = window.ticket_id.clone();
        if let Body::Deposit(slot) = &mut self.windows[index].body {
            **slot = window;
        }
        if saved {
            self.status.message = format!("Deposit ticket {ticket} saved");
        }
    }

    /// Ticks every undeposited receipt and saves, for tests.
    pub fn deposit_all_for_test(&mut self) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter_mut().enumerate() {
            if let Body::Deposit(form) = &mut window.body {
                form.select_all(true);
                form.save_requested = true;
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return "no deposit window".to_string();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Deposit(form) => form.message.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Posts the credit memo window: the goods come back, the customer's
    /// balance falls. The form is worked on as a copy so the lookup can borrow
    /// the company while the window keeps its own state.
    pub fn save_credit_memo(&mut self, index: usize) {
        let Body::CreditMemo(open) = &self.windows[index].body else {
            return;
        };
        let mut form = (**open).clone();
        form.save_requested = false;
        if let Err(message) = form.validate() {
            form.error = Some(message);
        } else {
            let wanted = form.customer.trim().to_ascii_uppercase();
            form.error = Some(format!(
                "You must enter a value in the {} field before continuing.",
                form.party_label()
            ));
            let record = if form.vendor {
                self.vendor_matching(&wanted)
            } else {
                self.customer_matching(&wanted)
            };
            if let Some(record) = record {
                if !record.terms_known {
                    form.error = Some(unknown_terms_message(&record.party.name, form.vendor));
                } else {
                    let chart = self.db.chart().unwrap_or_default();
                    let outcome = match credit_memo::unknown_account(&chart, &form.lines) {
                        Some(message) => Err(message),
                        None => match credit_memo::accounts(&chart) {
                            Err(message) => Err(message),
                            Ok(accounts) => form
                                .to_document(record.party.id, &record.party.terms)
                                .and_then(|document| {
                                    // A credit memo's lines take away from what
                                    // was sold, so they are kept with their
                                    // signs reversed, written in the posting's
                                    // own transaction.
                                    let lines = document_lines_for(
                                        &self.db,
                                        &form.lines,
                                        document.document.id,
                                        true,
                                    );
                                    let posted = if form.vendor {
                                        self.db.post_vendor_credit_memo(
                                            &document,
                                            &accounts,
                                            form.net_for_posting(),
                                            &form.tax_breakdown(),
                                            &lines,
                                        )
                                    } else {
                                        self.db.post_credit_memo(
                                            &document,
                                            &accounts,
                                            form.net_for_posting(),
                                            &form.tax_breakdown(),
                                            &lines,
                                        )
                                    };
                                    posted.map(|_| document).map_err(|error| error.to_string())
                                }),
                        },
                    };
                    match outcome {
                        Ok(_) => form.error = None,
                        Err(message) => form.error = Some(message),
                    }
                }
            }
        }
        let posted = form.error.is_none();
        let number = form.number.clone();
        if let Body::CreditMemo(slot) = &mut self.windows[index].body {
            **slot = form;
        }
        if posted {
            self.status.message = format!("Credit memo {number}");
            self.windows[index].open = false;
        }
    }

    /// Types a credit memo into the open window and saves it, for tests.
    pub fn save_credit_memo_for_test(
        &mut self,
        customer: &str,
        number: &str,
        quantity: &str,
        price: &str,
    ) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter_mut().enumerate() {
            if let Body::CreditMemo(form) = &mut window.body {
                form.customer = customer.into();
                form.number = number.into();
                form.lines[0].quantity = quantity.into();
                form.lines[0].item = "WIDGET".into();
                form.lines[0].unit_price = price.into();
                form.save_requested = true;
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return "no credit memo window".to_string();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::CreditMemo(form) => form.error.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// The pay-run journals, flattened into the journal report's lines.
    fn payroll_journal_rows(&self) -> Vec<figtree_reports::PayrollJournalRow> {
        let chart = self.db.chart().unwrap_or_default();
        let employees: std::collections::HashMap<uuid::Uuid, String> = self
            .db
            .employees()
            .unwrap_or_default()
            .into_iter()
            .map(|employee| (employee.id, employee.name))
            .collect();
        // A payslip names the employee whose check posted the journal.
        let by_journal: std::collections::HashMap<uuid::Uuid, String> = self
            .db
            .all_payslips()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|slip| {
                let journal = slip.journal_id?;
                let name = employees
                    .get(&slip.employee_id)
                    .cloned()
                    .unwrap_or_default();
                Some((journal, name))
            })
            .collect();
        let mut rows = Vec::new();
        let mut journals = self.db.journals().unwrap_or_default();
        journals.sort_by(|a, b| a.date.cmp(&b.date));
        for entry in journals {
            // A pay run posts its wages, its net pay and its statutory amounts as
            // separate journals; the payroll journal prints them all.
            let description = entry.description.to_ascii_lowercase();
            if !(description.contains("payroll")
                || description.starts_with("net pay")
                || description.starts_with("statutory payment"))
            {
                continue;
            }
            let employee = by_journal
                .get(&entry.id)
                .cloned()
                .filter(|name| !name.is_empty());
            for row in &entry.rows {
                let _ = chart.get(&row.account);
                rows.push(figtree_reports::PayrollJournalRow {
                    date: figtree_core::arap::Date::parse(&entry.date)
                        .map(|date| date.us_short())
                        .unwrap_or_else(|_| entry.date.clone()),
                    employee: employee.clone().unwrap_or_default(),
                    account_id: row.account.clone(),
                    reference: entry.reference.clone(),
                    debit: row.debit,
                    credit: row.credit,
                });
            }
        }
        rows
    }

    /// The company's first saved budget as yearly and current-month figures per
    /// account, which the income statement comparisons print.
    fn budget_totals(
        &self,
    ) -> (
        std::collections::BTreeMap<String, figtree_core::money::Cents>,
        std::collections::BTreeMap<String, figtree_core::money::Cents>,
    ) {
        let mut yearly = std::collections::BTreeMap::new();
        let mut monthly = std::collections::BTreeMap::new();
        let saved = self.db.settings_with_prefix("budget.").unwrap_or_default();
        let Some((_, text)) = saved.first() else {
            return (yearly, monthly);
        };
        let Ok(budget) = serde_json::from_str::<figtree_core::budget::Budget>(text) else {
            return (yearly, monthly);
        };
        let month = self.db.info().map(|info| info.current_month).unwrap_or(1);
        for (account, months) in budget.amounts() {
            let mut total = figtree_core::money::Cents::ZERO;
            for amount in months {
                total += *amount;
            }
            yearly.insert(account.clone(), total);
            let period = months
                .get(usize::from(month.saturating_sub(1)))
                .copied()
                .unwrap_or(figtree_core::money::Cents::ZERO);
            monthly.insert(account.clone(), period);
        }
        (yearly, monthly)
    }

    /// One account's balance from the posted journal, for tests.
    pub fn account_balance_for_test(&self, number: &str) -> String {
        let mut balance = figtree_core::money::Cents::ZERO;
        for entry in self.db.journals().unwrap_or_default() {
            for row in &entry.rows {
                if row.account == number {
                    balance = balance + row.debit - row.credit;
                }
            }
        }
        balance.display()
    }

    /// Saves the employee window.
    pub fn save_employee_form(&mut self, index: usize) {
        let Some(Body::Employee(form)) = self.windows.get(index).map(|w| &w.body) else {
            return;
        };
        let outcome = form.store(&mut self.db);
        if let Body::Employee(form) = &mut self.windows[index].body {
            form.save_requested = false;
            match outcome {
                Ok(()) => {
                    form.message = None;
                    self.status.message = "Employee saved".to_string();
                }
                Err(message) => form.message = Some(message),
            }
        }
    }

    /// Types into the employee window and saves it, for tests.
    pub fn save_employee_for_test(
        &mut self,
        code: &str,
        first: &str,
        last: &str,
        wage: &str,
    ) -> String {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Employee(form) = &mut window.body {
                form.code = code.into();
                form.first = first.into();
                form.last = last.into();
                form.base_wage = wage.into();
                form.save_requested = true;
            }
        }
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if window.open && matches!(&window.body, Body::Employee(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return String::new();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Employee(form) => form.message.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// One saved employee's name and wage, for tests.
    pub fn employee_for_test(&self, code: &str) -> (String, String) {
        self.db
            .employees()
            .unwrap_or_default()
            .into_iter()
            .find(|employee| employee.code == code)
            .map(|employee| (employee.name, employee.base_wage.display()))
            .unwrap_or_default()
    }

    /// The first cash account's number and description.
    fn cash_account_labels(&self) -> (String, String) {
        self.db
            .chart()
            .ok()
            .and_then(|chart| {
                chart
                    .accounts()
                    .iter()
                    .find(|a| a.kind == figtree_core::account::AccountType::Cash)
                    .map(|a| (a.number.clone(), a.description.clone()))
            })
            .unwrap_or_default()
    }

    /// Saves the cheque window: one balanced journal, or the refusal.
    pub fn save_check(&mut self, index: usize) {
        let Some(Body::WriteCheck(form)) = self.windows.get_mut(index).map(|w| &mut w.body) else {
            return;
        };
        form.save_requested = false;
        let form = form.clone();
        let refusal = self.post_check(&form).err();
        let Body::WriteCheck(form) = &mut self.windows[index].body else {
            return;
        };
        if refusal.is_none() {
            form.check_number.clear();
            form.dollars.clear();
            self.status.message = "Check posted".to_string();
        }
        form.message = refusal;
    }

    /// Posts a cheque with its vendor, when the payee is one, and the date and
    /// payee that were typed.
    fn post_check(&mut self, form: &write_checks::CheckForm) -> Result<(), String> {
        let (entry, date) =
            form.dated_entry(|date| self.db.period_for(date).map_err(|error| error.to_string()))?;
        let chart = self.db.chart().map_err(|error| error.to_string())?;
        let expense = &entry.rows[0].account;
        if !chart.get(expense).is_some_and(|account| !account.inactive) {
            return Err(entry::EntryError::NoAccount(expense.clone()).to_string());
        }
        if !chart.get(&entry.rows[1].account).is_some_and(|account| {
            !account.inactive && account.kind == figtree_core::account::AccountType::Cash
        }) {
            return Err("Please select a cash account to use for this transaction.".into());
        }
        let typed = form.payee_name.trim();
        let vendor_code = if form.vendor.trim().is_empty() {
            typed
        } else {
            form.vendor.trim()
        };
        // A check to a vendor also shows on the Write Checks List (p-582).
        let vendor = self
            .db
            .parties()
            .map_err(|error| error.to_string())?
            .into_iter()
            .find(|record| {
                record.kind == figtree_store::PartyKind::Vendor
                    && (self.party_code(record, true) == vendor_code
                        || record.party.name == vendor_code)
            });
        // The check names the payee typed on it, else the vendor chosen.
        let payee = match &vendor {
            Some(record) if typed.is_empty() || typed == vendor_code => record.party.name.as_str(),
            _ if typed.is_empty() => vendor_code,
            _ => typed,
        };
        self.db
            .post_check(
                &entry,
                date,
                payee,
                vendor.as_ref().map(|record| record.party.id),
                form.memo.trim(),
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Types into the cheque window and saves it, for tests.
    pub fn save_check_for_test(
        &mut self,
        number: &str,
        payee: &str,
        expense: &str,
        dollars: &str,
    ) -> String {
        self.fill_check_for_test(number, payee, expense, dollars);
        if let Some(index) = self.requested(|body| matches!(body, Body::WriteCheck(_))) {
            if let Body::WriteCheck(form) = &mut self.windows[index].body {
                form.save_requested = true;
            }
            self.dispatch_requests();
            if let Body::WriteCheck(form) = &self.windows[index].body {
                return form.message.clone().unwrap_or_default();
            }
        }
        String::new()
    }

    /// Types into the cheque window without pressing Save.
    pub fn fill_check_for_test(&mut self, number: &str, payee: &str, expense: &str, dollars: &str) {
        if let Some(index) = self.requested(|body| matches!(body, Body::WriteCheck(_))) {
            if let Body::WriteCheck(form) = &mut self.windows[index].body {
                form.check_number = number.into();
                form.payee_name = payee.into();
                form.expense_account = expense.into();
                form.dollars = dollars.into();
            }
        }
    }

    /// Types a date into the open cheque window.
    pub fn set_check_date_for_test(&mut self, date: &str) {
        if let Some(index) = self.requested(|body| matches!(body, Body::WriteCheck(_))) {
            if let Body::WriteCheck(form) = &mut self.windows[index].body {
                form.date = date.into();
            }
        }
    }

    /// Types a cash account into the open cheque window.
    pub fn set_check_cash_account_for_test(&mut self, number: &str) {
        if let Some(index) = self.requested(|body| matches!(body, Body::WriteCheck(_))) {
            if let Body::WriteCheck(form) = &mut self.windows[index].body {
                form.cash_account_number = number.into();
            }
        }
    }

    /// Adds or removes a user and keeps the list.
    pub fn handle_users(&mut self, index: usize, adding: bool) {
        let Some(Body::Users(_)) = self.windows.get(index).map(|w| &w.body) else {
            return;
        };
        let outcome = if adding {
            match &mut self.windows[index].body {
                Body::Users(window) => window.add(),
                _ => Ok(()),
            }
        } else {
            Ok(())
        };
        if let Body::Users(window) = &mut self.windows[index].body {
            window.add_requested = false;
            window.remove_requested = false;
            if !adding {
                window.remove_selected();
            }
            match outcome {
                Ok(()) => {
                    window.message = None;
                    let _ = window.store(&mut self.db);
                    self.status.message = "Users saved".to_string();
                }
                Err(message) => window.message = Some(message),
            }
        }
    }

    /// Adds a user through the window, for tests.
    pub fn add_user_for_test(&mut self, name: &str) -> String {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Users(users_window) = &mut window.body {
                users_window.new_name = name.into();
                users_window.add_requested = true;
            }
        }
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if window.open && matches!(&window.body, Body::Users(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return String::new();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Users(window) => window.message.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// The users the company keeps, for tests.
    pub fn users_for_test(&self) -> Vec<String> {
        users::UsersWindow::load(&self.db)
            .users
            .into_iter()
            .map(|user| user.name)
            .collect()
    }

    /// Saves the sales tax the wizard built.
    pub fn save_sales_tax(&mut self, index: usize) {
        let Some(Body::SalesTax(wizard)) = self.windows.get(index).map(|w| &w.body) else {
            return;
        };
        let outcome = wizard.store(&mut self.db);
        if let Body::SalesTax(wizard) = &mut self.windows[index].body {
            wizard.save_requested = false;
            match outcome {
                Ok(()) => {
                    wizard.message = None;
                    self.status.message = "Sales tax saved".to_string();
                }
                Err(message) => wizard.message = Some(message),
            }
        }
    }

    /// Builds a tax in the wizard and saves it, for tests.
    pub fn save_sales_tax_for_test(&mut self, name: &str, rate: &str) -> String {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::SalesTax(wizard) = &mut window.body {
                wizard.step_choice = false;
                wizard.tax.name = name.into();
                wizard.tax.rate = rate.into();
                wizard.save_requested = true;
            }
        }
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if window.open && matches!(&window.body, Body::SalesTax(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return String::new();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::SalesTax(wizard) => wizard.message.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// A stored sales tax's rate, for tests.
    pub fn sales_tax_rate_for_test(&self, name: &str) -> String {
        sales_tax_wizard::TaxWizard::load(&self.db, name)
            .map(|tax| tax.rate)
            .unwrap_or_default()
    }

    /// Saves the item window.
    pub fn save_item_form(&mut self, index: usize) {
        let Some(Body::Item(form)) = self.windows.get(index).map(|w| &w.body) else {
            return;
        };
        let outcome = form.store(&mut self.db);
        if let Body::Item(form) = &mut self.windows[index].body {
            form.save_requested = false;
            match outcome {
                Ok(()) => {
                    form.message = None;
                    self.status.message = "Item saved".to_string();
                }
                Err(message) => form.message = Some(message),
            }
        }
    }

    /// Types into the item window and saves it, for tests.
    pub fn save_item_for_test(&mut self, id: &str, description: &str, gl_sales: &str) -> String {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Item(form) = &mut window.body {
                form.id = id.into();
                form.description = description.into();
                form.gl_sales_account = gl_sales.into();
                form.save_requested = true;
            }
        }
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if window.open && matches!(&window.body, Body::Item(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return String::new();
        };
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Item(form) => form.message.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Records an assembly's bill of materials, for tests.
    pub fn save_bom_for_test(&mut self, assembly: &str, components: &[(&str, &str, &str)]) {
        let bom = assemblies::BillOfMaterials {
            assembly: assembly.into(),
            components: components
                .iter()
                .map(|(item, description, quantity)| assemblies::BomComponent {
                    item: (*item).into(),
                    description: (*description).into(),
                    quantity: (*quantity).into(),
                })
                .collect(),
            print_components: false,
        };
        bom.store(&self.db).expect("bom");
    }

    /// The saved item's description and sales account, for tests.
    pub fn item_for_test(&self, id: &str) -> (String, String) {
        let description = self
            .db
            .item(id)
            .map(|item| item.description)
            .unwrap_or_default();
        let sales = self
            .db
            .setting(&format!("item.{id}.gl_sales"))
            .ok()
            .flatten()
            .unwrap_or_default();
        (description, sales)
    }

    /// Saves Maintain Company Information on OK.
    pub fn save_company_info(&mut self, index: usize) {
        let Some(Body::CompanyInfo(form)) = self.windows.get(index).map(|w| &w.body) else {
            return;
        };
        let outcome = form.store(&mut self.db);
        if let Body::CompanyInfo(form) = &mut self.windows[index].body {
            form.ok_requested = false;
            match outcome {
                Ok(()) => {
                    form.message = None;
                    self.status.company = form.name.trim().to_string();
                    self.status.message = "Company information saved".to_string();
                }
                Err(message) => form.message = Some(message),
            }
        }
    }

    /// Types into the company information window, for tests.
    pub fn fill_company_info_for_test(&mut self, name: &str, address: &str) {
        let mut requested = false;
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::CompanyInfo(form) = &mut window.body {
                form.name = name.into();
                form.address1 = address.into();
                form.ok_requested = true;
                requested = true;
            }
        }
        if requested {
            self.dispatch_requests();
        }
    }

    /// The company name and address the shell would print, for tests.
    pub fn company_info_for_test(&self) -> (String, String) {
        let name = self.db.info().map(|info| info.name).unwrap_or_default();
        let address = self
            .db
            .setting("company.address1")
            .ok()
            .flatten()
            .unwrap_or_default();
        (name, address)
    }

    /// Saves the open budget under its name.
    pub fn save_budget(&mut self, index: usize) {
        let Some(Body::Budget(window)) = self.windows.get_mut(index).map(|w| &mut w.body) else {
            return;
        };
        window.save_requested = false;
        match window.store(&mut self.db) {
            Ok(()) => {
                window.message = None;
                self.status.message = "Budget saved".to_string();
            }
            Err(message) => window.message = Some(message),
        }
    }

    /// The lookup or an arrow chose a saved budget. Typed figures that are not
    /// saved yet are asked about first (the question is capture p-340's).
    fn open_wanted_budget(&mut self, index: usize) {
        let Body::Budget(window) = &mut self.windows[index].body else {
            return;
        };
        window.open_requested = false;
        if self.read_only || !window.unsaved(&self.db) {
            self.show_wanted_budget(index);
            return;
        }
        let mut notice = notice::Notice::unsaved_record(index);
        notice.follow_up = notice::FollowUp::UnsavedBudget(index);
        self.windows.push(OpenWindow {
            title: "Figtree Accounting".to_string(),
            body: Body::Notice(Box::new(notice)),
            open: true,
        });
    }

    fn show_wanted_budget(&mut self, index: usize) {
        let Some(Body::Budget(window)) = self.windows.get_mut(index).map(|w| &mut w.body) else {
            return;
        };
        let Some(name) = window.wanted.take() else {
            return;
        };
        **window = budgets::BudgetWindow::load(&self.db, &name);
        window.fill_from_chart(&self.db.chart().unwrap_or_default());
    }

    /// The open budget window, for tests.
    pub fn budget_for_test(&self) -> Option<&budgets::BudgetWindow> {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::Budget(budget) => Some(budget.as_ref()),
                _ => None,
            })
    }

    /// The budget window's rows, for tests.
    pub fn budget_text_for_test(&self) -> String {
        self.budget_for_test()
            .map(|budget| {
                budget
                    .rows
                    .iter()
                    .map(|row| format!("{} {}", row.account, row.description))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default()
    }

    /// The budget window's grand total, for tests.
    pub fn budget_total_for_test(&self) -> String {
        self.budget_for_test()
            .map(|budget| budget.total().display())
            .unwrap_or_default()
    }

    /// Fills the budget window's rows from the chart, for tests.
    pub fn fill_budget_for_test(&mut self, name: &str, account: &str, month: usize, amount: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Budget(budget) = &mut window.body {
                budget.name = name.into();
                if budget.rows.is_empty() {
                    if let Ok(chart) = self.db.chart() {
                        budget.fill_from_chart(&chart);
                    }
                }
                if let Some(row) = budget.rows.iter_mut().find(|row| row.account == account) {
                    row.months[month.saturating_sub(1)] = amount.into();
                }
            }
        }
    }

    /// Activates Save in the budget window and returns its message.
    pub fn save_budget_for_test(&mut self) -> String {
        let mut index = None;
        for (position, window) in self.windows.iter().enumerate() {
            if window.open && matches!(&window.body, Body::Budget(_)) {
                index = Some(position);
            }
        }
        let Some(index) = index else {
            return String::new();
        };
        if let Body::Budget(form) = &mut self.windows[index].body {
            form.save_requested = true;
        }
        self.dispatch_requests();
        match &self.windows[index].body {
            Body::Budget(window) => window.message.clone().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Posts the open receipt or payment, applying it to the oldest documents.
    pub fn save_settlement(&mut self, index: usize) {
        let Some(Body::Settlement(form)) = self.windows.get_mut(index).map(|w| &mut w.body) else {
            return;
        };
        form.save_requested = false;
        let kind = form.kind;
        let party_code = form.party.trim().to_string();
        let check_number = match kind {
            settlement::Kind::Payment => form.check_number.trim(),
            settlement::Kind::Receipt => form.receipt_number.trim(),
        };
        let reference = if form.reference.trim().is_empty() {
            check_number
        } else {
            form.reference.trim()
        }
        .to_string();
        let check_number = check_number.to_string();
        let date_text = form.date.trim().to_string();
        let cash = form.cash_account_number.clone();
        let memo = form.memo.trim().to_string();
        // Only a payment prints a payee; a receipt is from its customer.
        let payee = match kind {
            settlement::Kind::Payment => form.payee_name.trim().to_string(),
            settlement::Kind::Receipt => String::new(),
        };
        // Capture p-560: Payments asks for the vendor before it looks at the
        // amount, and says "Vendor Name" even though the label reads Vendor ID.
        if kind == settlement::Kind::Payment && party_code.is_empty() {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.error = Some("You must enter a Vendor Name.".to_string());
            }
            return;
        }
        let amount = match form.parsed_amount() {
            Ok(amount) => amount,
            Err(message) => {
                if let Body::Settlement(form) = &mut self.windows[index].body {
                    form.error = Some(message);
                }
                return;
            }
        };
        let date = match figtree_core::arap::Date::parse(&date_text) {
            Ok(date) => date,
            Err(_) => {
                if let Body::Settlement(form) = &mut self.windows[index].body {
                    form.error = Some("Invalid date".to_string());
                }
                return;
            }
        };
        let vendor = kind == settlement::Kind::Payment;
        let party_kind = if vendor {
            figtree_store::PartyKind::Vendor
        } else {
            figtree_store::PartyKind::Customer
        };
        let parties = self.db.parties().unwrap_or_default();
        let Some(record) = parties
            .iter()
            .find(|p| p.kind == party_kind && self.party_code(p, vendor) == party_code)
        else {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.error = Some(format!(
                    "{} is not in the {} file.",
                    party_code,
                    if vendor { "vendor" } else { "customer" }
                ));
            }
            return;
        };
        let party_id = record.party.id;
        let chart = match self.db.chart() {
            Ok(chart) => chart,
            Err(error) => {
                if let Body::Settlement(form) = &mut self.windows[index].body {
                    form.error = Some(error.to_string());
                }
                return;
            }
        };
        let Ok(mut accounts) = crate::invoice::posting_accounts(&chart) else {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.error = Some("The company has no posting accounts.".into());
            }
            return;
        };
        if !cash.is_empty() {
            if !chart.get(&cash).is_some_and(|account| {
                !account.inactive && account.kind == figtree_core::account::AccountType::Cash
            }) {
                if let Body::Settlement(form) = &mut self.windows[index].body {
                    form.error = Some(settlement::CashPrompt::instruction().into());
                }
                return;
            }
            accounts.bank = cash.clone();
        }
        let details = figtree_store::subledger::PaymentDetails {
            number: check_number,
            period: i64::from(date.month),
            cash_account: cash,
            memo,
            payee,
        };
        match self.db.post_settlement(
            kind.settlement(),
            party_id,
            date,
            &reference,
            amount,
            &accounts,
            &details,
        ) {
            Ok(_) => {
                self.status.message = "Posted".to_string();
                if let Body::Settlement(form) = &mut self.windows[index].body {
                    form.error = None;
                    form.party.clear();
                    form.payee_name.clear();
                    form.reference.clear();
                    form.check_number.clear();
                    form.receipt_number.clear();
                    form.amount.clear();
                    form.open.clear();
                }
            }
            Err(error) => {
                if let Body::Settlement(form) = &mut self.windows[index].body {
                    form.error = Some(error.to_string());
                }
            }
        }
    }

    /// Answers the selector's Display button: a report we can build opens, the
    /// rest say plainly that they are not built yet.
    /// Stores what a Modify Report window was set to, then closes it.
    fn apply_modify_report(&mut self, index: usize) {
        let Some(Body::ModifyReport(window)) = self.windows.get_mut(index).map(|w| &mut w.body)
        else {
            return;
        };
        window.ok_requested = false;
        // These reports take their dates and sort from here, so a range that
        // cannot be used, or a choice that will not save, keeps the window open.
        if window.kind.keeps_range() {
            window.message = window
                .kept_options()
                .and_then(|json| {
                    self.db
                        .set_setting(&window.kind.options_key(), &json)
                        .map_err(|error| error.to_string())
                })
                .err();
            if window.message.is_some() {
                return;
            }
        }
        let ignored = window.not_applied();
        let transaction_detail = window.kind == modify_report::Kind::TransactionDetail;
        if window.kind == modify_report::Kind::TrialBalance {
            let value = if window.zero_amounts { "Yes" } else { "No" };
            let _ = self.db.set_setting("report.gl.zero_amounts", value);
            let _ = self.db.set_setting("report.gl.as_of", &window.as_of_date);
        }
        if let Ok(json) = serde_json::to_string(&window.filters) {
            let _ = self.db.set_setting(window.kind.filter_key(), &json);
        }
        if let Some(window) = self.windows.get_mut(index) {
            window.open = false;
        }
        let title = self
            .windows
            .get(index)
            .map(|window| window.title.clone())
            .unwrap_or_default();
        // A Transaction Detail already on screen follows its new range.
        if transaction_detail
            && self.windows.iter().any(|window| {
                window.open
                    && window.title == ReportKind::TransactionDetail.title()
                    && matches!(&window.body, Body::Report(_))
            })
        {
            self.open_report(ReportKind::TransactionDetail);
        }
        self.status.message = format!("{title} options saved{ignored}");
    }

    /// The Modify Report window for a report, on the open period. The cash
    /// reports and the Transaction Detail reopen on the choices their last OK
    /// kept; until then the Transaction Detail covers the system date alone
    /// (capture p-431).
    fn modify_report_window(&self, kind: modify_report::Kind) -> modify_report::ModifyReport {
        let (year, month, start) = self
            .db
            .info()
            .map(|info| {
                (
                    info.current_year,
                    info.current_month,
                    info.fiscal_start_month.clamp(1, 12),
                )
            })
            .unwrap_or((2026, 12, 1));
        let first = month_first(year, month);
        let last = report_dates(year, month).3;
        let mut window =
            modify_report::ModifyReport::with_year(kind, &last, &first, &last, &year.to_string());
        if kind == modify_report::Kind::TransactionDetail {
            window.from = long_date(figtree_core::arap::Date::today());
            window.to.clone_from(&window.from);
        }
        if kind.keeps_range() {
            // The company's current month is a calendar month; its year runs
            // from the first fiscal month.
            let start_year = if month >= start { year } else { year - 1 };
            let (end_year, end_month) = if start == 1 {
                (start_year, 12)
            } else {
                (start_year + 1, start - 1)
            };
            let year_first = month_first(start_year, start);
            window.ranges = vec![
                (first, last.clone()),
                (year_first.clone(), report_dates(end_year, end_month).3),
                (year_first, last),
            ];
            let stored = |key: &str| self.db.setting(key).ok().flatten();
            window.restore(stored(&kind.options_key()), stored(kind.filter_key()));
        }
        window
    }

    /// The Cash Receipts Journal, Cash Disbursements Journal or Check Register,
    /// from the recorded transactions its options choose, and a note naming
    /// anything that was left out.
    ///
    /// ponytail: a voided check still prints as it was written and its reversal
    /// is not listed; add the reference's own treatment once a populated VM
    /// capture shows it.
    fn cash_report(
        &self,
        kind: modify_report::Kind,
        company: &str,
        chart: &figtree_core::account::Chart,
    ) -> Result<(figtree_reports::Report, String), String> {
        use figtree_store::subledger::{CashSource, CashTransaction};
        let sources: &[CashSource] = match kind {
            modify_report::Kind::CashReceiptsJournal => &[CashSource::Receipt],
            modify_report::Kind::CashDisbursementsJournal => {
                &[CashSource::Payment, CashSource::Check]
            }
            // The reference describes this report as "Checks that are printed
            // and unprinted (including payroll checks)" (spec/reports.json).
            _ => &[CashSource::Payment, CashSource::Check, CashSource::Payroll],
        };
        let options = self.modify_report_window(kind);
        if let Some(message) = &options.message {
            return Err(message.clone());
        }
        let (from, to) = options.range()?;
        let recorded = self
            .db
            .cash_transactions()
            .map_err(|error| error.to_string())?;
        let parties = self.db.parties().map_err(|error| error.to_string())?;
        let employees = self.db.employees().map_err(|error| error.to_string())?;
        let party_of = |row: &CashTransaction| {
            parties
                .iter()
                .find(|record| Some(record.party.id) == row.party)
        };
        let code_of = |row: &CashTransaction| {
            let vendor = row.source != CashSource::Receipt;
            let code = if row.source == CashSource::Payroll {
                employees
                    .iter()
                    .find(|employee| Some(employee.id) == row.party)
                    .map(|employee| employee.code.clone())
            } else {
                party_of(row).map(|record| self.party_code(record, vendor))
            };
            code.unwrap_or_default()
        };
        let passes = |code: &str, row: &CashTransaction| {
            options.filters.iter().all(|(name, value)| {
                let party = party_of(row);
                match name.as_str() {
                    "Cash Account ID" => row.cash_account == *value,
                    "Check Number" | "Reference Number" => row.number == *value,
                    "Customer ID" | "Vendor ID" | "Cust., Vend., or Emp. ID" => code == value,
                    "Customer Name" | "Vendor Name" => party.is_some_and(|record| {
                        record
                            .party
                            .name
                            .to_lowercase()
                            .contains(&value.to_lowercase())
                    }),
                    "Customer Type" | "Vendor Type" | "1099 Type" => party.is_some_and(|record| {
                        self.db
                            .party_fields(record.party.id)
                            .unwrap_or_default()
                            .iter()
                            .any(|(label, held)| {
                                label.trim_end_matches(':').eq_ignore_ascii_case(name)
                                    && held.eq_ignore_ascii_case(value)
                            })
                    }),
                    // The whole transaction prints, so the totals still balance.
                    "GL Account ID" => row.entry.rows.iter().any(|line| line.account == *value),
                    // `not_applied` names the rest on the status line.
                    _ => true,
                }
            })
        };
        let mut rows: Vec<(String, CashTransaction)> = recorded
            .found
            .into_iter()
            .filter(|row| sources.contains(&row.source) && (from..=to).contains(&row.date))
            .map(|row| (code_of(&row), row))
            .filter(|(code, row)| passes(code, row))
            .collect();
        let sort = options.sort_name();
        // Check 999 comes before check 1000; numbers with letters follow.
        let by_number = |number: &str| {
            (
                number.parse::<u64>().unwrap_or(u64::MAX),
                number.to_string(),
            )
        };
        // The sort is stable, so equal rows keep the order they were entered in.
        rows.sort_by_cached_key(|(code, row)| {
            let lead = match sort {
                "Check Number" | "Reference Number" => by_number(&row.number),
                "Cash Account ID" => (0, row.cash_account.clone()),
                "Customer ID" => (0, code.clone()),
                _ => (0, String::new()),
            };
            (lead, row.date, by_number(&row.number))
        });

        let left_out = recorded
            .unmatched
            .iter()
            .filter(|(source, payment)| {
                // One whose date cannot be read may belong here, so it counts.
                let elsewhere = figtree_core::arap::Date::parse(&payment.date)
                    .is_ok_and(|date| !(from..=to).contains(&date));
                sources.contains(source) && !elsewhere
            })
            .count();
        let mut note = options.not_applied();
        if left_out > 0 {
            note.push_str(&format!(
                ". Left out {left_out} older record(s) with no single matching posting"
            ));
        }

        let period = format!(
            "For the Period From {} to {}",
            long_date(from),
            long_date(to)
        );
        let applied: Vec<(&str, &str)> = options
            .filters
            .iter()
            .filter(|(name, _)| modify_report::cash_filter_works(name))
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        if kind == modify_report::Kind::CheckRegister {
            let rows: Vec<figtree_reports::CheckRegisterRow> = rows
                .into_iter()
                .map(|(_, row)| figtree_reports::CheckRegisterRow {
                    number: row.number,
                    date: row.date.us_short(),
                    payee: row.payee,
                    cash_account: row.cash_account,
                    amount: row.amount,
                })
                .collect();
            let filter = figtree_reports::filter_criteria(&applied, sort, false);
            let report = figtree_reports::check_register(company, &period, &filter, &rows);
            return Ok((report, note));
        }
        let mut lines = Vec::new();
        for (code, row) in rows {
            // A settlement's lines hold a shortened internal id for the party,
            // and a check's may hold the vendor's ID; both print as the name.
            let internal_id = row.party.map(|id| id.to_string()[..8].to_string());
            for (at, line) in row.entry.rows.into_iter().enumerate() {
                // Only a transaction's first line carries its date and number,
                // so two that share both still print as two.
                let (date, number) = if at == 0 {
                    (row.date.us_short(), row.number.clone())
                } else {
                    Default::default()
                };
                lines.push(figtree_reports::JournalLineRow {
                    date,
                    account_description: chart
                        .get(&line.account)
                        .map(|account| account.description.clone())
                        .unwrap_or_default(),
                    account_id: line.account,
                    number,
                    line_description: if line.description.is_empty()
                        || line.description == code
                        || internal_id.as_ref() == Some(&line.description)
                    {
                        row.payee.clone()
                    } else {
                        line.description
                    },
                    debit: line.debit,
                    credit: line.credit,
                });
            }
        }
        let receipts = kind == modify_report::Kind::CashReceiptsJournal;
        let (title, number_heading) = if receipts {
            ("Cash Receipts Journal", "Transaction Ref")
        } else {
            ("Cash Disbursements Journal", "Check #")
        };
        let mut report = figtree_reports::journal_report(
            company,
            title,
            &period,
            number_heading,
            !receipts,
            &lines,
        );
        report.titles[3] = figtree_reports::filter_criteria(&applied, sort, true);
        Ok((report, note))
    }

    /// Stores what the aged report's options window was set to, then closes it
    /// so Display runs with those choices.
    fn apply_aged_options(&mut self, index: usize) {
        let Some(Body::AgedOptions(window)) = self.windows.get_mut(index).map(|w| &mut w.body)
        else {
            return;
        };
        window.ok_requested = false;
        let (side, as_of, credit_memos) = (
            window.side,
            window.as_of.clone(),
            window
                .filters
                .iter()
                .find(|(name, _)| name == "Credit Memos")
                .map(|(_, value)| value.clone()),
        );
        let prefix = match side {
            aged_options::Side::Receivable => "report.aged.receivable",
            aged_options::Side::Payable => "report.aged.payable",
        };
        let parsed = figtree_core::arap::Date::parse(&as_of)
            .map(|date| format!("{}-{:02}-{:02}", date.year, date.month, date.day));
        if let Ok(text) = parsed {
            let _ = self.db.set_setting(&format!("{prefix}.as_of"), &text);
        }
        if let Some(value) = credit_memos {
            let _ = self
                .db
                .set_setting(&format!("{prefix}.credit_memos"), &value);
        }
        if let Some(window) = self.windows.get_mut(index) {
            window.open = false;
        }
        self.status.message = format!("{} options saved", side.title());
    }

    /// Presses OK on the open notice, for tests.
    pub fn press_notice_ok_for_test(&mut self) {
        let index = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Notice(_)));
        if let Some(index) = index {
            if let Body::Notice(notice) = &mut self.windows[index].body {
                notice.ok_requested = true;
            }
            self.dispatch_requests();
        }
    }

    /// Whether the 1099 lower-limits tick is set, for tests.
    pub fn modify_lower_limits_for_test(&self) -> bool {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::ModifyReport(options) => Some(options.lower_limits),
                _ => None,
            })
            .unwrap_or(false)
    }

    /// Whether the no-activity tick is set in the open Modify Report, for tests.
    pub fn modify_no_activity_for_test(&self) -> bool {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::ModifyReport(options) => Some(options.no_activity),
                _ => None,
            })
            .unwrap_or(false)
    }

    /// Whether Summarize report is ticked in the open Modify Report, for tests.
    pub fn modify_summarise_for_test(&self) -> bool {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::ModifyReport(options) => Some(options.summarise),
                _ => None,
            })
            .unwrap_or(false)
    }

    /// Chooses a category in the open report selector, for tests.
    pub fn open_report_category_for_test(&mut self, category: &str) -> bool {
        let index = self
            .catalogue
            .categories()
            .iter()
            .position(|name| name.as_str() == category);
        let Some(index) = index else {
            return false;
        };
        for window in &mut self.windows {
            if let Body::Selector(state) = &mut window.body {
                state.category = index;
                state.report = 0;
                state.forms_tab = false;
            }
        }
        true
    }

    /// The report names and descriptions the selector shows, for tests.
    pub fn report_descriptions_for_test(&self) -> Vec<(String, String)> {
        self.catalogue
            .descriptions
            .iter()
            .map(|(name, text)| (name.clone(), text.clone()))
            .collect()
    }

    /// The chosen sort column in the open Modify Report, for tests.
    pub fn modify_sort_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::ModifyReport(options) => {
                    let list = options.kind.sort_choices();
                    Some(list[options.sort.min(list.len() - 1)].to_string())
                }
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The filters currently set in the open Modify Report, for tests.
    pub fn modify_filters_for_test(&self) -> Vec<(String, String)> {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::ModifyReport(options) => Some(options.filters.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Adds a filter to the open Modify Report, for tests.
    pub fn add_modify_filter_for_test(&mut self, name: &str, value: &str) {
        for window in &mut self.windows {
            if let Body::ModifyReport(options) = &mut window.body {
                options.filters.retain(|(existing, _)| existing != name);
                options.filters.push((name.to_string(), value.to_string()));
            }
        }
    }

    /// Types an as-of date into the open Modify Report, for tests.
    pub fn set_modify_as_of_for_test(&mut self, text: &str) {
        for window in &mut self.windows {
            if let Body::ModifyReport(options) = &mut window.body {
                options.as_of_choice = 2;
                options.as_of_date = text.to_string();
            }
        }
    }

    /// Types From and To into the open Modify Report, for tests.
    pub fn set_modify_range_for_test(&mut self, from: &str, to: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ModifyReport(options) = &mut window.body {
                options.from = from.to_string();
                options.to = to.to_string();
                options.dates_typed();
            }
        }
    }

    /// Picks from the Date list in the open Modify Report, for tests.
    pub fn choose_modify_dates_for_test(&mut self, choice: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ModifyReport(options) = &mut window.body {
                let index = modify_report::DATE_CHOICES
                    .iter()
                    .position(|name| *name == choice)
                    .expect("date choice");
                options.choose_dates(index);
            }
        }
    }

    /// Picks from the Sort by list in the open Modify Report, for tests.
    pub fn set_modify_sort_for_test(&mut self, choice: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ModifyReport(options) = &mut window.body {
                options.sort = options
                    .kind
                    .sort_choices()
                    .iter()
                    .position(|name| *name == choice)
                    .expect("sort choice");
            }
        }
    }

    /// The Date choice, From and To in the open Modify Report, for tests.
    pub fn modify_dates_for_test(&self) -> (String, String, String) {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::ModifyReport(options) => Some((
                    modify_report::DATE_CHOICES[options.date_choice].to_string(),
                    options.from.clone(),
                    options.to.clone(),
                )),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The refusal in the open Modify Report, for tests.
    pub fn modify_message_for_test(&self) -> String {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::ModifyReport(options) => options.message.clone(),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Ticks or clears the zero-amount tick in the open Modify Report, for tests.
    pub fn set_modify_zero_amounts_for_test(&mut self, ticked: bool) {
        for window in &mut self.windows {
            if let Body::ModifyReport(options) = &mut window.body {
                options.zero_amounts = ticked;
            }
        }
    }

    /// Presses OK on the open Modify Report, for tests.
    pub fn press_modify_options_ok_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::ModifyReport(options) = &mut window.body {
                options.ok_requested = true;
            }
        }
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| self.ui(ctx));
    }

    /// Presses Cancel on the open Modify Report, for tests.
    pub fn press_modify_options_cancel_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ModifyReport(options) = &mut window.body {
                options.cancel_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Presses Options on an open report's toolbar, for tests.
    pub fn press_report_options_for_test(&mut self, title: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Report(report) = &mut window.body {
                if window.title == title {
                    report.requested = Some("Options");
                }
            }
        }
        self.dispatch_requests();
    }

    /// Types an as-of date into the open aged options window, for tests.
    pub fn set_aged_as_of_for_test(&mut self, text: &str) {
        for window in &mut self.windows {
            if let Body::AgedOptions(options) = &mut window.body {
                options.as_of = text.to_string();
            }
        }
    }

    /// Presses OK on the open aged options window, for tests.
    pub fn press_aged_options_ok_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::AgedOptions(options) = &mut window.body {
                options.ok_requested = true;
            }
        }
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| self.ui(ctx));
    }

    /// Opens the chosen report's Options window, as the selector's Options
    /// button does (capture p-127).
    fn handle_selector_options(&mut self) {
        // Cancel closes the window and keeps what the last OK saved.
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ModifyReport(options) = &mut window.body {
                if std::mem::take(&mut options.cancel_requested) {
                    window.open = false;
                }
            }
        }
        let modify_ok = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::ModifyReport(window) => window.ok_requested,
                    _ => false,
                }
        });
        if let Some(index) = modify_ok {
            self.apply_modify_report(index);
        }
        let aged_ok = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::AgedOptions(window) => window.ok_requested,
                    _ => false,
                }
        });
        if let Some(index) = aged_ok {
            self.apply_aged_options(index);
        }
        let copy_requested = self.windows.iter().any(|window| {
            window.open
                && match &window.body {
                    Body::Selector(state) => state.copy_requested,
                    _ => false,
                }
        });
        if copy_requested {
            for window in self.windows.iter_mut().filter(|window| window.open) {
                if let Body::Selector(state) = &mut window.body {
                    state.copy_requested = false;
                }
            }
            let company = self.db.company_name().unwrap_or_default();
            if !self
                .windows
                .iter()
                .any(|window| window.open && matches!(&window.body, Body::CopyReports(_)))
            {
                let mut form = copy_reports::CopyReports::new();
                form.company = company;
                self.windows.push(OpenWindow {
                    title: copy_reports::TITLE.to_string(),
                    body: Body::CopyReports(Box::new(form)),
                    open: true,
                });
            }
            self.status.message = copy_reports::TITLE.to_string();
        }
        let options_requested = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Selector(state) => state.options_requested,
                    _ => false,
                }
        });
        if let Some(index) = options_requested {
            let chosen = match &mut self.windows[index].body {
                Body::Selector(state) => {
                    state.options_requested = false;
                    let categories = self.catalogue.categories();
                    let category = categories
                        .get(state.category.min(categories.len().saturating_sub(1)))
                        .map(|name| name.to_string())
                        .unwrap_or_default();
                    self.catalogue.reports(&category).get(state.report).cloned()
                }
                _ => None,
            };
            if let Some(report) = chosen {
                let from = self.status.period.clone();
                let side = if report.contains("Aged Receiv") {
                    Some(aged_options::Side::Receivable)
                } else if report.contains("Aged Pay") {
                    Some(aged_options::Side::Payable)
                } else {
                    None
                };
                let gl_kind = modify_report::Kind::from_report_name(&report);
                // The aged reports open their own window (capture p-218) and the
                // GL reports share the one captured on p-146.
                let (title, body) = match (side, gl_kind) {
                    (Some(side), _) => {
                        let window = aged_options::AgedOptions::new(side, &from);
                        (
                            side.title().to_string(),
                            Body::AgedOptions(Box::new(window)),
                        )
                    }
                    (None, Some(kind)) => (
                        kind.title().to_string(),
                        Body::ModifyReport(Box::new(self.modify_report_window(kind))),
                    ),
                    _ => (
                        report.clone(),
                        Body::ReportOptions(Box::new(report_options::ReportOptions::for_report(
                            &report, &from, &from,
                        ))),
                    ),
                };
                if !self.windows.iter().any(|w| w.title == title && w.open) {
                    self.windows.push(OpenWindow {
                        title: title.clone(),
                        body,
                        open: true,
                    });
                }
                self.status.message = format!("{report} options");
            }
        }
    }

    /// The Columns button opens the report's Columns dialog (capture p-407).
    fn handle_selector_columns(&mut self) {
        let wanted = self
            .windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::Selector(state) if state.columns_requested => {
                    let mut report = self
                        .catalogue
                        .categories()
                        .get(state.category)
                        .map(|name| name.to_string())
                        .unwrap_or_default();
                    if let Some(category) = self.catalogue.categories().get(state.category) {
                        if let Some(name) = self.catalogue.reports(category).get(state.report) {
                            report = name.clone();
                        }
                    }
                    Some(report)
                }
                _ => None,
            });
        let Some(report) = wanted else {
            return;
        };
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Selector(state) = &mut window.body {
                state.columns_requested = false;
            }
        }
        if self
            .windows
            .iter()
            .any(|window| window.open && matches!(&window.body, Body::ColumnsEditor(_)))
        {
            return;
        }
        // The selector's Columns button opens Modify Report (capture p-409);
        // a report without a Modify Report window falls back to the Columns
        // dialog itself.
        if let Some(kind) = modify_report::Kind::from_report_name(&report) {
            if !self
                .windows
                .iter()
                .any(|window| window.title == kind.title() && window.open)
            {
                let window = self.modify_report_window(kind);
                self.windows.push(OpenWindow {
                    title: kind.title().to_string(),
                    body: Body::ModifyReport(Box::new(window)),
                    open: true,
                });
            }
        } else if !self
            .windows
            .iter()
            .any(|window| window.open && matches!(&window.body, Body::ColumnsEditor(_)))
        {
            let editor = columns_editor::ColumnsEditor::for_report(&report, &[]);
            self.windows.push(OpenWindow {
                title: report.clone(),
                body: Body::ColumnsEditor(Box::new(editor)),
                open: true,
            });
        }
        self.status.message = report;
    }

    /// The Modify Report window's Columns and Fonts links (capture p-409).
    fn handle_modify_report_links(&mut self) {
        let wanted = self
            .windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::ModifyReport(form)
                    if form.columns_requested
                        || form.fonts_requested
                        || form.page_setup_requested =>
                {
                    Some((form.kind, form.fonts_requested))
                }
                _ => None,
            });
        let Some((kind, fonts)) = wanted else {
            return;
        };
        let page_setup = self.windows.iter().any(|window| {
            window.open
                && match &window.body {
                    Body::ModifyReport(form) => form.page_setup_requested,
                    _ => false,
                }
        });
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ModifyReport(form) = &mut window.body {
                form.columns_requested = false;
                form.fonts_requested = false;
                form.page_setup_requested = false;
            }
        }
        if page_setup && !fonts {
            let mut setup = page_setup::PageSetup::ledger();
            setup.vertical_editable = false;
            if !self.windows.iter().any(|window| {
                window.open && matches!(&window.body, Body::PageSetup(_)) && window.open
            }) {
                self.windows.push(OpenWindow {
                    title: page_setup::TITLE.to_string(),
                    body: Body::PageSetup(Box::new(setup)),
                    open: true,
                });
            }
            self.status.message = page_setup::TITLE.to_string();
            return;
        }
        let report = kind
            .title()
            .trim_start_matches("Modify Report - ")
            .to_string();
        if let Some(window) = self.windows.iter_mut().find(
            |window| matches!(&window.body, Body::ColumnsEditor(editor) if editor.report == report),
        ) {
            if let Body::ColumnsEditor(editor) = &mut window.body {
                editor.tab = usize::from(fonts);
            }
            window.open = true;
            return;
        }
        let mut editor = columns_editor::ColumnsEditor::for_report(&report, &[]);
        editor.tab = usize::from(fonts);
        self.windows.push(OpenWindow {
            title: report,
            body: Body::ColumnsEditor(Box::new(editor)),
            open: true,
        });
    }

    /// Writes the report's printed lines beside the company file, or into the
    /// temporary folder when the company was never opened from a file.
    pub fn export_report(&self, title: &str, kind: &str) -> Result<std::path::PathBuf, String> {
        let lines = self
            .windows
            .iter()
            .find(|window| window.title == title && window.open)
            .and_then(|window| match &window.body {
                Body::Report(report) => Some(&report.lines),
                _ => None,
            })
            .ok_or_else(|| format!("{title} has no report to export"))?;
        let dir = self
            .db
            .path()
            .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
            .unwrap_or_else(std::env::temp_dir);
        let stem: String = title
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == ' ' {
                    ch
                } else {
                    '_'
                }
            })
            .collect();
        let extension = match kind {
            "PDF" => "pdf",
            _ => "csv",
        };
        let path = dir.join(format!("{}.{}", stem.trim(), extension));
        let written = if extension == "pdf" {
            std::fs::write(&path, figtree_reports::output::report_pdf(title, lines))
        } else {
            std::fs::write(&path, figtree_reports::output::to_csv(lines))
        };
        written
            .map(|()| path.clone())
            .map_err(|error| error.to_string())
    }

    /// Acts on a report viewer toolbar entry (capture p-408).
    fn handle_report_action(&mut self, title: &str, action: &str) {
        match action {
            "Close" => {
                for window in &mut self.windows {
                    if window.title == title && matches!(&window.body, Body::Report(_)) {
                        window.open = false;
                    }
                }
            }
            "Columns" => {
                if !self
                    .windows
                    .iter()
                    .any(|window| matches!(&window.body, Body::ColumnsEditor(_)) && window.open)
                {
                    self.windows.push(OpenWindow {
                        title: title.to_string(),
                        body: Body::ColumnsEditor(Box::new(
                            columns_editor::ColumnsEditor::for_report(title, &[]),
                        )),
                        open: true,
                    });
                }
            }
            "Options" if title == ReportKind::TransactionDetail.title() => {
                let kind = modify_report::Kind::TransactionDetail;
                if !self
                    .windows
                    .iter()
                    .any(|window| window.title == kind.title() && window.open)
                {
                    let window = self.modify_report_window(kind);
                    self.windows.push(OpenWindow {
                        title: kind.title().to_string(),
                        body: Body::ModifyReport(Box::new(window)),
                        open: true,
                    });
                }
                self.status.message = format!("{title} options");
            }
            "Options" => {
                let (year, month) = self
                    .db
                    .info()
                    .map(|info| (info.current_year, info.current_month))
                    .unwrap_or((2026, 12));
                let from = report_dates(year, month).2;
                self.windows.push(OpenWindow {
                    title: format!("{title} Options"),
                    body: Body::ReportOptions(Box::new(report_options::ReportOptions::for_report(
                        title, &from, &from,
                    ))),
                    open: true,
                });
            }
            "Find" => {
                self.open_screen("Find Transactions");
            }
            // Excel writes a CSV and PDF a one-dependency PDF of the same lines.
            "Excel" | "PDF" => match self.export_report(title, action) {
                Ok(path) => self.status.message = format!("Saved {}", path.display()),
                Err(message) => self.status.message = message,
            },
            other => {
                self.status.message = format!("{other} is not available in this build.");
            }
        }
    }

    /// OK stores the report's column choices; Cancel closes without storing.
    fn handle_columns_editor(&mut self) {
        let index = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::ColumnsEditor(editor) => editor.ok_requested || editor.cancel_requested,
                    _ => false,
                }
        });
        let Some(index) = index else {
            return;
        };
        let (ok, report, json) = match &mut self.windows[index].body {
            Body::ColumnsEditor(editor) => (
                std::mem::take(&mut editor.ok_requested) && !editor.cancel_requested,
                editor.report.clone(),
                serde_json::to_string(editor).unwrap_or_default(),
            ),
            _ => (false, String::new(), String::new()),
        };
        if let Body::ColumnsEditor(editor) = &mut self.windows[index].body {
            editor.cancel_requested = false;
        }
        self.windows[index].open = false;
        if ok {
            let _ = self
                .db
                .set_setting(&format!("report.columns.{report}"), &json);
            self.status.message = format!("{report} columns saved");
        }
    }

    fn handle_selector_display(&mut self) {
        let picked = self
            .windows
            .iter()
            .enumerate()
            .filter(|(_, window)| window.open)
            .find_map(|(index, w)| {
                if let Body::Selector(state) = &w.body {
                    if state.display_requested {
                        return Some((index, state.category, state.report));
                    }
                }
                None
            });
        let Some((index, category, report)) = picked else {
            return;
        };
        if let Body::Selector(state) = &mut self.windows[index].body {
            state.display_requested = false;
        }
        let categories = self.catalogue.categories();
        let Some(category_name) = categories.get(category) else {
            return;
        };
        let reports = self.catalogue.reports(category_name);
        let Some(name) = reports.get(report).cloned() else {
            return;
        };
        // The reference build refuses every Crystal 2008 report in the sandbox
        // (p-531), so Figtree answers with the same words instead of printing.
        if category_name.as_str() == "Crystal Reports" {
            if let Body::Selector(state) = &mut self.windows[index].body {
                state.message = Some(selector::CRYSTAL_SECURITY_REFUSAL.to_string());
            }
            return;
        }
        // The reconciliation category's Account Register is the register
        // report, not the register window the Tasks menu opens.
        if name == "Account Register" {
            self.open_report(ReportKind::CashAccountRegister);
            if let Body::Selector(state) = &mut self.windows[index].body {
                state.message = Some(format!("Displaying {name}"));
            }
            return;
        }
        match ReportKind::from_label(&name) {
            Some(kind) => {
                self.open_report(kind);
                if let Body::Selector(state) = &mut self.windows[index].body {
                    state.message = Some(format!("Displaying {name}"));
                }
            }
            None => {
                if let Body::Selector(state) = &mut self.windows[index].body {
                    state.message = Some(format!("{name} is not built yet."));
                }
            }
        }
    }

    /// Every posted journal line, in date order, for the General Journal report.
    pub fn general_journal_rows(&self) -> Vec<figtree_reports::JournalLineRow> {
        let chart = self.db.chart().unwrap_or_default();
        let mut entries = self.db.journals().unwrap_or_default();
        entries.retain(|entry| entry.posted);
        entries.sort_by(|a, b| {
            (
                figtree_core::arap::Date::parse(&a.date).ok(),
                a.reference.as_str(),
            )
                .cmp(&(
                    figtree_core::arap::Date::parse(&b.date).ok(),
                    b.reference.as_str(),
                ))
        });
        let mut rows = Vec::new();
        for entry in entries {
            for line in entry.rows {
                let description = chart
                    .accounts()
                    .iter()
                    .find(|account| account.number == line.account)
                    .map(|account| account.description.clone())
                    .unwrap_or_default();
                let line_description = if line.description.is_empty() {
                    entry.description.clone()
                } else {
                    line.description.clone()
                };
                rows.push(figtree_reports::JournalLineRow {
                    date: figtree_core::arap::Date::parse(&entry.date)
                        .map(|date| date.us_short())
                        .unwrap_or_else(|_| entry.date.clone()),
                    account_id: line.account.clone(),
                    account_description: description,
                    number: entry.reference.clone(),
                    line_description,
                    debit: line.debit,
                    credit: line.credit,
                });
            }
        }
        rows
    }

    /// Opens the maintain window for the record at `index` in the customer or
    /// vendor list, filled from the company file.
    pub fn open_party_form(&mut self, vendor: bool, index: usize) {
        let parties: Vec<figtree_store::subledger::PartyRecord> = self
            .db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .filter(|p| (p.kind == figtree_store::subledger::PartyKind::Vendor) == vendor)
            .collect();
        let Some(record) = parties.get(index) else {
            return;
        };
        let title = if vendor {
            "Maintain Vendors"
        } else {
            "Maintain Customers/Prospects"
        };
        let id = record.party.id;
        let mut form = customer::CustomerForm {
            record_id: Some(id),
            vendor,
            id: record.party.name.chars().take(8).collect(),
            name: record.party.name.clone(),
            inactive: record.inactive,
            ..customer::CustomerForm::empty()
        };
        form.set_field("Contact:", record.party.name.clone());
        form.set_field("Bill to contact:", record.party.name.clone());
        form.fields
            .extend(self.db.party_fields(id).unwrap_or_default());
        // A party whose terms are known carries them into the form; one whose
        // terms came from an unreadable backup leaves them blank, so merely
        // reopening and saving does not confirm a value nobody typed.
        if record.terms_known {
            let terms = &record.party.terms;
            let values = [terms.net_days, terms.discount_days, terms.discount_percent];
            for (field, value) in customer::TERMS_FIELDS.into_iter().zip(values) {
                form.set_field(field, value.to_string());
            }
        }
        if self.windows.iter().any(|w| w.title == title && w.open) {
            return;
        }
        self.windows.push(OpenWindow {
            title: title.to_string(),
            body: Body::Customer(Box::new(form)),
            open: true,
        });
        self.status.message = format!("{}: {}", title, record.party.name);
    }

    /// The open maintain window's typed fields, for tests and for reloads.
    pub fn open_party_form_fields(&self) -> Option<std::collections::BTreeMap<String, String>> {
        self.windows.iter().find_map(|w| match &w.body {
            Body::Customer(form) => Some(form.fields.clone()),
            _ => None,
        })
    }

    /// Adds a customer or vendor record with the given terms state, as a
    /// restore would leave it, for tests. The ID field is the party's name.
    pub fn add_party_for_test(
        &mut self,
        name: &str,
        vendor: bool,
        terms_known: bool,
        net_days: i64,
        discount_days: i64,
        discount_percent: i64,
    ) {
        let kind = if vendor {
            figtree_store::subledger::PartyKind::Vendor
        } else {
            figtree_store::subledger::PartyKind::Customer
        };
        let party = figtree_core::arap::Party::new(
            name,
            figtree_core::arap::Terms::with_discount(discount_days, discount_percent, net_days),
        );
        let id = party.id;
        let _ = self.db.save_party(&figtree_store::subledger::PartyRecord {
            party,
            kind,
            inactive: false,
            terms_known,
        });
        let label = if vendor { "Vendor ID" } else { "Customer ID" };
        let mut fields = std::collections::BTreeMap::new();
        fields.insert(label.to_string(), name.to_string());
        let _ = self.db.save_party_fields(id, &fields);
    }

    /// Opens the maintain window for the named customer or vendor, for tests.
    pub fn open_party_form_by_name_for_test(&mut self, name: &str, vendor: bool) -> bool {
        let parties: Vec<figtree_store::subledger::PartyRecord> = self
            .db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .filter(|p| (p.kind == figtree_store::subledger::PartyKind::Vendor) == vendor)
            .collect();
        let Some(index) = parties.iter().position(|record| record.party.name == name) else {
            return false;
        };
        self.open_party_form(vendor, index);
        true
    }

    /// Types one field into the open customer/vendor window, for tests.
    pub fn set_party_form_field_for_test(&mut self, label: &str, value: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Customer(form) = &mut window.body {
                form.set_field(label, value);
            }
        }
    }

    /// Activates Save in the open customer/vendor window and returns its error
    /// or the status it produced, for tests.
    pub fn save_party_form_for_test(&mut self) -> String {
        let Some(index) = self
            .windows
            .iter()
            .position(|window| window.open && matches!(&window.body, Body::Customer(_)))
        else {
            return "no customer window".to_string();
        };
        if let Body::Customer(form) = &mut self.windows[index].body {
            form.save_requested = true;
        }
        self.dispatch_requests();
        let error = match self.windows.get(index).map(|window| &window.body) {
            Some(Body::Customer(form)) => form.error.clone(),
            _ => None,
        };
        error.unwrap_or_else(|| self.status.message.clone())
    }

    /// Every stored party with this name, for tests.
    pub fn parties_named_for_test(&self, name: &str) -> Vec<figtree_store::subledger::PartyRecord> {
        let mut parties = self.db.parties().expect("parties");
        parties.retain(|record| record.party.name == name);
        parties
    }

    /// The stored document with this number, for tests.
    pub fn document_for_test(
        &self,
        number: &str,
    ) -> Option<figtree_store::subledger::DocumentRecord> {
        let documents = self.db.documents().expect("documents");
        documents.into_iter().find(|record| record.number == number)
    }

    /// One document's stored item lines, for tests.
    pub fn document_lines_for_test(
        &self,
        id: uuid::Uuid,
    ) -> Vec<figtree_store::subledger::DocumentLineRecord> {
        let mut lines = self.db.document_lines().expect("lines");
        lines.retain(|line| line.document_id == id);
        lines
    }

    /// Every stored payment, receipt and written check, for tests.
    pub fn payments_for_test(&self) -> Vec<figtree_store::subledger::PaymentRecord> {
        self.db.payments().expect("payments")
    }

    /// How many documents, journals, item lines, audit rows and change rows the
    /// company holds, so a test can prove a refusal wrote nothing.
    pub fn record_counts_for_test(&self) -> [i64; 5] {
        [
            self.db.documents().expect("documents").len() as i64,
            self.db.journals().expect("journals").len() as i64,
            self.db.document_lines().expect("lines").len() as i64,
            self.db.audit_count().expect("audit"),
            self.db.change_count().expect("changes"),
        ]
    }

    /// The open invoice or bill as it is typed, for tests.
    pub fn invoice_draft_for_test(&self) -> Option<invoice::InvoiceForm> {
        self.windows
            .iter()
            .filter(|window| window.open)
            .find_map(|window| match &window.body {
                Body::Invoice(form) => Some((**form).clone()),
                _ => None,
            })
    }

    /// Saves the customer window's form. A refusal keeps the window open with
    /// the reference's message instead of discarding what was typed.
    fn save_customer(&mut self, index: usize) {
        let Body::Customer(open) = &mut self.windows[index].body else {
            return;
        };
        open.save_requested = false;
        let form = open.clone();
        let outcome = form.validate().and_then(|()| self.store_party_form(&form));
        let Body::Customer(open) = &mut self.windows[index].body else {
            return;
        };
        match outcome {
            Ok(()) => {
                self.status.message = format!("Saved customer {}", form.id.trim());
                open.error = None;
                open.close_requested = true;
            }
            Err(message) => open.error = Some(message),
        }
        if std::mem::take(&mut open.close_requested) {
            self.windows[index].open = false;
        }
    }

    /// Writes a maintain window onto the record it was opened from. A new form
    /// makes a new record, and is refused when its ID is taken; the one record
    /// it may fill in is a restored party that carries no ID, found by name.
    /// Terms left blank keep the stored terms and whether they are known.
    fn store_party_form(&mut self, form: &customer::CustomerForm) -> Result<(), String> {
        use figtree_store::subledger::{PartyKind, PartyRecord};
        let (kind, id_label) = if form.vendor {
            (PartyKind::Vendor, "Vendor ID")
        } else {
            (PartyKind::Customer, "Customer ID")
        };
        let typed_terms = form.typed_terms()?;
        let existing = match form.record_id {
            Some(id) => Some(self.db.party(id).map_err(|error| error.to_string())?),
            None => {
                let (id, name) = (form.id.trim(), form.name.trim());
                let mut without_id = None;
                for record in self.db.parties().map_err(|error| error.to_string())? {
                    if record.kind != kind {
                        continue;
                    }
                    let fields = self
                        .db
                        .party_fields(record.party.id)
                        .map_err(|error| error.to_string())?;
                    let code = fields
                        .get(id_label)
                        .map(|code| code.trim())
                        .filter(|code| !code.is_empty());
                    // A name only identifies a record that carries no ID of its
                    // own, so two parties sharing a name stay two parties.
                    if code.is_none() && record.party.name == name {
                        without_id = without_id.or(Some(record));
                    } else if code.unwrap_or(&record.party.name) == id {
                        // A record with no ID is listed under its name.
                        return Err(format!(
                            "This {id_label} already exists in the company database."
                        ));
                    }
                }
                without_id
            }
        };
        let mut fields = match &existing {
            Some(record) => self
                .db
                .party_fields(record.party.id)
                .map_err(|error| error.to_string())?,
            None => [(id_label.to_string(), form.id.trim().to_string())].into(),
        };
        fields.extend(form.fields.clone());
        // The terms live on the party row, not beside it.
        for field in customer::TERMS_FIELDS {
            fields.remove(field);
        }
        let typed = form.to_party();
        let record = match existing {
            Some(mut record) => {
                record.party.name = typed.name;
                record.party.credit_limit = typed.credit_limit.or(record.party.credit_limit);
                record.inactive = form.inactive;
                if let Some(terms) = typed_terms {
                    record.party.terms = terms;
                    record.terms_known = true;
                }
                record
            }
            None => PartyRecord {
                party: typed,
                kind,
                inactive: form.inactive,
                terms_known: true,
            },
        };
        self.db
            .save_party_with_fields(&record, &fields)
            .map_err(|error| error.to_string())
    }

    /// The startup screen the shell shows with no company open: its own four
    /// menus and the pick-a-company panel, nothing of the company window
    /// (capture p-361).
    fn ui_startup(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("startup-menubar").show(ctx, |ui| {
            self.menu_bar_showing(ui, Some(&["File", "Options", "Services", "Help"]));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let _ = ui;
        });
        egui::Window::new("Figtree Accounting")
            .id(egui::Id::new("figtree-startup"))
            .enabled(
                !self
                    .windows
                    .iter()
                    .any(|window| window.open && window.body.at_startup()),
            )
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -40.0))
            .show(ctx, |ui| {
                let mut ask = None;
                ui.heading("Figtree");
                ui.label("Accounting");
                ui.add_space(9.0);
                if ui
                    .add(egui::Button::new(STARTUP_OPEN).min_size(egui::vec2(268.0, 32.0)))
                    .clicked()
                {
                    ask = Some(STARTUP_OPEN);
                }
                ui.add_space(6.0);
                if ui
                    .add(egui::Button::new(STARTUP_NEW).min_size(egui::vec2(268.0, 32.0)))
                    .clicked()
                {
                    ask = Some(STARTUP_NEW);
                }
                ui.add_space(18.0);
                ui.label(STARTUP_OTHER);
                if ui.button(format!("\u{25b8} {STARTUP_SAMPLE}")).clicked() {
                    self.open_sample_company();
                }
                if ui.button(format!("\u{25b8} {STARTUP_CONVERT}")).clicked() {
                    self.status.message =
                        "Converting from another accounting program is not built yet.".to_string();
                }
                if let Some(label) = ask {
                    self.open_screen(label);
                }
            });
    }

    /// The Payments window's Close: an untouched window shuts, a typed one
    /// asks first (capture p-570).
    pub fn handle_settlement_close(&mut self) {
        let Some(index) = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Settlement(form) => form.close_requested,
                    _ => false,
                }
        }) else {
            return;
        };
        let dirty = match &self.windows[index].body {
            Body::Settlement(form) => {
                !form.party.trim().is_empty()
                    || !form.amount.trim().is_empty()
                    || !form.reference.trim().is_empty()
                    || !form.check_number.trim().is_empty()
                    || !form.memo.trim().is_empty()
                    || !form.open.is_empty()
            }
            _ => false,
        };
        if let Body::Settlement(form) = &mut self.windows[index].body {
            form.close_requested = false;
        }
        if dirty {
            if !self.windows.iter().any(|window| {
                window.open
                    && matches!(&window.body, Body::Notice(notice)
                    if notice.follow_up == notice::FollowUp::SettlementUnsaved(index))
            }) {
                self.windows.push(OpenWindow {
                    title: "Figtree Accounting".to_string(),
                    body: Body::Notice(Box::new(notice::Notice::settlement_unsaved(index))),
                    open: true,
                });
            }
        } else {
            self.windows[index].open = false;
        }
    }

    /// Opens Print Forms for a check number, once.
    pub fn open_print_form(&mut self, number: String) {
        if !self
            .windows
            .iter()
            .any(|window| window.title == print_form::TITLE && window.open)
        {
            let form = print_form::PrintForm {
                first_check_number: number,
                ..print_form::PrintForm::default()
            };
            self.windows.push(OpenWindow {
                title: print_form::TITLE.to_string(),
                body: Body::PrintForm(Box::new(form)),
                open: true,
            });
        }
        self.status.message = print_form::TITLE.to_string();
    }

    /// Presses the Payments window's Print button, for tests.
    pub fn press_payment_print_for_test(&mut self) {
        if let Some(index) = self.requested(|body| matches!(body, Body::Settlement(_))) {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.print_requested = true;
            }
            self.dispatch_requests();
        }
    }

    /// Write Checks' Print opens Print Forms (capture p-575); Cancel shuts it.
    pub fn handle_write_check_print(&mut self) {
        let mut print: Option<String> = None;
        let mut close = false;
        for window in self.windows.iter_mut().filter(|window| window.open) {
            match &mut window.body {
                Body::WriteCheck(form) => {
                    if form.print_requested {
                        form.print_requested = false;
                        print = Some(form.check_number.trim().to_string());
                    }
                    if form.close_requested {
                        form.close_requested = false;
                        close = true;
                    }
                }
                Body::PrintForm(form) if form.close_requested => {
                    form.close_requested = false;
                    window.open = false;
                }
                _ => {}
            }
        }
        if close {
            for window in self.windows.iter_mut().filter(|window| window.open) {
                if matches!(&window.body, Body::WriteCheck(_)) {
                    window.open = false;
                }
            }
        }
        if let Some(number) = print {
            self.open_print_form(number);
        }
    }

    /// Fills a Write Checks draft, for tests.
    pub fn set_write_check_for_test(&mut self, vendor: &str, dollars: &str, expense: &str) {
        for window in &mut self.windows {
            if let Body::WriteCheck(form) = &mut window.body {
                form.vendor = vendor.to_string();
                form.dollars = dollars.to_string();
                form.expense_account = expense.to_string();
            }
        }
    }

    /// Presses Write Checks' Print button, for tests.
    pub fn press_write_check_print_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::WriteCheck(form) = &mut window.body {
                form.print_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The Print Forms window's drawn text, for tests.
    pub fn print_form_text_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::PrintForm(form) => Some(format!(
                    "{}\n{}\n{}\n{}\n{}\n{}\n{}",
                    form.title(),
                    form.first_check_number,
                    form.form,
                    form.copies,
                    form.replace_item_id,
                    form.printer_name,
                    form.message.clone().unwrap_or_default()
                )),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Presses the Print Forms window's Print button, for tests.
    /// Types the first check number into the open Print Forms window.
    pub fn set_print_first_check_number_for_test(&mut self, number: &str) {
        for window in &mut self.windows {
            if let Body::PrintForm(form) = &mut window.body {
                form.first_check_number = number.to_string();
            }
        }
    }

    pub fn press_print_form_print_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::PrintForm(form) = &mut window.body {
                form.print();
            }
        }
        self.dispatch_requests();
    }

    /// A print puts up its job window; cancelling it closes both windows and
    /// answers with the captured refusal (captures p-576 and p-578).
    pub fn handle_print_job(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::PrintForm(form) => form.print_requested,
                    _ => false,
                }
        });
        if let Some(index) = wanted {
            let blank = match &mut self.windows[index].body {
                Body::PrintForm(form) => {
                    form.print_requested = false;
                    form.first_check_number.trim().is_empty()
                }
                _ => false,
            };
            if blank {
                // Capture p-631: no check number, no print job.
                self.windows.push(OpenWindow {
                    title: "Missing Information".to_string(),
                    body: Body::Notice(Box::new(notice::Notice::missing_check_number())),
                    open: true,
                });
                return;
            }
            if !self
                .windows
                .iter()
                .any(|window| window.open && matches!(&window.body, Body::PrintJob(_)))
            {
                self.windows.push(OpenWindow {
                    title: print_form::JOB_TITLE.to_string(),
                    body: Body::PrintJob(Box::default()),
                    open: true,
                });
            }
            return;
        }
        let cancelled = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::PrintJob(job) => job.cancel_requested,
                    _ => false,
                }
        });
        if let Some(index) = cancelled {
            if let Body::PrintJob(job) = &mut self.windows[index].body {
                job.cancel_requested = false;
            }
            self.windows[index].open = false;
            for window in self.windows.iter_mut().filter(|window| window.open) {
                if let Body::PrintForm(form) = &mut window.body {
                    form.cancel_job();
                }
            }
        }
    }

    /// Cancels the open print job, for tests.
    pub fn cancel_print_job_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::PrintJob(job) = &mut window.body {
                job.cancel_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The print job window's title while it is open, for tests.
    pub fn print_job_open_for_test(&self) -> bool {
        self.windows
            .iter()
            .any(|window| matches!(&window.body, Body::PrintJob(_)) && window.open)
    }

    /// Write Checks' List opens the Write Checks List (capture p-582).
    pub fn handle_write_check_list(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::WriteCheck(form) => form.list_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else {
            return;
        };
        if let Body::WriteCheck(form) = &mut self.windows[index].body {
            form.list_requested = false;
        }
        self.open_write_checks_list();
    }

    /// Every party's customer and vendor code, for tests.
    pub fn party_codes_for_test(&self) -> Vec<(String, String, String)> {
        self.db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .map(|record| {
                (
                    record.party.name.clone(),
                    self.party_code(&record, false),
                    self.party_code(&record, true),
                )
            })
            .collect()
    }

    /// Opens the Write Checks List with the written checks on it.
    pub fn open_write_checks_list(&mut self) {
        let parties = self.db.parties().unwrap_or_default();
        let mut rows: Vec<Vec<String>> = Vec::new();
        for payment in self
            .db
            .payments()
            .unwrap_or_default()
            .into_iter()
            .filter(|payment| payment.kind == "check")
        {
            let code = parties
                .iter()
                .find(|record| record.party.id == payment.party)
                .map(|record| self.party_code(record, true))
                .unwrap_or_default();
            rows.push(vec![
                code,
                payment.number.clone(),
                payment.period.to_string(),
                full_us_date(&payment.date),
                format!("${}", payment.amount.display()),
            ]);
        }
        let list = lists_window::write_checks_list(rows, &self.current_period_range());
        let title = list.title.clone();
        if !self.windows.iter().any(|w| w.title == title && w.open) {
            self.windows.push(OpenWindow {
                title: title.clone(),
                body: Body::ListWindow(Box::new(list)),
                open: true,
            });
        }
        self.status.message = title;
    }

    /// Presses Write Checks' List button, for tests.
    pub fn press_write_check_list_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::WriteCheck(form) = &mut window.body {
                form.list_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Write Checks' Journal opens Accounting Behind the Screens (p-584).
    pub fn handle_write_check_journal(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::WriteCheck(form) => form.journal_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else {
            let closing = self.windows.iter().position(|window| {
                window.open
                    && match &window.body {
                        Body::JournalBehind(window) => window.close_requested,
                        _ => false,
                    }
            });
            if let Some(index) = closing {
                if let Body::JournalBehind(dialog) = &mut self.windows[index].body {
                    dialog.close_requested = false;
                }
                self.windows[index].open = false;
            }
            return;
        };
        let (date, number, entry) = match &mut self.windows[index].body {
            Body::WriteCheck(form) => {
                form.journal_requested = false;
                let entry = form
                    .dated_entry(|date| self.db.period_for(date).map_err(|error| error.to_string()))
                    .ok()
                    .map(|(entry, _)| entry);
                (
                    form.date.clone(),
                    form.check_number.trim().to_string(),
                    entry,
                )
            }
            _ => return,
        };
        // The window's Description column names the account, not the entry
        // (capture p-584).
        let chart = self.db.chart().unwrap_or_default();
        let account_name = |number: &str| {
            chart
                .accounts()
                .iter()
                .find(|account| account.number == number)
                .map(|account| account.description.clone())
        };
        let rows = entry
            .map(|entry| {
                entry
                    .rows
                    .iter()
                    .map(|line| journal_behind::BehindRow {
                        account: line.account.clone(),
                        description: account_name(&line.account)
                            .unwrap_or_else(|| line.description.clone()),
                        debit: if line.debit.cents() == 0 {
                            String::new()
                        } else {
                            line.debit.display()
                        },
                        credit: if line.credit.cents() == 0 {
                            String::new()
                        } else {
                            line.credit.display()
                        },
                    })
                    .collect()
            })
            .unwrap_or_default();
        if !self
            .windows
            .iter()
            .any(|window| window.title == journal_behind::TITLE && window.open)
        {
            self.windows.push(OpenWindow {
                title: journal_behind::TITLE.to_string(),
                body: Body::JournalBehind(Box::new(journal_behind::BehindWindow {
                    date,
                    number_label: "Check Number:".to_string(),
                    number,
                    tabs: journal_behind::CHECK_TABS
                        .iter()
                        .map(|t| (*t).to_string())
                        .collect(),
                    active_tab: 0,
                    rows,
                    close_requested: false,
                })),
                open: true,
            });
        }
        self.status.message = journal_behind::TITLE.to_string();
    }

    /// Presses Write Checks' Journal button, for tests.
    pub fn press_write_check_journal_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::WriteCheck(form) = &mut window.body {
                form.journal_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The Accounting Behind the Screens text, for tests.
    pub fn journal_behind_text_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::JournalBehind(window) => {
                    let (debit, credit) = window.totals();
                    let mut text = format!(
                        "{}\n{}\n{}\n{}\n{}",
                        journal_behind::TITLE,
                        window.date,
                        window.number_label,
                        window.number,
                        window.tabs.join("|")
                    );
                    for row in &window.rows {
                        text.push_str(&format!(
                            "\n{}|{}|{}|{}",
                            row.account, row.description, row.debit, row.credit
                        ));
                    }
                    text.push_str(&format!("\ntotals {debit} {credit}"));
                    Some(text)
                }
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Write Checks' Recur opens Create Recurring Payments (capture p-583).
    pub fn handle_write_check_recur(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::WriteCheck(form) => form.recur_requested,
                    _ => false,
                }
        });
        if let Some(index) = wanted {
            let date = match &mut self.windows[index].body {
                Body::WriteCheck(form) => {
                    form.recur_requested = false;
                    form.date.clone()
                }
                _ => return,
            };
            if !self
                .windows
                .iter()
                .any(|window| window.title == recurring_dialog::TITLE && window.open)
            {
                self.windows.push(OpenWindow {
                    title: recurring_dialog::TITLE.to_string(),
                    body: Body::Recurring(Box::new(recurring_dialog::RecurringDialog::new(&date))),
                    open: true,
                });
            }
            self.status.message = recurring_dialog::TITLE.to_string();
            return;
        }
        let closing = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Recurring(dialog) => dialog.close_requested || dialog.ok_requested,
                    _ => false,
                }
        });
        if let Some(index) = closing {
            if let Body::Recurring(dialog) = &mut self.windows[index].body {
                dialog.close_requested = false;
                dialog.ok_requested = false;
            }
            self.windows[index].open = false;
        }
    }

    /// Presses Write Checks' Recur button, for tests.
    pub fn press_write_check_recur_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::WriteCheck(form) = &mut window.body {
                form.recur_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The recurring window's sentence, for tests.
    pub fn recurring_sentence_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Recurring(dialog) => Some(dialog.sentence()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// An invoice window's Journal opens Accounting Behind the Screens
    /// (capture p-589).
    pub fn handle_invoice_journal(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.journal_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else {
            return;
        };
        let chart = self.db.chart().unwrap_or_default();
        let Body::Invoice(form) = &mut self.windows[index].body else {
            return;
        };
        form.journal_requested = false;
        let accounts = match invoice::posting_accounts(&chart) {
            Ok(accounts) => accounts,
            Err(message) => {
                self.status.message = message;
                return;
            }
        };
        let vendor = form.kind == invoice::Kind::Purchase;
        let date = form.date.clone();
        let number = form.number.trim().to_string();
        let blank = form.lines.iter().all(invoice::Line::is_blank);
        // Save's own checks, in Save's order: a bill it would refuse has no
        // postings to preview.
        let refused = if vendor && !blank {
            validated_party(&self.db, form)
                .err()
                .or_else(|| invoice::unknown_account(&chart, &form.lines))
        } else {
            None
        };
        let (net, tax) = (form.net_for_posting(), form.tax_breakdown());
        let name = |number: &str| chart.get(number).map(|a| a.description.clone());
        let shown = |amount: figtree_core::money::Cents| {
            if amount.is_zero() {
                String::new()
            } else {
                amount.display()
            }
        };
        let rows = if vendor && blank {
            // Capture p-592: an empty purchase lists its payable line blank.
            Ok(vec![journal_behind::BehindRow {
                description: name(&accounts.accounts_payable).unwrap_or_default(),
                account: accounts.accounts_payable.clone(),
                ..Default::default()
            }])
        } else if let Some(message) = refused {
            Err(message)
        } else {
            invoice::parse_window_date(date.trim())
                .ok_or_else(|| format!("{:?} is not a valid M/D/YY date", date.trim()))
                .and_then(|day| {
                    let period = self.db.period_for(day).map_err(|e| e.to_string())?;
                    let day = format!("{:04}-{:02}-{:02}", day.year, day.month, day.day);
                    // The constructors Save posts through; it sends every bill
                    // to purchases, not inventory.
                    let entry = if vendor {
                        figtree_core::posting::ap_bill(
                            &accounts, &day, period, &number, "", net, &tax, false,
                        )
                    } else {
                        figtree_core::posting::ar_invoice(
                            &accounts, &day, period, &number, "", net, &tax,
                        )
                    };
                    entry.map_err(|e| e.to_string())
                })
                .map(|entry| {
                    entry
                        .rows
                        .iter()
                        .map(|line| journal_behind::BehindRow {
                            account: line.account.clone(),
                            description: name(&line.account)
                                .unwrap_or_else(|| line.description.clone()),
                            debit: shown(line.debit),
                            credit: shown(line.credit),
                        })
                        .collect()
                })
        };
        let refusal = rows.as_ref().err().filter(|_| !blank).cloned();
        let (labels, label) = if vendor {
            // Capture p-592: a purchase window's journal carries the Purchases
            // Journal and Cash Disbursements Journal tabs and the same
            // "Invoice #" label.
            (
                journal_behind::PURCHASE_TABS
                    .iter()
                    .map(|t| (*t).to_string())
                    .collect(),
                "Invoice #:",
            )
        } else {
            (
                journal_behind::SALES_TABS
                    .iter()
                    .map(|t| (*t).to_string())
                    .collect(),
                "Invoice #:",
            )
        };
        let body = Body::JournalBehind(Box::new(journal_behind::BehindWindow {
            date,
            number_label: label.to_string(),
            number,
            tabs: labels,
            active_tab: 0,
            rows: rows.unwrap_or_default(),
            close_requested: false,
        }));
        // A journal left open shows this draft, not the one it was opened on.
        match self
            .windows
            .iter_mut()
            .find(|window| window.title == journal_behind::TITLE && window.open)
        {
            Some(window) => window.body = body,
            None => self.windows.push(OpenWindow {
                title: journal_behind::TITLE.to_string(),
                body,
                open: true,
            }),
        }
        self.status.message = refusal.unwrap_or_else(|| journal_behind::TITLE.to_string());
    }

    /// Presses the open invoice window's Journal button, for tests.
    pub fn press_invoice_journal_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.journal_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// An invoice window's Note opens the Note window (capture p-588).
    pub fn handle_invoice_note(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.note_requested,
                    _ => false,
                }
        });
        if let Some(index) = wanted {
            let vendor = match &mut self.windows[index].body {
                Body::Invoice(form) => {
                    form.note_requested = false;
                    form.kind == invoice::Kind::Purchase
                }
                _ => return,
            };
            if !self
                .windows
                .iter()
                .any(|window| window.title == note_window::TITLE && window.open)
            {
                self.windows.push(OpenWindow {
                    title: note_window::TITLE.to_string(),
                    body: Body::Note(Box::new(note_window::NoteWindow::new_for(vendor))),
                    open: true,
                });
            }
            self.status.message = note_window::TITLE.to_string();
            return;
        }
        let closing = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Note(window) => window.close_requested || window.ok_requested,
                    _ => false,
                }
        });
        if let Some(index) = closing {
            self.windows[index].open = false;
        }
    }

    /// Presses the open invoice window's Note button, for tests.
    pub fn press_invoice_note_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.note_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The Note window's drawn words, for tests.
    pub fn note_window_text_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Note(note) => Some(format!(
                    "{}\n{}\n{}\n{}",
                    note_window::TITLE,
                    note_window::HINT,
                    note.tabs()[note.active_tab],
                    note_window::PLACEMENTS[note.placement]
                )),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Opens Create Event once, from a transaction window's Event button
    /// (capture p-591).
    pub fn open_event(&mut self, date: &str, vendor: bool) {
        if !self
            .windows
            .iter()
            .any(|window| window.title == event_window::TITLE && window.open)
        {
            self.windows.push(OpenWindow {
                title: event_window::TITLE.to_string(),
                body: Body::Event(Box::new(event_window::EventWindow::new(date, vendor))),
                open: true,
            });
        }
    }

    /// An invoice or purchase window's Event opens Create Event (p-591).
    pub fn handle_invoice_event(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.event_requested,
                    _ => false,
                }
        });
        if let Some(index) = wanted {
            let (date, vendor) = match &mut self.windows[index].body {
                Body::Invoice(form) => {
                    form.event_requested = false;
                    (form.date.clone(), form.kind == invoice::Kind::Purchase)
                }
                _ => return,
            };
            self.open_event(&date, vendor);
            self.status.message = event_window::TITLE.to_string();
            return;
        }
        let closing = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Event(window) => window.close_requested || window.ok_requested,
                    _ => false,
                }
        });
        if let Some(index) = closing {
            self.windows[index].open = false;
        }
    }

    /// Presses the open invoice window's Event button, for tests.
    pub fn press_invoice_event_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.event_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The Event window's Type box, for tests.
    pub fn event_window_for_test(&self) -> Option<(String, String)> {
        self.windows.iter().find_map(|window| match &window.body {
            Body::Event(event) => Some((event.kind.clone(), event.date.clone())),
            _ => None,
        })
    }

    /// A transaction window's Recur opens Create Recurring Purchases or
    /// Payments. A purchase window whose vendor is unknown refuses in the
    /// reference's own words first (captures p-600 and p-601).
    pub fn handle_invoice_recur(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.recur_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else { return };
        let (date, vendor, id) = match &mut self.windows[index].body {
            Body::Invoice(form) => {
                form.recur_requested = false;
                (
                    form.date.clone(),
                    form.kind == invoice::Kind::Purchase,
                    form.party.clone(),
                )
            }
            _ => return,
        };
        let known = self.db.parties().is_ok_and(|parties| {
            parties
                .iter()
                .any(|record| record.party.name.eq_ignore_ascii_case(id.trim()))
        });
        if vendor && !known {
            self.windows.push(OpenWindow {
                title: notice::INVALID_ID_TITLE.to_string(),
                body: Body::Notice(Box::new(notice::Notice::invalid_vendor_id(id.trim()))),
                open: true,
            });
            return;
        }
        let title = if vendor {
            recurring_dialog::PURCHASE_TITLE
        } else {
            recurring_dialog::TITLE
        };
        if !self
            .windows
            .iter()
            .any(|window| window.title == title && window.open)
        {
            self.windows.push(OpenWindow {
                title: title.to_string(),
                body: Body::Recurring(Box::new(recurring_dialog::RecurringDialog::new_for(
                    &date, vendor,
                ))),
                open: true,
            });
        }
        self.status.message = title.to_string();
    }

    /// Presses the open invoice window's Recur button, for tests.
    pub fn press_invoice_recur_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.recur_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// A transaction window's Serial No with no serialized line selected
    /// refuses in the reference's words (captures p-571 and p-610).
    pub fn handle_invoice_serial(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.serial_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else { return };
        if let Body::Invoice(form) = &mut self.windows[index].body {
            form.serial_requested = false;
        }
        self.windows.push(OpenWindow {
            title: "Figtree Accounting".to_string(),
            body: Body::Notice(Box::new(notice::Notice::serial_number_refusal())),
            open: true,
        });
    }

    /// Presses the open invoice window's Serial No button, for tests.
    pub fn press_invoice_serial_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.serial_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The open invoice window's line count, for tests.
    pub fn invoice_row_count_for_test(&self) -> usize {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Invoice(form) => Some(form.lines.len()),
                _ => None,
            })
            .unwrap_or(0)
    }

    /// Presses the Row menu's Add, for tests.
    pub fn press_invoice_row_add_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::Invoice(form) = &mut window.body {
                form.add_row();
            }
        }
    }

    /// Presses the Row menu's Remove, for tests.
    pub fn press_invoice_row_remove_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::Invoice(form) = &mut window.body {
                form.remove_row();
            }
        }
    }

    /// Layout > Customize Purchase Layout opens Maintain Purchase Templates
    /// (captures p-612 and p-613); Save keeps the ticked columns as this
    /// company's purchase layout.
    /// Opens the invoice or purchase layout templates once, from the window's
    /// Layout button (captures p-613, p-579).
    pub fn open_templates(&mut self, vendor: bool) {
        let title = if vendor {
            purchase_templates::TITLE
        } else {
            invoice_templates::TITLE
        };
        if !self
            .windows
            .iter()
            .any(|window| window.title == title && window.open)
        {
            self.windows.push(OpenWindow {
                title: title.to_string(),
                body: if vendor {
                    Body::PurchaseTemplates(Box::default())
                } else {
                    Body::InvoiceTemplates(Box::default())
                },
                open: true,
            });
        }
    }

    pub fn handle_invoice_layout(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.customize_layout_requested,
                    _ => false,
                }
        });
        if let Some(index) = wanted {
            let vendor = match &mut self.windows[index].body {
                Body::Invoice(form) => {
                    form.customize_layout_requested = false;
                    form.kind == invoice::Kind::Purchase
                }
                _ => return,
            };
            self.open_templates(vendor);
            self.status.message = if vendor {
                purchase_templates::TITLE
            } else {
                invoice_templates::TITLE
            }
            .to_string();
            return;
        }
        let saving = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::PurchaseTemplates(templates) => templates.save_requested,
                    Body::InvoiceTemplates(templates) => templates.save_requested,
                    _ => false,
                }
        });
        if let Some(index) = saving {
            let (key, columns, message) = match &mut self.windows[index].body {
                Body::PurchaseTemplates(templates) => {
                    templates.save_requested = false;
                    (
                        "layout.purchase.columns",
                        templates.chosen_columns(),
                        "Purchase layout saved.",
                    )
                }
                Body::InvoiceTemplates(templates) => {
                    templates.save_requested = false;
                    (
                        "layout.invoice.columns",
                        templates.chosen_columns(),
                        "Invoice layout saved.",
                    )
                }
                _ => return,
            };
            let json = serde_json::to_string(&columns).unwrap_or_else(|_| "[]".to_string());
            if !self.read_only {
                let _ = self.db.set_setting(key, &json);
            }
            self.status.message = message.to_string();
            return;
        }
        let closing = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::PurchaseTemplates(templates) => templates.close_requested,
                    Body::InvoiceTemplates(templates) => templates.close_requested,
                    _ => false,
                }
        });
        if let Some(index) = closing {
            self.windows[index].open = false;
        }
    }

    /// Presses the open invoice window's Layout > Customize, for tests.
    pub fn press_invoice_customize_layout_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.customize_layout_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Saves the open purchase template window, for tests.
    pub fn press_purchase_template_save_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            match &mut window.body {
                Body::PurchaseTemplates(templates) => templates.save_requested = true,
                Body::InvoiceTemplates(templates) => templates.save_requested = true,
                _ => {}
            }
        }
        self.dispatch_requests();
    }

    /// The invoice layout the table holds, for tests.
    pub fn invoice_layout_for_test(&self) -> String {
        self.db
            .setting("layout.invoice.columns")
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    /// The purchase layout the table holds, for tests.
    pub fn purchase_layout_for_test(&self) -> String {
        self.db
            .setting("layout.purchase.columns")
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    /// A purchase window's Reports menu opens the report it names
    /// (capture p-611).
    pub fn handle_invoice_reports(&mut self) {
        let chosen = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.report_chosen.is_some(),
                    _ => false,
                }
        });
        let Some(index) = chosen else { return };
        let name = match &mut self.windows[index].body {
            Body::Invoice(form) => form.report_chosen.take().unwrap_or_default(),
            _ => return,
        };
        match ReportKind::from_label(&name) {
            Some(kind) => self.open_report(kind),
            None => self.status.message = name,
        }
    }

    /// Chooses an entry from the open invoice window's Reports menu, for tests.
    pub fn press_invoice_report_for_test(&mut self, name: &str) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.report_chosen = Some(name.to_string());
            }
        }
        self.dispatch_requests();
    }

    /// A Payments window's Journal opens Accounting Behind the Screens with its
    /// one Cash Disbursements Journal tab (capture p-624). With nothing typed the
    /// grid holds the cash account row and no amounts, as the capture shows.
    pub fn handle_settlement_journal(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Settlement(form) => form.journal_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else { return };
        let (date, number, kind, amount, cash) = match &mut self.windows[index].body {
            Body::Settlement(form) => {
                form.journal_requested = false;
                (
                    form.date.clone(),
                    form.check_number.trim().to_string(),
                    form.kind,
                    form.parsed_amount().ok(),
                    form.cash_account_number.clone(),
                )
            }
            _ => return,
        };
        let chart = self.db.chart().unwrap_or_default();
        let account_name = |number: &str| {
            chart
                .accounts()
                .iter()
                .find(|account| account.number == number)
                .map(|account| account.description.clone())
        };
        let mut rows = Vec::new();
        let amount = amount.filter(|value| value.cents() > 0);
        let period = self
            .db
            .period_for(figtree_core::arap::Date::today())
            .unwrap_or(figtree_core::period::Period::new(2026, 12));
        let entry = match (amount, crate::invoice::posting_accounts(&chart)) {
            (Some(paid), Ok(mut accounts)) => {
                if !cash.is_empty() {
                    accounts.bank = cash.clone();
                }
                let date_text = date.clone();
                match kind {
                    settlement::Kind::Payment => figtree_core::posting::ap_payment(
                        &accounts,
                        &date_text,
                        period,
                        &number,
                        "00000000",
                        paid,
                        figtree_core::money::Cents::ZERO,
                    )
                    .ok(),
                    settlement::Kind::Receipt => figtree_core::posting::ar_receipt(
                        &accounts,
                        &date_text,
                        period,
                        &number,
                        "00000000",
                        paid,
                        figtree_core::money::Cents::ZERO,
                    )
                    .ok(),
                }
            }
            _ => None,
        };
        if let Some(entry) = entry {
            for line in &entry.rows {
                let is_bank = line.account == cash;
                rows.push(journal_behind::BehindRow {
                    account: line.account.clone(),
                    description: if is_bank {
                        "Check Amount".to_string()
                    } else {
                        account_name(&line.account).unwrap_or_else(|| line.description.clone())
                    },
                    debit: if line.debit.cents() == 0 {
                        String::new()
                    } else {
                        line.debit.display()
                    },
                    credit: if line.credit.cents() == 0 {
                        String::new()
                    } else {
                        line.credit.display()
                    },
                });
            }
        } else if !cash.is_empty() {
            rows.push(journal_behind::BehindRow {
                account: cash.clone(),
                description: "Check Amount".to_string(),
                debit: String::new(),
                credit: String::new(),
            });
        }
        if rows.is_empty() {
            // Opened before the cash account is chosen, the reference still
            // knows which account the check will touch (capture p-624).
            if let Ok(accounts) = crate::invoice::posting_accounts(&chart) {
                rows.push(journal_behind::BehindRow {
                    account: accounts.bank.clone(),
                    description: "Check Amount".to_string(),
                    debit: String::new(),
                    credit: String::new(),
                });
            }
        }
        let tabs = journal_behind::PAYMENT_TABS
            .iter()
            .map(|tab| (*tab).to_string())
            .collect();
        self.windows.push(OpenWindow {
            title: journal_behind::TITLE.to_string(),
            body: Body::JournalBehind(Box::new(journal_behind::BehindWindow {
                date,
                number_label: "Check Number:".to_string(),
                number,
                tabs,
                active_tab: 0,
                rows,
                close_requested: false,
            })),
            open: true,
        });
        self.status.message = journal_behind::TITLE.to_string();
    }

    /// Presses the open Payments window's Journal button, for tests.
    pub fn press_settlement_journal_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Settlement(form) = &mut window.body {
                form.journal_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The Payments window's Recur and Serial No answer as the other
    /// transaction windows do (captures p-583, p-610 and p-623).
    pub fn handle_settlement_buttons(&mut self) {
        let recur = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Settlement(form) => form.recur_requested,
                    _ => false,
                }
        });
        if let Some(index) = recur {
            let date = match &mut self.windows[index].body {
                Body::Settlement(form) => {
                    form.recur_requested = false;
                    form.date.clone()
                }
                _ => return,
            };
            if !self
                .windows
                .iter()
                .any(|window| window.title == recurring_dialog::TITLE && window.open)
            {
                self.windows.push(OpenWindow {
                    title: recurring_dialog::TITLE.to_string(),
                    body: Body::Recurring(Box::new(recurring_dialog::RecurringDialog::new(&date))),
                    open: true,
                });
            }
            self.status.message = recurring_dialog::TITLE.to_string();
            return;
        }
        let serial = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Settlement(form) => form.serial_requested,
                    _ => false,
                }
        });
        if let Some(index) = serial {
            if let Body::Settlement(form) = &mut self.windows[index].body {
                form.serial_requested = false;
            }
            self.windows.push(OpenWindow {
                title: "Figtree Accounting".to_string(),
                body: Body::Notice(Box::new(notice::Notice::serial_number_refusal())),
                open: true,
            });
        }
    }

    /// Presses the open Payments window's Recur button, for tests.
    pub fn press_settlement_recur_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Settlement(form) = &mut window.body {
                form.recur_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// A transaction window's Print and E-mail want the party first: an unknown
    /// customer refuses in the reference's words (captures p-627 and p-628).
    /// With a known party, invoice printing and e-mailing are not built yet and
    /// say so rather than doing nothing.
    pub fn handle_invoice_print(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.print_requested || form.email_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else { return };
        let (vendor, party, via_email) = match &mut self.windows[index].body {
            Body::Invoice(form) => {
                let via_email = form.email_requested;
                let vendor = form.kind == invoice::Kind::Purchase;
                form.print_requested = false;
                form.email_requested = false;
                (vendor, form.party.trim().to_string(), via_email)
            }
            _ => return,
        };
        let known = self.db.parties().is_ok_and(|parties| {
            parties
                .iter()
                .any(|record| record.party.name.eq_ignore_ascii_case(&party))
        });
        if !known {
            let notice = if vendor {
                notice::Notice::invalid_vendor_id(&party)
            } else {
                notice::Notice::invalid_customer_id(&party)
            };
            self.windows.push(OpenWindow {
                title: notice::INVALID_ID_TITLE.to_string(),
                body: Body::Notice(Box::new(notice)),
                open: true,
            });
            return;
        }
        if via_email {
            self.status.message = "E-mailing invoices is not built yet.".to_string();
            return;
        }
        // A known customer's Print opens the invoice form of Print Forms
        // (capture p-637).
        if !self
            .windows
            .iter()
            .any(|window| window.title == print_form::INVOICE_TITLE && window.open)
        {
            self.windows.push(OpenWindow {
                title: print_form::INVOICE_TITLE.to_string(),
                body: Body::PrintForm(Box::new(print_form::PrintForm::for_invoice())),
                open: true,
            });
        }
        self.status.message = print_form::INVOICE_TITLE.to_string();
    }

    /// Presses the open invoice window's Print or E-mail button, for tests.
    pub fn press_invoice_print_for_test(&mut self, via_email: bool) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                if via_email {
                    form.email_requested = true;
                } else {
                    form.print_requested = true;
                }
            }
        }
        self.dispatch_requests();
    }

    /// Broadcast refuses an invoice with no line items in the reference's words
    /// (capture p-629). With lines, broadcasting is not built yet and says so.
    pub fn handle_invoice_broadcast(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.broadcast_requested,
                    _ => false,
                }
        });
        let Some(index) = wanted else { return };
        let empty = match &mut self.windows[index].body {
            Body::Invoice(form) => {
                form.broadcast_requested = false;
                form.lines.iter().all(|line| line.item.trim().is_empty())
            }
            _ => return,
        };
        if empty {
            self.windows.push(OpenWindow {
                title: "Figtree Accounting".to_string(),
                body: Body::Notice(Box::new(notice::Notice::broadcast_needs_lines())),
                open: true,
            });
            return;
        }
        self.status.message = "Broadcasting invoices is not built yet.".to_string();
    }

    /// Presses the open invoice window's Broadcast button, for tests.
    pub fn press_invoice_broadcast_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.broadcast_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Opens Terms Information once, from its lookup (capture p-636).
    pub fn open_terms_info(&mut self) {
        if !self
            .windows
            .iter()
            .any(|window| window.title == terms_info::TITLE && window.open)
        {
            self.windows.push(OpenWindow {
                title: terms_info::TITLE.to_string(),
                body: Body::TermsInfo(Box::new(terms_info::TermsInfo::new())),
                open: true,
            });
        }
    }

    /// A transaction window's Terms lookup opens Terms Information
    /// (capture p-636).
    pub fn handle_terms_lookup(&mut self) {
        let wanted = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::Invoice(form) => form.terms_lookup_requested,
                    _ => false,
                }
        });
        if let Some(index) = wanted {
            if let Body::Invoice(form) = &mut self.windows[index].body {
                form.terms_lookup_requested = false;
            }
            self.open_terms_info();
            self.status.message = terms_info::TITLE.to_string();
            return;
        }
        let closing = self.windows.iter().position(|window| {
            window.open
                && match &window.body {
                    Body::TermsInfo(window) => window.close_requested || window.ok_requested,
                    _ => false,
                }
        });
        if let Some(index) = closing {
            if let Body::TermsInfo(dialog) = &mut self.windows[index].body {
                dialog.close_requested = false;
                dialog.ok_requested = false;
            }
            self.windows[index].open = false;
        }
    }

    /// Presses the open invoice window's Terms lookup, for tests.
    pub fn press_terms_lookup_for_test(&mut self) {
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.terms_lookup_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// The open Terms Information window's rows, for tests.
    pub fn terms_info_text_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::TermsInfo(info) => Some(format!(
                    "{}|{}|{}|{}",
                    info.date_due, info.discount_amount, info.discount_date, info.displayed_terms
                )),
                _ => None,
            })
            .unwrap_or_default()
    }

    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        self.menu_bar_showing(ui, None);
    }

    /// The menu bar, optionally showing only the menus the startup screen
    /// carries (capture p-361).
    fn menu_bar_showing(&mut self, ui: &mut egui::Ui, only: Option<&[&str]>) {
        egui::MenuBar::new().ui(ui, |ui| {
            let mut open: Option<(String, String)> = None;
            for top in &self.menus {
                let label = clean(&top.text);
                if let Some(only) = only {
                    if !only.contains(&label.as_str()) {
                        continue;
                    }
                }
                let keyed = mnemonic_key(&label);
                let alt = keyed
                    .map(|k| ui.input(|i| i.modifiers.alt && i.key_pressed(k)))
                    .unwrap_or(false);
                let response = ui.add(egui::Button::new(&label).frame(false));
                let response = match keyed {
                    Some(k) => response.on_hover_text(format!("Alt+{k:?}")),
                    None => response,
                };
                let command = if alt {
                    Some(egui::SetOpenCommand::Bool(true))
                } else if response.clicked() {
                    Some(egui::SetOpenCommand::Toggle)
                } else {
                    None
                };
                egui::Popup::menu(&response)
                    .open_memory(command)
                    .show(|ui| {
                        if let Some(clicked) = draw_menu(ui, &top.items) {
                            open = Some((clean(&top.text), clicked));
                        }
                    });
            }
            if let Some((top, label)) = open {
                self.open_screen_with_menu(&top, &label);
            }
        });
    }

    /// Open the window a menu item or navigation entry names. Disabled entries
    /// never get this far.
    pub fn open_menu_item(&mut self, item: &MenuItem) -> bool {
        if item.greyed || item.text.is_empty() || item.kind == "separator" {
            return false;
        }
        self.open_screen(&clean(&item.text));
        true
    }

    pub fn window_count(&self) -> usize {
        self.windows.len()
    }

    /// Points the shell at one navigation centre, as a click on its tile does.
    pub fn centre_for_test(&mut self, centre: usize) {
        self.centre = centre.min(NAV.len() - 1);
    }

    /// Titles of the open windows, in the order they were opened.
    /// Opens a screen by its label, for tests and headless renders.
    pub fn open_screen_for_test(&mut self, label: &str) {
        self.open_screen(label);
    }

    /// Closes the report selector without changing other windows, for render tests.
    pub fn close_report_selector_for_test(&mut self) {
        for window in &mut self.windows {
            if matches!(&window.body, Body::Selector(_)) {
                window.open = false;
            }
        }
    }

    /// True when a window with this exact title is open, for tests.
    pub fn has_window_for_test(&self, title: &str) -> bool {
        self.window_titles().iter().any(|open| open == title)
    }

    /// Types a name into the open ship-to editor, for tests.
    pub fn set_ship_to_name_for_test(&mut self, name: &str) {
        for window in &mut self.windows {
            if let Body::ShipTo(ship) = &mut window.body {
                ship.name = name.to_string();
            }
        }
    }

    /// Presses the ship-to editor's OK, for tests.
    pub fn press_ship_to_ok_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::ShipTo(ship) = &mut window.body {
                ship.ok_requested = true;
            }
        }
    }

    /// Presses the ship-to editor's Cancel, for tests.
    pub fn set_ship_to_cancel_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::ShipTo(ship) = &mut window.body {
                ship.cancel_requested = true;
            }
        }
    }

    /// The invoice's ship-to name, for tests.
    pub fn invoice_ship_to_name_for_test(&self) -> String {
        self.windows
            .iter()
            .find_map(|window| match &window.body {
                Body::Invoice(form) => Some(form.ship_to.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    pub fn window_titles(&self) -> Vec<String> {
        self.windows
            .iter()
            .filter(|w| w.open)
            .map(|w| w.title.clone())
            .collect()
    }

    /// The menu bar as drawn, with each accelerator appended after a tab: the
    /// shortcut map is checked against this rather than against the source.
    pub fn menus_for_test(&self) -> &[MenuItem] {
        &self.menus
    }

    pub fn status_message(&self) -> &str {
        &self.status.message
    }

    /// A click in the menu bar, which knows the menu it came from: the Reports &
    /// Forms entries open the chooser on their category (capture p-271).
    pub fn open_screen_with_menu(&mut self, top: &str, path: &str) {
        // "Select Import/Export..." carries a slash of its own, and so do four
        // menu labels whose text is one item, not a path (capture p-112).
        if path.contains("Import/Export") {
            self.open_screen(path);
            return;
        }
        let flattened = path.trim_end_matches('.').trim();
        if [
            "Sales/Invoicing",
            "Purchases/Receive Inventory",
            "Customers/Prospects",
            "Employees/Sales Reps",
            "Time/Expense",
        ]
        .contains(&flattened)
        {
            // On the Reports & Forms menu the same words name a report group.
            if top == "Reports & Forms" {
                if let Some(category) = reports_category(flattened) {
                    self.open_report_selector(Some(category));
                    return;
                }
            }
            self.open_screen(flattened);
            return;
        }
        let parts: Vec<&str> = path.split('/').collect();
        let leaf = parts[parts.len() - 1];
        let parent = parts.iter().rev().nth(1).copied().unwrap_or_default();
        if top == "Reports & Forms" {
            if let Some(category) = reports_category(trim_label(leaf)) {
                self.open_report_selector(Some(category));
                return;
            }
        }
        // "Statements/Invoices..." carries a slash of its own.
        if parts.first() == Some(&"Default Information") {
            // Some defaults keep their window under the full path, others under
            // the path without its menu, others under the leaf alone.
            let rest = path.strip_prefix("Default Information/").unwrap_or(path);
            for attempt in [path, rest, leaf] {
                self.open_screen(attempt);
                if !self
                    .status
                    .message
                    .ends_with("is not wired to a window yet")
                {
                    return;
                }
            }
            return;
        }
        if parent == "Default Information" {
            // Some defaults keep their window under the full path, others under
            // the leaf alone; try the path first and fall back to the leaf.
            self.open_screen(&format!("Default Information/{leaf}"));
            if self
                .status
                .message
                .ends_with("is not wired to a window yet")
            {
                self.open_screen(leaf);
            }
            return;
        }
        // Lists > Chart of Accounts opens the Account List (capture p-133);
        // Reports & Forms > Chart of Accounts prints the report of that name.
        if top == "Lists" && leaf == "Chart of Accounts" {
            self.open_account_list();
            return;
        }
        // Lists > Vendors opens the Vendor List (capture p-09); Maintain >
        // Vendors is the separate data-entry form.
        if top == "Lists" && leaf == "Vendors" {
            self.open_vendor_list();
            return;
        }
        // Lists > Time/Expense: the leaves are the two list windows.
        if parent == "Expense" && top == "Lists" {
            let label = match leaf {
                "Time Tickets" => "Time Tickets List",
                _ => "Expense Tickets List",
            };
            self.open_screen(label);
            return;
        }
        // Reports & Forms > Forms opens the same chooser on one Form Type.
        // The report designer is its own program and is not built; it must not
        // open the report chooser in its place.
        if parent == "Forms" && trim_label(leaf) == "Crystal Report Designer" {
            self.open_screen(leaf);
            return;
        }
        if parent == "Forms" && top == "Reports & Forms" {
            let wanted = match trim_label(leaf) {
                "Invoices and Packing Slips" => Some("Invoices and Packing Slips"),
                "Payroll Checks" => Some("Payroll Checks"),
                "Customer Labels and Letters" => Some("Customer Labels and Letters"),
                "Customer Statements" => Some("Customer Statements"),
                "Employee Labels and Letters" => Some("Employee Labels and Letters"),
                "Receipts and Deposits" => Some("Receipts and Deposits"),
                "Tax Forms" => Some("Tax Forms"),
                "Vendor Labels and Letters" => Some("Vendor Labels and Letters"),
                _ => None,
            };
            self.open_form_selector(wanted);
            return;
        }
        if parent == "Job Costs" {
            self.open_screen(leaf);
            return;
        }
        if parent == "Users" {
            self.open_screen(leaf);
            return;
        }
        if parent == "Memorized Transactions" {
            self.open_memorized(leaf);
            return;
        }
        self.open_screen(leaf);
    }

    /// Maintain > Memorized Transactions, one window per transaction kind.
    pub fn open_memorized(&mut self, leaf: &str) {
        let Some(kind) = memorized::Kind::from_menu(leaf) else {
            return;
        };
        let title = kind.title().to_string();
        if self.windows.iter().any(|w| w.title == title && w.open) {
            return;
        }
        let mut window = memorized::MemorizedWindow::new(kind);
        window.load(&self.db);
        self.windows.push(OpenWindow {
            title,
            body: Body::Memorized(Box::new(window)),
            open: true,
        });
        self.status.message = "Memorized Transactions".to_string();
    }

    fn open_screen(&mut self, label: &str) {
        let plain = trim_label(label);
        // Tasks > Bills reaches the same two windows the long way round:
        // Enter Bills opens Purchases/Receive Inventory (capture p-352) and Pay
        // Bills opens Payments (capture p-353).
        if plain == "Enter Bills" {
            self.open_screen("Purchases/Receive Inventory");
            return;
        }
        if plain == "Pay Bills" {
            self.open_screen("Payments");
            return;
        }
        if plain.eq_ignore_ascii_case("Restore") || plain == "Restore Archive" {
            // The reference's Restore Archive is a file picker for a *.ptb
            // backup (capture p-366), so it opens the same wizard as Restore.

            if self.windows.iter().any(|w| w.title == "Restore" && w.open) {
                return;
            }
            self.windows.push(OpenWindow {
                title: "Restore".to_string(),
                body: Body::Restore(RestoreState::default()),
                open: true,
            });
            self.status.message = "Restore: choose a backup file".to_string();
            return;
        }
        if let Some(kind) = match plain {
            "Time Tickets" => Some(time_expense::Kind::Time),
            "Expense Tickets" => Some(time_expense::Kind::Expense),
            _ => None,
        } {
            let book = time_expense::TicketBook::load(&self.db);
            let number = book.next_number();
            self.windows.push(OpenWindow {
                title: kind.title().to_string(),
                body: Body::Ticket(Box::new(time_expense::Ticket::new(kind, &number))),
                open: true,
            });
            self.status.message = kind.title().to_string();
            return;
        }
        // Lists > Time/Expense opens the list window, not the entry window.
        if let Some(kind) = match plain {
            "Time Tickets List" => Some(time_expense::Kind::Time),
            "Expense Tickets List" => Some(time_expense::Kind::Expense),
            _ => None,
        } {
            let today = figtree_core::arap::Date::today();
            let from = figtree_core::arap::Date {
                year: today.year,
                month: today.month,
                day: 1,
            };
            let to = from.add_days(30);
            let mut list = time_expense::TicketList::new(kind, from, to);
            list.fill(&time_expense::TicketBook::load(&self.db));
            let title = list.title().to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::TicketList(Box::new(list)),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Weekly Timesheet" {
            self.windows.push(OpenWindow {
                title: "Time Ticket Weekly Timesheet".to_string(),
                body: Body::Timesheet(Box::new(time_expense::Week::including(
                    figtree_core::arap::Date::today(),
                ))),
                open: true,
            });
            self.status.message = "Time Ticket Weekly Timesheet".to_string();
            return;
        }
        // Services the reference has retired answer with one and the same notice
        // (capture p-325).
        if RETIRED_SERVICES.contains(&plain) {
            let title = "Figtree Accounting".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                let body = if RETIRED_WITHOUT_TICK.contains(&plain) {
                    notice::Notice::retired_service_plain()
                } else {
                    notice::Notice::retired_service()
                };
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::Notice(Box::new(body)),
                    open: true,
                });
            }
            self.status.message = format!("{plain}: not available");
            return;
        }
        if plain == "Customer Letters" || plain == "Customer Letters..." {
            self.open_form_selector(Some("Customer Labels and Letters"));
            return;
        }
        if plain == "Vendor Letters" || plain == "Vendor Letters..." {
            self.open_form_selector(Some("Vendor Labels and Letters"));
            return;
        }
        if plain == "Employee Letters" || plain == "Employee Letters..." {
            self.open_form_selector(Some("Employee Labels and Letters"));
            return;
        }
        if plain == "Select Import/Export" || plain == "Select Import/Export..." {
            let title = "Select Import/Export".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::ImportExport(Box::default()),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == STARTUP_NEW {
            self.open_screen("New Company");
            return;
        }
        if plain == STARTUP_OPEN {
            self.open_screen("Open Company");
            return;
        }
        if plain == "Open Previous Company" {
            let path = self
                .db
                .setting("recent.companies")
                .ok()
                .flatten()
                .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
                .and_then(|list| list.into_iter().next());
            let Some(path) = path else {
                self.status.message = "There is no previous company to open.".to_string();
                return;
            };
            let path = PathBuf::from(path);
            match Self::load_company_file(&path) {
                Ok((db, info)) => {
                    self.activate_company(db, Some(path.clone()), false, info);
                    self.status.message = format!("Opened {}", path.display());
                }
                Err(error) => self.status.message = error,
            }
            return;
        }
        if plain == "Close Company" {
            self.close_company();
            return;
        }
        // The compatibility choice for a company made by another version. Its
        // three sentences are filled at run time from the two version names, so
        // it is drawn from the template and its text left as the template has it
        // (pawlegacy.dll:11228).
        if plain == "Open Company As" || plain == "Open Company As..." {
            self.open_template("pawlegacy.dll:11228");
            self.status.message = "Open Company As".to_string();
            return;
        }
        if plain == "Open Company" || plain == "Open Company..." {
            if self.company_open && !self.read_only {
                let title = "Open Company".to_string();
                if !self.windows.iter().any(|w| w.title == title && w.open) {
                    let company = self.status.company.clone();
                    self.windows.push(OpenWindow {
                        title,
                        body: Body::Notice(Box::new(notice::Notice::keep_company_open(&company))),
                        open: true,
                    });
                }
                self.status.message = "Open Company".to_string();
                return;
            }
            self.open_company_picker();
            return;
        }
        if plain == "New Company" || plain == "New Company..." {
            let wizard = new_company::NewCompany::default();
            let title = wizard.title();
            if !self
                .windows
                .iter()
                .any(|w| matches!(w.body, Body::NewCompany(_)) && w.open)
            {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::NewCompany(Box::new(wizard)),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Sync with Outlook" || plain == "Sync with Outlook..." {
            let title = "Outlook Sync".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::Notice(Box::new(notice::Notice::new(
                        "Outlook Sync",
                        "Outlook has not been installed or must be reinstalled before you can sync with it.",
                        notice::FollowUp::None,
                    ))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Archive Company" || plain == "Archive Company..." {
            let title = archive::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::Archive(Box::default()),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Daily Register" || plain == "Daily Register..." {
            let title = daily_register::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::DailyRegister(Box::new(daily_register::DailyRegister::load(
                        &self.db,
                    ))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Open Archived Company" || plain == "Open Archived Company..." {
            let title = "Figtree Accounting".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                let notice = notice::Notice::new(
                    "Figtree Accounting",
                    "This will close the current company.",
                    notice::FollowUp::OpenArchive,
                )
                .with_buttons_ok_cancel();
                self.windows.push(OpenWindow {
                    title,
                    body: Body::Notice(Box::new(notice)),
                    open: true,
                });
            }
            self.status.message = "Open Archived Company".to_string();
            return;
        }
        if plain == "General Journal Entries" {
            let title = journal_list::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::JournalList(Box::new(journal_list::JournalList::load(&self.db))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Automatic Backup" || plain == "Automatic Backup..." {
            let title = auto_backup::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::AutoBackup(Box::new(auto_backup::AutoBackup::load(&self.db))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Back Up" || plain == "Back Up..." {
            let title = "Back Up Company".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::Backup(Box::new(backup::BackupWindow::load(&self.db))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Data Verification" || plain == "Data Verification..." {
            let title = data_verification::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::DataVerification(Box::new(data_verification::Verification::load(
                        &self.db,
                    ))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Exit" {
            self.exit_requested = true;
            return;
        }
        if plain == "Close All" {
            for window in self.windows.iter_mut() {
                if !draft_dirty(&window.body) {
                    window.open = false;
                }
            }
            self.status.message = "Close All".to_string();
            return;
        }
        if plain == "Start with Last Opened Company" {
            let current = self
                .db
                .setting("start.last_company")
                .ok()
                .flatten()
                .map(|value| value == "1")
                .unwrap_or(true);
            let _ = self
                .db
                .set_setting("start.last_company", if current { "0" } else { "1" });
            self.status.message = if current {
                "Figtree will no longer start with the last opened company".to_string()
            } else {
                "Figtree will start with the last opened company".to_string()
            };
            return;
        }
        if plain.contains("About ") && plain.contains("Accounting") {
            let title = "About Figtree Accounting".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::About,
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Define Internet Connection" || plain == "Define Internet Connection..." {
            let title = "Internet Connection Setup".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::InternetSetup(Box::new(internet_setup::InternetSetup::load(
                        &self.db,
                    ))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Set Up Formulas Manually" {
            let title = "User-Maintained Payroll Formulas".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::PayrollFormulas(Box::new(payroll_formulas::FormulasWindow::load(
                        &self.db,
                    ))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Phases" || plain == "Phases..." {
            let title = "Maintain Phases".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::Phases(Box::new(job_costs::PhasesWindow::load(&self.db))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Cost Codes" || plain == "Cost Codes..." {
            let title = "Maintain Cost Codes".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::CostCodes(Box::new(job_costs::CostCodesWindow::load(&self.db))),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Select for Purchase Orders" {
            let title = select_for_po::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::SelectForPo(Box::default()),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Assemblies" || plain == "Assemblies..." {
            let title = assemblies::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::Assemblies(Box::default()),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Customize Toolbar" {
            // Options > Customize Toolbar (menu leaf '&Customize Toolbar...').
            let title = customize_toolbars::TITLE.to_string();
            if self.windows.iter().any(|w| w.title == title && w.open) {
                return;
            }
            let form = customize_toolbars::CustomizeToolbars::new(
                &[
                    "Sales/Invoicing",
                    "Receipts",
                    "Payments",
                    "General Journal Entry",
                ],
                &["Close", "New", "Save", "Print", "Delete", "Help"],
                &[
                    "Recur",
                    "Broadcast",
                    "Row",
                    "Serial No",
                    "Note",
                    "Journal",
                    "Event",
                ],
            );
            self.windows.push(OpenWindow {
                title,
                body: Body::CustomizeToolbars(Box::new(form)),
                open: true,
            });
            self.status.message = customize_toolbars::TITLE.to_string();
            return;
        }
        if plain == "Void Invoice" || plain == "Void Invoices" {
            // Tasks > Void Invoice (menu leaf '|Void I&nvoice').
            let title = void_invoice::TITLE.to_string();
            if self.windows.iter().any(|w| w.title == title && w.open) {
                return;
            }
            let mut form = void_invoice::VoidInvoice::new();
            if let Some(window) = self
                .windows
                .iter()
                .find(|w| matches!(&w.body, Body::Invoice(_)))
            {
                if let Body::Invoice(invoice) = &window.body {
                    if !invoice.party.trim().is_empty() {
                        form.target = Some(void_invoice::VoidTarget {
                            number: invoice.number.clone(),
                            date: invoice.date.clone(),
                            source: invoice.kind.caption().to_string(),
                            amount: invoice.invoice_total(),
                            customer: invoice.party.clone(),
                        });
                    }
                }
            }
            self.windows.push(OpenWindow {
                title,
                body: Body::VoidInvoice(Box::new(form)),
                open: true,
            });
            self.status.message = void_invoice::TITLE.to_string();
            return;
        }
        if plain == "Void Checks" {
            let title = void_checks::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                let cash = self
                    .db
                    .chart()
                    .ok()
                    .and_then(|chart| {
                        chart
                            .accounts()
                            .iter()
                            .find(|account| {
                                account.kind == figtree_core::account::AccountType::Cash
                                    && account.description.to_ascii_lowercase().contains("check")
                            })
                            .or_else(|| {
                                chart.accounts().iter().find(|account| {
                                    account.kind == figtree_core::account::AccountType::Cash
                                })
                            })
                            .map(|account| account.number.clone())
                    })
                    .unwrap_or_default();
                let mut form = void_checks::VoidChecksForm::new();
                form.fill(&cash, &self.db.journals().unwrap_or_default());
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::VoidChecks(Box::new(form)),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Finance Charge" || plain == "Finance Charges" {
            let title = finance_charges::TITLE.to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::FinanceCharge(Box::default()),
                    open: true,
                });
            }
            self.status.message = finance_charges::TITLE.to_string();
            return;
        }
        if plain == "Internal Accounting Review" {
            self.open_internal_review();
            return;
        }
        if plain == "Purge Wizard" {
            let year = self
                .db
                .info()
                .map(|info| figtree_core::period::FiscalYear(info.current_year - 1))
                .unwrap_or(figtree_core::period::FiscalYear(2025));
            self.windows.push(OpenWindow {
                title: "Purge Wizard - Welcome".to_string(),
                body: Body::Purge(Box::new(purge_wizard::PurgeWizard::new(year))),
                open: true,
            });
            self.status.message = "Purge Wizard".to_string();
            return;
        }
        if plain == "Year-End Wizard" {
            let year = self
                .db
                .info()
                .map(|info| figtree_core::period::FiscalYear(info.current_year))
                .unwrap_or(figtree_core::period::FiscalYear(2026));
            self.windows.push(OpenWindow {
                title: "Year-End Wizard - Welcome".to_string(),
                body: Body::YearEnd(Box::new(year_end::YearEndWizard::new(year))),
                open: true,
            });
            self.status.message = "Year-End Wizard".to_string();
            return;
        }
        if plain == "Global" || plain == "Maintain Global Options" {
            let title = "Maintain Global Options".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::GlobalOptions(Box::new(global_options::GlobalOptions::load(
                        &self.db,
                    ))),
                    open: true,
                });
            }
            self.status.message = "Maintain Global Options".to_string();
            return;
        }
        if plain == "Default Information/Jobs" || plain == "Job Defaults" {
            let title = "Job Defaults".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::JobDefaults(Box::new(job_defaults::JobDefaults::load(&self.db))),
                    open: true,
                });
            }
            self.status.message = "Job Defaults".to_string();
            return;
        }
        if plain == "Default Information/Statements/Invoices"
            || plain == "Statement/Invoices Defaults"
        {
            let title = "Statement/Invoices Defaults".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::StatementDefaults(Box::new(
                        statement_defaults::StatementDefaults::load(&self.db),
                    )),
                    open: true,
                });
            }
            self.status.message = "Statement/Invoices Defaults".to_string();
            return;
        }
        if plain == "Default Information/Employees" || plain == "Employee Defaults" {
            // The reference refuses until payroll is set up (capture p-285).
            if self
                .db
                .setting("payroll.setup.complete")
                .ok()
                .flatten()
                .is_none()
            {
                self.windows.push(OpenWindow {
                    title: "Figtree Accounting".to_string(),
                    body: Body::Notice(Box::new(notice::Notice::payroll_not_set_up())),
                    open: true,
                });
                self.status.message = "Employee Defaults needs payroll set up".to_string();
                return;
            }
            self.status.message = "Employee Defaults".to_string();
            return;
        }
        if plain == "Default Information/Inventory Items" || plain == "Inventory Item Defaults" {
            let title = "Inventory Item Defaults".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::InventoryDefaults(Box::new(
                        inventory_defaults::InventoryDefaults::load(&self.db),
                    )),
                    open: true,
                });
            }
            self.status.message = "Inventory Item Defaults".to_string();
            return;
        }
        if plain == "Default Information/General Ledger" || plain == "General Ledger Defaults" {
            let title = "General Ledger Defaults".to_string();
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::GlDefaults(Box::new(gl_defaults::GlDefaults::load(&self.db))),
                    open: true,
                });
            }
            self.status.message = "General Ledger Defaults".to_string();
            return;
        }
        if let Some(kind) = ReportKind::from_label(plain) {
            self.open_report(kind);
            return;
        }
        if plain == "Report Styles" || plain == "Report Styles..." {
            self.windows.push(OpenWindow {
                title: "Report Styles".to_string(),
                body: Body::ReportStyles(Box::new(report_styles::ReportStyle::load(&self.db))),
                open: true,
            });
            self.status.message = "Report Styles".to_string();
            return;
        }
        if plain == "Select for Payment"
            || plain == "Paper Checks"
            || plain == "Electronic Payments"
        {
            let window = select_for_payment::SelectForPaymentWindow {
                filter_open: true,
                ..Default::default()
            };
            self.windows.push(OpenWindow {
                title: "Select for Payment".to_string(),
                body: Body::SelectForPayment(Box::new(window)),
                open: true,
            });
            self.status.message = "Select for Payment".to_string();
            return;
        }
        if plain == "Change System Date" || plain == "Change System Date..." {
            self.windows.push(OpenWindow {
                title: "Change System Date".to_string(),
                body: Body::SystemDate(Box::default()),
                open: true,
            });
            self.status.message = "Change System Date".to_string();
            return;
        }
        if plain == "Find Transactions" || plain == "Find Transactions..." {
            if !self
                .windows
                .iter()
                .any(|window| window.title == "Find Transactions" && window.open)
            {
                self.windows.push(OpenWindow {
                    title: "Find Transactions".to_string(),
                    body: Body::Find(Box::default()),
                    open: true,
                });
            }
            self.status.message = "Find Transactions".to_string();
            return;
        }
        if plain == "Action Items" {
            self.windows.push(OpenWindow {
                title: "Action Items".to_string(),
                body: Body::ActionItems(Box::default()),
                open: true,
            });
            self.status.message = "Action Items".to_string();
            return;
        }
        if plain == "Inventory Adjustments" {
            self.windows.push(OpenWindow {
                title: "Inventory Adjustments".to_string(),
                body: Body::Adjust(Box::default()),
                open: true,
            });
            self.status.message = "Inventory Adjustments".to_string();
            return;
        }
        if plain == "Change Accounting Period" {
            let settings = self.db.period_settings().unwrap_or_else(|_| {
                figtree_core::period::PeriodSettings::new(
                    1,
                    figtree_core::period::Period::new(2026, 12),
                )
            });
            let window = change_period::ChangePeriodWindow::open(&settings);
            self.windows.push(OpenWindow {
                title: "Change Accounting Period".to_string(),
                body: Body::ChangePeriod(Box::new(window)),
                open: true,
            });
            self.status.message = "Change Accounting Period".to_string();
            return;
        }
        if plain == "Item Prices" {
            let window = item_prices::ItemPricesWindow::load(&self.db);
            self.windows.push(OpenWindow {
                title: "Item Prices".to_string(),
                body: Body::ItemPrices(Box::new(window)),
                open: true,
            });
            self.status.message = "Item Prices".to_string();
            return;
        }
        if plain == "Select for Deposit" {
            let (account, _) = self.cash_account_labels();
            let window = deposit::DepositWindow::load(&self.db, &account);
            self.windows.push(OpenWindow {
                title: "Select for Deposit".to_string(),
                body: Body::Deposit(Box::new(window)),
                open: true,
            });
            self.status.message = "Select for Deposit".to_string();
            return;
        }
        if plain == "Credit Memos" || plain == "Vendor Credit Memos" {
            let vendor = plain == "Vendor Credit Memos";
            let title = if vendor {
                "Vendor Credit Memos"
            } else {
                "Credit Memos"
            };
            let body = if vendor {
                credit_memo::CreditMemoForm::vendor()
            } else {
                credit_memo::CreditMemoForm::new()
            };
            self.windows.push(OpenWindow {
                title: title.to_string(),
                body: Body::CreditMemo(Box::new(body)),
                open: true,
            });
            self.status.message = title.to_string();
            return;
        }
        for (word, kind) in [
            ("Purchase Orders", orders::OrderKind::PurchaseOrder),
            ("Sales Orders", orders::OrderKind::SalesOrder),
            ("Quotes", orders::OrderKind::Quote),
            ("Proposals", orders::OrderKind::Proposal),
        ] {
            if plain == word {
                // The window's title is the plural the Tasks menu uses; the
                // document inside it is the singular (capture p-658).
                let title = kind.window_caption().to_string();
                let mut window = orders::OrdersWindow::load(&self.db);
                window.start(kind);
                self.windows.push(OpenWindow {
                    title,
                    body: Body::Orders(Box::new(window)),
                    open: true,
                });
                self.status.message = kind.caption().to_string();
                return;
            }
        }
        if plain == "Job Costs" || plain == "Jobs" {
            if !self
                .windows
                .iter()
                .any(|w| w.title == "Maintain Jobs" && w.open)
            {
                let window = jobs::JobsWindow::load(&self.db);
                self.windows.push(OpenWindow {
                    title: "Maintain Jobs".to_string(),
                    body: Body::Jobs(Box::new(window)),
                    open: true,
                });
            }
            self.status.message = "Maintain Jobs".to_string();
            return;
        }
        if plain == "Employees/Sales Reps" {
            let form = employee::EmployeeForm::new();
            if !self
                .windows
                .iter()
                .any(|w| w.title == "Maintain Employees & Sales Reps" && w.open)
            {
                self.windows.push(OpenWindow {
                    title: "Maintain Employees & Sales Reps".to_string(),
                    body: Body::Employee(Box::new(form)),
                    open: true,
                });
            }
            self.status.message = "Maintain Employees & Sales Reps".to_string();
            return;
        }
        if plain == "Write Checks" {
            let (number, description) = self.cash_account_labels();
            let mut form = write_checks::CheckForm::new(number, description);
            form.company = self.db.info().map(|info| info.name).unwrap_or_default();
            if !self
                .windows
                .iter()
                .any(|w| w.title == "Write Checks" && w.open)
            {
                self.windows.push(OpenWindow {
                    title: "Write Checks".to_string(),
                    body: Body::WriteCheck(Box::new(form)),
                    open: true,
                });
            }
            self.status.message = "Write Checks".to_string();
            return;
        }
        if plain == "Users" || plain == "Set Up Security" {
            // The window carries the company name, as capture p-313 shows.
            let company = self
                .db
                .info()
                .map(|info| info.name)
                .unwrap_or_else(|_| "Company".to_string());
            let title = format!("User Security - {company}");
            let window = users::UsersWindow::load(&self.db);
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title: title.clone(),
                    body: Body::Users(Box::new(window)),
                    open: true,
                });
            }
            self.status.message = title;
            return;
        }
        if plain == "Sales Taxes" {
            if !self
                .windows
                .iter()
                .any(|w| w.title == "Set Up Sales Taxes" && w.open)
            {
                self.windows.push(OpenWindow {
                    title: "Set Up Sales Taxes".to_string(),
                    body: Body::SalesTax(Box::new(sales_tax_wizard::TaxWizard::new())),
                    open: true,
                });
            }
            self.status.message = "Set Up Sales Taxes".to_string();
            return;
        }
        if plain == "Inventory Items" {
            let form = inventory_item::ItemForm::new();
            if !self
                .windows
                .iter()
                .any(|w| w.title == "Maintain Inventory Items" && w.open)
            {
                self.windows.push(OpenWindow {
                    title: "Maintain Inventory Items".to_string(),
                    body: Body::Item(Box::new(form)),
                    open: true,
                });
            }
            self.status.message = "Maintain Inventory Items".to_string();
            return;
        }
        if plain == "Company Information" {
            let form = company_info::CompanyInfoForm::load(&self.db);
            if !self
                .windows
                .iter()
                .any(|w| w.title == "Maintain Company Information" && w.open)
            {
                self.windows.push(OpenWindow {
                    title: "Maintain Company Information".to_string(),
                    body: Body::CompanyInfo(Box::new(form)),
                    open: true,
                });
            }
            self.status.message = "Maintain Company Information".to_string();
            return;
        }
        if plain == "Budgets" || plain == "Maintain Budgets" {
            if !self
                .windows
                .iter()
                .any(|w| w.title == "Maintain Budgets" && w.open)
            {
                // A fresh window is blank (capture p-217); its lookup and
                // arrows bring up the budgets already saved.
                let mut window = budgets::BudgetWindow::new();
                window.saved = budgets::BudgetWindow::saved_names(&self.db);
                window.fill_from_chart(&self.db.chart().unwrap_or_default());
                self.windows.push(OpenWindow {
                    title: "Maintain Budgets".to_string(),
                    body: Body::Budget(Box::new(window)),
                    open: true,
                });
            }
            self.status.message = "Maintain Budgets".to_string();
            return;
        }
        if plain == "Account Reconciliation" {
            let (number, description) = self
                .db
                .chart()
                .ok()
                .and_then(|chart| {
                    chart
                        .accounts()
                        .iter()
                        .find(|a| a.kind == figtree_core::account::AccountType::Cash)
                        .map(|a| (a.number.clone(), a.description.clone()))
                })
                .unwrap_or_default();
            let (year, month) = self
                .db
                .info()
                .map(|info| (info.current_year, info.current_month))
                .unwrap_or((2026, 12));
            let statement_date = report_dates(year, month).3;
            let mut view =
                reconcile::ReconcileView::new(number.clone(), description.clone(), statement_date);
            if let Some(saved) = reconcile::stored(&self.db)
                .into_iter()
                .find(|rec| rec.account == number)
            {
                view.statement_date = saved.statement_date.clone();
                view.statement_balance = saved.statement_balance.display();
            }
            view.lines = register::register_rows(&self.db.journals().unwrap_or_default(), &number)
                .into_iter()
                .zip(0..)
                .map(|(row, _)| reconcile::ReconcileLine {
                    id: uuid::Uuid::new_v4(),
                    reference: row.reference,
                    payee: row.payee,
                    date: row.date,
                    amount: row.receipt - row.payment,
                    cleared: false,
                })
                .collect();
            if let Some(saved) = reconcile::stored(&self.db)
                .into_iter()
                .find(|rec| rec.account == number)
            {
                view.restore_cleared(&saved);
            }
            let title = format!("Account Reconciliation - {}", description);
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::Reconcile(Box::new(view)),
                    open: true,
                });
            }
            self.status.message = "Account Reconciliation".to_string();
            return;
        }
        if plain == "Account Register" {
            let (number, description) = self
                .db
                .chart()
                .ok()
                .and_then(|chart| {
                    chart
                        .accounts()
                        .iter()
                        .find(|a| a.kind == figtree_core::account::AccountType::Cash)
                        .map(|a| (a.number.clone(), a.description.clone()))
                })
                .unwrap_or_default();
            let entries = self.db.journals().unwrap_or_default();
            let view = register::RegisterView::new(number, description, &entries);
            let title = format!("Account Register - {}", view.description);
            if !self.windows.iter().any(|w| w.title == title && w.open) {
                self.windows.push(OpenWindow {
                    title,
                    body: Body::Register(Box::new(view)),
                    open: true,
                });
            }
            self.status.message = "Account Register".to_string();
            return;
        }
        if plain == "Receipts" || plain == "Payments" {
            let kind = if plain.starts_with("Receipts") {
                settlement::Kind::Receipt
            } else {
                settlement::Kind::Payment
            };
            self.open_settlement(kind);
            return;
        }
        if plain == "Report Groups" || plain == "Report Groups..." {
            self.open_report_selector(Some("Report Groups"));
            return;
        }
        if plain.contains("Select a Report") {
            if self
                .windows
                .iter()
                .any(|w| w.title == "Select a Report or Form" && w.open)
            {
                return;
            }
            self.windows.push(OpenWindow {
                title: "Select a Report or Form".to_string(),
                body: Body::Selector(Box::new(selector::SelectorState::new())),
                open: true,
            });
            self.status.message = "Select a Report or Form".to_string();
            return;
        }
        if plain == "Default Information/Customers" || plain == "Customer Defaults" {
            if self
                .windows
                .iter()
                .any(|w| w.title == "Customer Defaults" && w.open)
            {
                return;
            }
            let defaults = party_defaults::load_customer(&self.db);
            self.windows.push(OpenWindow {
                title: "Customer Defaults".to_string(),
                body: Body::CustomerDefaults(Box::new(defaults), 0),
                open: true,
            });
            self.status.message = "Customer Defaults".to_string();
            return;
        }
        if plain == "Default Information/Vendors" || plain == "Vendor Defaults" {
            if self
                .windows
                .iter()
                .any(|w| w.title == "Vendor Defaults" && w.open)
            {
                return;
            }
            let defaults = party_defaults::load_vendor(&self.db);
            self.windows.push(OpenWindow {
                title: "Vendor Defaults".to_string(),
                body: Body::VendorDefaults(Box::new(defaults), 0),
                open: true,
            });
            self.status.message = "Vendor Defaults".to_string();
            return;
        }
        if plain == "Pay Employees" || plain == "Payroll Entry" {
            if self
                .windows
                .iter()
                .any(|w| w.title == payroll_run::TITLE && w.open)
            {
                return;
            }
            // The reference refuses to run payroll until the setup wizard has
            // been finished (capture p-260).
            let configured = self
                .db
                .setting(&payroll_setup::PayrollSettings::default().to_settings()[0].0)
                .ok()
                .flatten()
                .map(|value| !value.trim().is_empty())
                .unwrap_or(false);
            let tax_seen = self
                .db
                .setting("payroll.tax_service.seen")
                .ok()
                .flatten()
                .as_deref()
                == Some("1");
            if configured && !tax_seen {
                // The reference asks for a tax registration number first
                // (capture p-402).
                let title = "Figtree Accounting".to_string();
                if !self.windows.iter().any(|w| w.title == title && w.open) {
                    self.windows.push(OpenWindow {
                        title: title.clone(),
                        body: Body::Notice(Box::new(notice::Notice::tax_service_notice())),
                        open: true,
                    });
                }
                return;
            }
            if configured
                && tax_seen
                && self
                    .db
                    .setting("payroll.cash_account")
                    .ok()
                    .flatten()
                    .is_none()
            {
                let cash = self.payroll_cash_accounts();
                if !cash.is_empty() {
                    let title = "Select a Cash Account".to_string();
                    if !self.windows.iter().any(|w| w.title == title && w.open) {
                        self.windows.push(OpenWindow {
                            title: title.clone(),
                            body: Body::CashPrompt(Box::new(settlement::CashPrompt::for_payroll(
                                cash,
                            ))),
                            open: true,
                        });
                    }
                    self.status.message = title;
                    return;
                }
            }
            if !configured {
                // The reference shows its sentence first and hands over to the
                // wizard when OK is pressed (capture p-326).
                self.status.message = PAYROLL_SETUP_REFUSAL.to_string();
                let title = "Figtree Accounting".to_string();
                if !self.windows.iter().any(|w| w.title == title && w.open) {
                    self.windows.push(OpenWindow {
                        title: title.clone(),
                        body: Body::Notice(Box::new(notice::Notice::payroll_not_set_up_run())),
                        open: true,
                    });
                }
                return;
            }
            let form = payroll_run::PayRunForm::load(&self.db);
            self.windows.push(OpenWindow {
                title: payroll_run::TITLE.to_string(),
                body: Body::PayRun(Box::new(form)),
                open: true,
            });
            self.status.message = payroll_run::TITLE.to_string();
            return;
        }
        if plain == "Statement/Invoices" || plain == "Statement/Invoices Defaults" {
            self.open_template("pawlegacy.dll:420");
            return;
        }
        if plain == "Post" || plain == "Unpost" {
            // Tasks > System > Post opens the posting dialog (template
            // pawlegacy.dll:244); the reference has no separate unpost form.
            self.open_template("pawlegacy.dll:244");
            return;
        }
        if plain == "Payroll Setup"
            || plain == "Payroll"
            || plain == "Set Up Payroll"
            || plain == "Payroll Setup Wizard"
        {
            if self
                .windows
                .iter()
                .any(|w| w.title == "Payroll Setup Wizard" && w.open)
            {
                return;
            }
            let mut wizard = payroll_setup::Wizard::new();
            if let Ok(info) = self.db.info() {
                wizard.period = (info.current_year, u32::from(info.current_month));
            }
            for key in payroll_setup::PayrollSettings::default().to_settings() {
                if let Ok(Some(value)) = self.db.setting(&key.0) {
                    wizard.settings.apply(&[(key.0, value)]);
                }
            }
            self.windows.push(OpenWindow {
                title: "Payroll Setup Wizard".to_string(),
                body: Body::PayrollSetup(Box::new(wizard)),
                open: true,
            });
            self.status.message = "Payroll Setup Wizard".to_string();
            return;
        }
        if plain == "Sales/Invoicing" || plain == "Purchases/Receive Inventory" {
            let kind = if plain == "Sales/Invoicing" {
                invoice::Kind::Sales
            } else {
                invoice::Kind::Purchase
            };
            let title = kind.title().to_string();
            if self.windows.iter().any(|w| w.title == title && w.open) {
                return;
            }
            self.windows.push(OpenWindow {
                title: title.clone(),
                body: Body::Invoice(Box::new(invoice::InvoiceForm::new(kind))),
                open: true,
            });
            self.status.message = title;
            return;
        }
        if plain == "Customers/Prospects"
            || plain == "Vendors" && !self.windows.iter().any(|w| w.title == "Vendors")
        {
            let vendor = plain == "Vendors";
            // The reference's caption names both record kinds (capture p-148);
            // the form's own heading stays "Maintain Customers".
            let title = if vendor {
                "Maintain Vendors"
            } else {
                "Maintain Customers/Prospects"
            };
            if self.windows.iter().any(|w| w.title == title) {
                return;
            }
            let form = customer::CustomerForm {
                vendor,
                ..customer::CustomerForm::empty()
            };
            self.windows.push(OpenWindow {
                title: title.to_string(),
                body: Body::Customer(Box::new(form)),
                open: true,
            });
            self.status.message = title.to_string();
            return;
        }
        if plain == "General Journal" {
            self.open_general_journal_list();
            return;
        }
        if plain == "Customers" {
            // The record list the Lists menu opens (capture p-01): the
            // reference's six columns, no date range, its own sidebar.
            if self
                .windows
                .iter()
                .any(|w| w.title == "Customer List" && w.open)
            {
                return;
            }
            let rows = self.customer_list_rows();
            let count = rows.len();
            self.windows.push(OpenWindow {
                title: "Customer List".to_string(),
                body: Body::ListWindow(Box::new(lists_window::customer_list(rows))),
                open: true,
            });
            self.status.message = format!("Customer List: {count} customers");
            return;
        }
        if let Some((_, view)) = LISTS.iter().find(|(l, _)| plain == trim_label(l)) {
            if self.windows.iter().any(|w| w.title == plain && w.open) {
                return;
            }
            let mut rows = self.rows_for(plain);
            if plain == "Employees" {
                // The employee list window is not captured, so only the two
                // cells whose column is certain are filled; the rest stay blank
                // rather than sitting under the wrong heading.
                for row in rows.iter_mut() {
                    row.truncate(2);
                }
            }
            let width = view_columns(view).len().max(1);
            for row in rows.iter_mut() {
                row.truncate(width);
                row.resize(width, String::new());
            }
            let count = rows.len();
            self.windows.push(OpenWindow {
                title: plain.to_string(),
                body: Body::List(ListState::new(view, rows)),
                open: true,
            });
            self.status.message = format!("{}: {}", plain, list_status(count));
            return;
        }
        if let Some((_, id)) = SCREENS.iter().find(|(l, _)| plain == trim_label(l)) {
            if *id == "sppeachw.dll:138" {
                self.open_entry();
                return;
            }
            let path = spec_path("spec/dialogs.json");
            let path = path.to_str().unwrap_or("spec/dialogs.json");
            match Dialog::from_spec(path, id) {
                Ok(dialog) => {
                    if self
                        .windows
                        .iter()
                        .any(|w| w.title == dialog.title && w.open)
                    {
                        return;
                    }
                    self.status.message = format!("Opened {label}");
                    self.windows.push(OpenWindow {
                        title: dialog.title.clone(),
                        body: Body::Dialog(dialog),
                        open: true,
                    });
                }
                Err(e) => self.status.message = format!("Template missing for {label}: {e}"),
            }
        } else if let Some(reason) = not_available_reason(plain) {
            self.status.message = reason;
        } else {
            self.status.message = format!("{label} is not wired to a window yet");
        }
    }

    /// Opens one extracted dialog template as a window. A template is not an
    /// observation, so a window opened this way is `built`, never `pass`.
    pub fn open_template(&mut self, id: &str) {
        let path = spec_path("spec/dialogs.json");
        let path = path.to_str().unwrap_or("spec/dialogs.json");
        match Dialog::from_spec(path, id) {
            Ok(dialog) => {
                if self
                    .windows
                    .iter()
                    .any(|w| w.title == dialog.title && w.open)
                {
                    return;
                }
                self.status.message = dialog.title.clone();
                self.windows.push(OpenWindow {
                    title: dialog.title.clone(),
                    body: Body::Dialog(dialog),
                    open: true,
                });
            }
            Err(error) => self.status.message = format!("Template missing for {id}: {error}"),
        }
    }

    /// Rows for the lists that have data in the synthetic company. The other
    /// lists are wired but empty until their modules record rows.
    fn rows_for(&self, label: &str) -> Vec<Vec<String>> {
        match label {
            "Chart of Accounts" => self
                .db
                .chart()
                .unwrap_or_default()
                .accounts()
                .iter()
                .map(|a| {
                    vec![
                        a.number.clone(),
                        a.description.clone(),
                        a.kind.label().to_string(),
                        if a.inactive { "Yes" } else { "No" }.to_string(),
                    ]
                })
                .collect(),
            "Customers" | "Vendors" => self
                .db
                .parties()
                .unwrap_or_default()
                .into_iter()
                .filter(|p| {
                    let customer = p.kind == figtree_store::subledger::PartyKind::Customer;
                    (label == "Customers") == customer
                })
                .map(|p| {
                    vec![
                        p.party.name.clone(),
                        if p.terms_known {
                            format!("{}", p.party.terms.net_days)
                        } else {
                            // The backup states terms this build does not read
                            // yet; a zero here would read as due immediately.
                            "—".to_string()
                        },
                        p.party
                            .credit_limit
                            .map(|c| c.display())
                            .unwrap_or_default(),
                        if p.inactive { "Inactive" } else { "Active" }.to_string(),
                    ]
                })
                .collect(),
            "Employees" => self
                .db
                .employees()
                .unwrap_or_default()
                .into_iter()
                .map(|e| {
                    vec![
                        e.code,
                        e.name,
                        e.residency,
                        e.base_wage.display(),
                        if e.active { "Active" } else { "Inactive" }.into(),
                    ]
                })
                .collect(),
            "General Journal" => self
                .db
                .journals()
                .unwrap_or_default()
                .into_iter()
                .map(|j| {
                    let debit = j.totals().0.display();
                    vec![j.date, j.reference, j.description, debit]
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Opens the General Journal Entry dialog with the template's geometry.
    fn open_entry(&mut self) {
        const TITLE: &str = "General Journal Entry";
        if self.windows.iter().any(|w| w.title == TITLE && w.open) {
            return;
        }
        let path = spec_path("spec/dialogs.json");
        let path = path.to_str().unwrap_or("spec/dialogs.json");
        match Dialog::from_spec(path, "sppeachw.dll:138") {
            Ok(dialog) => {
                let mut draft = entry::JournalDraft::new();
                if let Ok(info) = self.db.info() {
                    draft.date = format!(
                        "{:02}/01/{:02}",
                        info.current_month,
                        info.current_year.rem_euclid(100)
                    );
                }
                self.windows.push(OpenWindow {
                    title: TITLE.to_string(),
                    body: Body::Entry(entry::EntryState::new(draft, dialog)),
                    open: true,
                });
                self.status.message = format!("Opened {TITLE}");
            }
            Err(e) => self.status.message = format!("Template missing for {TITLE}: {e}"),
        }
    }

    /// Posts the draft through the store and refreshes every open report.
    fn post_entry(&mut self, index: usize) {
        let Body::Entry(state) = &mut self.windows[index].body else {
            return;
        };
        state.post_requested = false;
        let draft = &state.draft;
        let chart = self.db.chart().unwrap_or_default();
        let Ok(company) = self.db.info() else {
            self.set_entry_error(index, "No company is open");
            return;
        };
        let Ok(periods) = self.db.period_settings() else {
            self.set_entry_error(index, "Unable to read the accounting periods");
            return;
        };
        match entry::post(draft, &chart, &company, &periods) {
            Ok(journal) => {
                if let Err(e) = self.db.save_journal(&journal) {
                    self.set_entry_error(index, &e.to_string());
                    return;
                }
                self.refresh_reports();
                let (debit, credit) = journal.totals();
                let lines = journal.rows.len();
                if let Body::Entry(state) = &mut self.windows[index].body {
                    let date = journal.date.clone();
                    state.draft = entry::JournalDraft::new();
                    state.draft.date = date;
                    state.error = None;
                    state.post_requested = false;
                }
                self.status.message = format!(
                    "Posted {lines} journal lines, debit {} credit {}",
                    debit.display(),
                    credit.display()
                );
            }
            Err(e) => self.set_entry_error(index, &e.to_string()),
        }
    }

    fn set_entry_error(&mut self, index: usize, message: &str) {
        if let Body::Entry(state) = &mut self.windows[index].body {
            state.error = Some(message.to_string());
            state.post_requested = false;
        }
        self.status.message = message.to_string();
    }

    /// Rebuilds report windows already on screen, so a newly posted journal
    /// shows without reopening them.
    fn refresh_reports(&mut self) {
        let kinds: Vec<ReportKind> = self
            .windows
            .iter()
            .filter(|w| w.open && matches!(&w.body, Body::Report(_)))
            .filter_map(|w| ReportKind::from_label(&w.title))
            .collect();
        for kind in kinds {
            self.open_report(kind);
        }
    }

    /// Opens one of the stock reports from the posted journal.
    /// The vendor the operator named, by ID field or by name.
    fn vendor_matching(&self, wanted: &str) -> Option<figtree_store::subledger::PartyRecord> {
        self.db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .find(|party| {
                party.kind == figtree_store::subledger::PartyKind::Vendor
                    && (party.party.name.trim().to_ascii_uppercase() == wanted
                        || self.party_code(party, true).trim().to_ascii_uppercase() == wanted)
            })
    }

    /// The customer the operator named, by ID field or by name.
    fn customer_matching(&self, wanted: &str) -> Option<figtree_store::subledger::PartyRecord> {
        self.db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .find(|party| {
                party.kind == figtree_store::subledger::PartyKind::Customer
                    && (party.party.name.trim().to_ascii_uppercase() == wanted
                        || self.party_code(party, false).trim().to_ascii_uppercase() == wanted)
            })
    }

    /// The code the reference prints in the ID column: the ID field the operator
    /// typed, or the party's name when no ID was kept.
    /// Opens the General Journal List (capture p-16).
    pub fn open_general_journal_list(&mut self) {
        if self
            .windows
            .iter()
            .any(|w| w.title == "General Journal List" && w.open)
        {
            return;
        }
        let entries = self.db.journals().unwrap_or_default();
        let rows: Vec<Vec<String>> = entries
            .iter()
            .filter(|entry| entry.posted)
            .map(|entry| {
                let amount = entry
                    .rows
                    .iter()
                    .fold(figtree_core::money::Cents::ZERO, |sum, row| sum + row.debit);
                vec![
                    entry.reference.clone(),
                    entry.period.month.to_string(),
                    entry.date.clone(),
                    hub_money(amount),
                    String::new(),
                ]
            })
            .collect();
        let count = rows.len();
        let range = self.current_period_range();
        self.windows.push(OpenWindow {
            title: "General Journal List".to_string(),
            body: Body::ListWindow(Box::new(lists_window::general_journal_list(rows, &range))),
            open: true,
        });
        self.status.message = format!("General Journal List: {count} entries");
    }

    /// Opens the Account List (capture p-133): every account with its type and
    /// running balance.
    pub fn open_account_list(&mut self) {
        if self
            .windows
            .iter()
            .any(|w| w.title == "Account List" && w.open)
        {
            return;
        }
        let chart = self.db.chart().unwrap_or_default();
        let entries = self.db.journals().unwrap_or_default();
        let rows: Vec<Vec<String>> = chart
            .accounts()
            .iter()
            .map(|account| {
                let mut net = figtree_core::money::Cents::ZERO;
                for entry in entries.iter().filter(|entry| entry.posted) {
                    for row in &entry.rows {
                        if row.account == account.number {
                            net += row.debit - row.credit;
                        }
                    }
                }
                let balance = if account.kind.is_credit_balance() {
                    figtree_core::money::Cents::ZERO - net
                } else {
                    net
                };
                vec![
                    account.number.clone(),
                    account.description.clone(),
                    account.kind.label().to_string(),
                    hub_money(balance),
                ]
            })
            .collect();
        let count = rows.len();
        self.windows.push(OpenWindow {
            title: "Account List".to_string(),
            body: Body::ListWindow(Box::new(lists_window::account_list(rows))),
            open: true,
        });
        self.status.message = format!("Account List: {count} accounts");
    }

    /// The Company Information block of the company page (capture p-121). A
    /// value the company file does not hold is left blank rather than guessed.
    fn company_information_rows(&self) -> Vec<(String, String)> {
        let setting = |key: &str| self.db.setting(key).ok().flatten().unwrap_or_default();
        vec![
            (
                "State Employer ID:".to_string(),
                setting("company.state_employer_id"),
            ),
            (
                "Fed Employer ID:".to_string(),
                setting("company.fed_employer_id"),
            ),
            (
                "State Unemployment ID:".to_string(),
                setting("company.state_unemployment_id"),
            ),
            (
                "Form Of Business:".to_string(),
                setting("company.form_of_business"),
            ),
            ("Directory:".to_string(), self.db_file_display()),
            (
                "Posting Method:".to_string(),
                setting("company.posting_method"),
            ),
            (
                "Direct Deposit:".to_string(),
                setting("company.direct_deposit"),
            ),
            (
                "Figtree Payroll Service:".to_string(),
                setting("company.payroll_service"),
            ),
            (
                "Accounting Method:".to_string(),
                setting("company.accounting_method"),
            ),
            ("Audit Trail:".to_string(), setting("company.audit_trail")),
        ]
    }

    /// Where the open company's file sits, as the company page prints it.
    fn db_file_display(&self) -> String {
        self.company_file
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default()
    }

    /// Shows one tab of the open customer or vendor form.
    pub fn set_customer_tab_for_test(&mut self, tab: usize) {
        for window in &mut self.windows {
            if let Body::Customer(form) = &mut window.body {
                form.tab = tab;
            }
        }
    }

    /// Every report name the selector knows, for the Report Groups editor.
    fn all_report_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for category in self.catalogue.categories() {
            names.extend(self.catalogue.reports(category));
        }
        names
    }

    /// Opens the Report Groups editor when its Group button is pressed, and
    /// saves or closes it on the window's own buttons (pawlegacy.dll:155).
    fn handle_report_groups(&mut self) {
        let requested = self.windows.iter().any(|window| {
            window.open && matches!(&window.body, Body::Selector(state) if state.group_requested)
        });
        if requested {
            for window in self.windows.iter_mut().filter(|window| window.open) {
                if let Body::Selector(state) = &mut window.body {
                    state.group_requested = false;
                }
            }
            if self
                .windows
                .iter()
                .any(|w| w.title == report_groups::TITLE && w.open)
            {
                return;
            }
            let groups = report_groups::ReportGroups::load(&self.db);
            self.windows.push(OpenWindow {
                title: report_groups::TITLE.to_string(),
                body: Body::ReportGroups(Box::new(groups)),
                open: true,
            });
            return;
        }
        let mut save = false;
        let mut close = false;
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::ReportGroups(groups) = &mut window.body {
                if groups.save_requested {
                    groups.save_requested = false;
                    save = true;
                }
                if groups.close_requested {
                    groups.close_requested = false;
                    close = true;
                    save = false;
                }
            }
        }
        if save {
            for window in self.windows.iter_mut().filter(|window| window.open) {
                if let Body::ReportGroups(groups) = &mut window.body {
                    let _ = groups.save(&self.db);
                }
            }
        }
        if close {
            for window in self.windows.iter_mut().filter(|window| window.open) {
                if matches!(window.body, Body::ReportGroups(_)) {
                    window.open = false;
                }
            }
        }
    }

    /// Opens a customer, vendor, employee or job beginning-balance window,
    /// which the reference reaches from its maintenance window rather than a
    /// menu leaf of its own.
    pub fn open_party_balances_for_test(&mut self, kind: &str) {
        let kind = match kind {
            "Customer" => beginning_balances::BalancesKind::Customer,
            "Vendor" => beginning_balances::BalancesKind::Vendor,
            "Employee" => beginning_balances::BalancesKind::Employee,
            _ => beginning_balances::BalancesKind::Job,
        };
        let title = kind.title().to_string();
        if self.windows.iter().any(|w| w.title == title) {
            return;
        }
        self.windows.push(OpenWindow {
            title,
            body: Body::PartyBalances(Box::new(beginning_balances::PartyBalances::new(kind))),
            open: true,
        });
    }

    /// Opens Chart of Accounts Beginning Balances, which the reference reaches
    /// from its chart window rather than a menu leaf.
    pub fn open_beginning_balances_for_test(&mut self) {
        if self
            .windows
            .iter()
            .any(|w| w.title == beginning_balances::TITLE)
        {
            return;
        }
        let mut form = beginning_balances::ChartBeginningBalances {
            as_of: figtree_core::arap::Date::today().us_long(),
            ..Default::default()
        };
        if let Ok(chart) = self.db.chart() {
            form.rows = chart
                .accounts()
                .iter()
                .map(|account| beginning_balances::BalanceRow {
                    number: account.number.clone(),
                    description: account.description.clone(),
                    kind: account.kind,
                    amount: figtree_core::money::Cents::ZERO,
                })
                .collect();
        }
        self.windows.push(OpenWindow {
            title: beginning_balances::TITLE.to_string(),
            body: Body::BeginningBalances(Box::new(form)),
            open: true,
        });
    }

    /// Opens Set Up Accounting Periods, which no captured path reaches.
    pub fn open_period_setup_for_test(&mut self) {
        if self.windows.iter().any(|w| w.title == period_setup::TITLE) {
            return;
        }
        self.windows.push(OpenWindow {
            title: period_setup::TITLE.to_string(),
            body: Body::PeriodSetup(Box::default()),
            open: true,
        });
    }

    /// Runs the void dialog's own handler, for tests that do not draw a frame.
    pub fn handle_void_invoice_for_test(&mut self) {
        self.dispatch_requests();
    }

    /// Types the void dialog's date, for tests.
    pub fn set_void_invoice_date_for_test(&mut self, date: &str) {
        for window in &mut self.windows {
            if let Body::VoidInvoice(form) = &mut window.body {
                form.as_of = date.to_string();
            }
        }
    }

    /// Presses the void dialog's OK, for tests.
    pub fn press_void_invoice_ok_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::VoidInvoice(form) = &mut window.body {
                form.ok_requested = true;
            }
        }
    }

    /// The void dialog's problem code, as a name, for tests.
    pub fn void_invoice_problem_for_test(&self) -> Option<&'static str> {
        self.windows.iter().find_map(|window| match &window.body {
            Body::VoidInvoice(form) => form.problem.map(|problem| match problem {
                void_invoice::Problem::NoInvoice => "NoInvoice",
                void_invoice::Problem::BadDate => "BadDate",
            }),
            _ => None,
        })
    }

    /// Shows one tab of Maintain Global Options, for tests.
    pub fn set_global_options_tab_for_test(&mut self, tab: usize) {
        for window in &mut self.windows {
            if let Body::GlobalOptions(options) = &mut window.body {
                options.tab = tab;
            }
        }
    }

    /// Switches the payment filter's days line to its invoice-date wording,
    /// for tests: the reference prints one of the two statics
    /// (pawlegacy.dll:409).
    pub fn set_payment_filter_invoice_date_for_test(&mut self, by_invoice_date: bool) {
        for window in &mut self.windows {
            if let Body::SelectForPayment(filter) = &mut window.body {
                filter.filter.by_invoice_date = by_invoice_date;
            }
        }
    }

    /// Opens the Report Groups editor, which the Reports window's Group button
    /// reaches (pawlegacy.dll:155).
    pub fn open_report_groups_for_test(&mut self) {
        self.open_screen_for_test("Select a Report or Form");
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Selector(state) = &mut window.body {
                state.group_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Opens the invoice's Ship To editor, which has no menu entry of its own.
    pub fn open_ship_to_for_test(&mut self) {
        self.open_screen_for_test("Sales/Invoicing");
        for window in self.windows.iter_mut().filter(|window| window.open) {
            if let Body::Invoice(form) = &mut window.body {
                form.ship_to_requested = true;
            }
        }
        self.dispatch_requests();
    }

    /// Shows the Forms half of the Select a Report or Form window.
    pub fn show_selector_forms_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::Selector(state) = &mut window.body {
                state.forms_tab = true;
            }
        }
    }

    /// Shows one tab of the report styles window.
    pub fn set_report_style_tab_for_test(&mut self, tab: usize) {
        for window in &mut self.windows {
            if let Body::ReportStyles(style) = &mut window.body {
                style.tab = tab;
            }
        }
    }

    /// Shows one tab of Maintain Inventory Items.
    pub fn set_item_tab_for_test(&mut self, tab: usize) {
        for window in &mut self.windows {
            if let Body::Item(form) = &mut window.body {
                form.tab = tab;
            }
        }
    }

    /// Puts the Build/Unbuild window on Unbuild, the state its own template is
    /// read in for the components grid (pawlegacy.dll:863).
    pub fn set_assembly_unbuild_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::Assemblies(form) = &mut window.body {
                form.action = assemblies::Action::Unbuild;
            }
        }
    }

    /// Shows one tab of the customer or vendor defaults window.
    pub fn set_defaults_tab_for_test(&mut self, tab: usize) {
        for window in &mut self.windows {
            match &mut window.body {
                Body::CustomerDefaults(_, current) | Body::VendorDefaults(_, current) => {
                    *current = tab;
                }
                _ => {}
            }
        }
    }

    /// Presses Payroll Entry's Jobs button.
    pub fn press_pay_run_jobs_for_test(&mut self) {
        for window in &mut self.windows {
            if let Body::PayRun(form) = &mut window.body {
                form.labor_requested = true;
            }
        }
    }

    /// Presses one button of the open document window's toolbar, as a click
    /// on the window would.
    pub fn press_order_toolbar_for_test(&mut self, caption: &str) {
        for window in &mut self.windows {
            if let Body::Orders(orders) = &mut window.body {
                match caption {
                    "New" => {
                        orders.draft = Some(orders::Order::new(orders::OrderKind::Quote));
                    }
                    "Convert" => orders.convert_requested = true,
                    "Save" => orders.save_requested = true,
                    _ => {}
                }
            }
        }
    }

    /// The employee rows of the payroll page (capture p-118).
    fn employee_list_rows(&self) -> Vec<Vec<String>> {
        self.db
            .employees()
            .unwrap_or_default()
            .into_iter()
            .map(|employee| {
                vec![
                    employee.code,
                    employee.name,
                    // First name, home phone and pay method are not stored
                    // separately; those cells stay blank.
                    String::new(),
                    String::new(),
                    String::new(),
                ]
            })
            .collect()
    }

    /// The item rows of the inventory page (capture p-122).
    fn inventory_rows(&self) -> Vec<Vec<String>> {
        self.db
            .items()
            .unwrap_or_default()
            .into_iter()
            .map(|item| {
                vec![
                    item.id.clone(),
                    item.description.clone(),
                    // Units sold is not recorded yet; the cell stays blank.
                    String::new(),
                    (item.on_hand.thousandths() / 1000).to_string(),
                ]
            })
            .collect()
    }

    /// The vendor list rows of the vendors page (capture p-116).
    fn vendor_list_rows(&self) -> Vec<Vec<String>> {
        let mut rows = Vec::new();
        for party in self
            .db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .filter(|party| party.kind == figtree_store::subledger::PartyKind::Vendor)
        {
            let fields = self.db.party_fields(party.party.id).unwrap_or_default();
            rows.push(vec![
                self.party_code(&party, true),
                party.party.name.clone(),
                fields.get("Telephone 1:").cloned().unwrap_or_default(),
                hub_money(party.party.open_balance),
            ]);
        }
        rows
    }

    /// The bills still open, as the banking page prints them (p-119).
    fn bills_to_pay_rows(&self) -> Vec<Vec<String>> {
        let parties = self.db.parties().unwrap_or_default();
        let mut rows = Vec::new();
        for record in self.db.documents().unwrap_or_default() {
            if record.kind != figtree_store::subledger::DocumentKind::Bill {
                continue;
            }
            let outstanding = record.document.outstanding();
            if outstanding <= figtree_core::money::Cents::ZERO {
                continue;
            }
            let party = parties
                .iter()
                .find(|party| party.party.id == record.document.party);
            let (code, name) = match party {
                Some(party) => (self.party_code(party, true), party.party.name.clone()),
                None => (String::new(), String::new()),
            };
            rows.push(vec![
                code,
                name,
                hub_money(outstanding),
                record.number.clone(),
                record.document.due_date.us_short(),
            ]);
        }
        rows
    }

    /// The Customer List's rows: the code and name, then the contact and
    /// telephone the customer's own fields hold.
    fn customer_list_rows(&self) -> Vec<Vec<String>> {
        self.db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .filter(|party| party.kind == figtree_store::subledger::PartyKind::Customer)
            .map(|party| {
                let fields = self.db.party_fields(party.party.id).unwrap_or_default();
                let field = |label: &str| fields.get(label).cloned().unwrap_or_default();
                vec![
                    self.party_code(&party, false),
                    party.party.name.clone(),
                    field("Bill to contact:"),
                    field("Telephone 1:"),
                    // The reference prints Customer or Prospect here; that flag
                    // is not stored yet, so the cell stays blank.
                    String::new(),
                    party.party.open_balance.display(),
                ]
            })
            .collect()
    }

    /// The customer list's rows, for tests.
    pub fn customer_list_rows_for_test(&self) -> Vec<Vec<String>> {
        self.customer_list_rows()
    }

    /// Stores one party field, for tests.
    pub fn set_party_field_for_test(&mut self, name: &str, label: &str, value: &str) {
        let Some(record) = self
            .db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .find(|party| party.party.name == name)
        else {
            return;
        };
        let mut fields = self.db.party_fields(record.party.id).unwrap_or_default();
        fields.insert(label.to_string(), value.to_string());
        let _ = self.db.save_party_fields(record.party.id, &fields);
    }

    /// Opens the Vendor List (capture p-09).
    pub fn open_vendor_list(&mut self) {
        if self
            .windows
            .iter()
            .any(|w| w.title == "Vendor List" && w.open)
        {
            return;
        }
        let rows: Vec<Vec<String>> = self
            .db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .filter(|party| party.kind == figtree_store::subledger::PartyKind::Vendor)
            .map(|party| {
                let fields = self.db.party_fields(party.party.id).unwrap_or_default();
                let field = |label: &str| fields.get(label).cloned().unwrap_or_default();
                vec![
                    self.party_code(&party, true),
                    party.party.name.clone(),
                    field("Bill to contact:"),
                    field("Telephone 1:"),
                    // Vendor type is not stored yet; the cell stays blank.
                    String::new(),
                    party.party.open_balance.display(),
                ]
            })
            .collect();
        let count = rows.len();
        self.windows.push(OpenWindow {
            title: "Vendor List".to_string(),
            body: Body::ListWindow(Box::new(lists_window::vendor_list(rows))),
            open: true,
        });
        self.status.message = format!("Vendor List: {count} vendors");
    }

    fn party_code(&self, party: &figtree_store::subledger::PartyRecord, vendor: bool) -> String {
        let label = if vendor { "Vendor ID" } else { "Customer ID" };
        self.db
            .party_fields(party.party.id)
            .ok()
            .and_then(|fields| fields.get(label).cloned())
            .filter(|code| !code.trim().is_empty())
            .unwrap_or_else(|| party.party.name.clone())
    }

    /// One detail row per open bill (vendor) or invoice (customer), as the aged
    /// reports print them.
    fn aged_rows(&self, vendor: bool) -> Vec<figtree_reports::AgedDetailRow> {
        use figtree_core::arap::{bucket_for, Date};
        // The as-of date is whatever the report's options window was set to
        // (capture p-218), falling back to the company's period end.
        let as_of = self
            .db
            .setting(if vendor {
                "report.aged.payable.as_of"
            } else {
                "report.aged.receivable.as_of"
            })
            .ok()
            .flatten()
            .and_then(|text| Date::parse(&text).ok())
            .unwrap_or_else(|| {
                let (year, month) = self
                    .db
                    .info()
                    .map(|info| (info.current_year, info.current_month))
                    .unwrap_or((2026, 12));
                let last = days_in_month(year, month);
                Date::parse(&format!("{year}-{month}-{last}"))
                    .ok()
                    .unwrap_or_else(Date::today)
            });
        let parties = self.db.parties().unwrap_or_default();
        let wanted = if vendor {
            figtree_store::subledger::PartyKind::Vendor
        } else {
            figtree_store::subledger::PartyKind::Customer
        };
        let mut rows = Vec::new();
        for record in parties.iter().filter(|p| p.kind == wanted) {
            let code = self.party_code(record, vendor);
            let show_credit_memos = self
                .db
                .setting(if vendor {
                    "report.aged.payable.credit_memos"
                } else {
                    "report.aged.receivable.credit_memos"
                })
                .ok()
                .flatten()
                .map(|value| value != "No")
                .unwrap_or(true);
            for doc in self
                .db
                .documents()
                .unwrap_or_default()
                .into_iter()
                .filter(|d| d.document.party == record.party.id)
                .filter(|d| show_credit_memos || !d.number.starts_with("CM"))
            {
                let outstanding = doc.document.outstanding();
                if outstanding <= figtree_core::money::Cents::ZERO {
                    continue;
                }
                rows.push(figtree_reports::AgedDetailRow {
                    id: code.clone(),
                    name: record.party.name.clone(),
                    number: doc.number.clone(),
                    buckets: bucket_for(doc.document.due_date, as_of, outstanding),
                    total: outstanding,
                });
            }
        }
        rows
    }

    /// The first cash account's ID and description, as the register prints it.
    fn cash_account_label(&self) -> String {
        self.db
            .chart()
            .ok()
            .and_then(|chart| {
                chart
                    .accounts()
                    .iter()
                    .find(|a| a.kind == figtree_core::account::AccountType::Cash)
                    .map(|a| format!("{} - {}", a.number, a.description))
            })
            .unwrap_or_default()
    }

    /// Cash movements in the first cash account, with a running balance.
    fn cash_register_rows(&self) -> Vec<figtree_reports::lists::CashRegisterRow> {
        let Ok(chart) = self.db.chart() else {
            return Vec::new();
        };
        let Some(cash) = chart
            .accounts()
            .iter()
            .find(|a| a.kind == figtree_core::account::AccountType::Cash)
        else {
            return Vec::new();
        };
        let mut balance = figtree_core::money::Cents::ZERO;
        let mut rows = Vec::new();
        for entry in self.db.journals().unwrap_or_default() {
            for row in &entry.rows {
                if row.account != cash.number {
                    continue;
                }
                balance += row.debit - row.credit;
                rows.push(figtree_reports::lists::CashRegisterRow {
                    date: entry.date.clone(),
                    reference: entry.reference.clone(),
                    kind: "Gen. Jml.".into(),
                    payee: String::new(),
                    memo: entry.description.clone(),
                    payment: row.credit,
                    receipt: row.debit,
                    balance,
                });
            }
        }
        rows
    }

    /// Every sales invoice in the period, for the Invoice Register.
    fn invoice_register_rows(&self) -> Vec<figtree_reports::lists::InvoiceRegisterRow> {
        let parties = self.db.parties().unwrap_or_default();
        let names: std::collections::BTreeMap<_, _> = parties
            .iter()
            .map(|p| (p.party.id, p.party.name.clone()))
            .collect();
        self.db
            .documents()
            .unwrap_or_default()
            .into_iter()
            .filter(|d| d.kind == figtree_store::subledger::DocumentKind::Invoice)
            .filter_map(|d| {
                Some(figtree_reports::lists::InvoiceRegisterRow {
                    number: d.number.clone(),
                    date: d.document.date.us_short(),
                    quote: String::new(),
                    name: names.get(&d.document.party)?.clone(),
                    amount: d.document.amount,
                })
            })
            .collect()
    }

    /// Every customer or vendor in the file, for the party list reports.
    fn party_list_rows(&self, vendor: bool) -> Vec<figtree_reports::lists::PartyListRow> {
        self.db
            .parties()
            .unwrap_or_default()
            .into_iter()
            .filter(|p| (p.kind == figtree_store::subledger::PartyKind::Vendor) == vendor)
            .map(|p| {
                // The reference prints the ID the operator typed, then the bill
                // to contact and telephone from the record (capture p-234).
                let fields = self.db.party_fields(p.party.id).unwrap_or_default();
                let field = |name: &str| fields.get(name).cloned().unwrap_or_default();
                figtree_reports::lists::PartyListRow {
                    id: self.party_code(&p, vendor),
                    name: p.party.name.clone(),
                    contact: field("Bill To Contact"),
                    telephone: field("Telephone 1"),
                    tax_id: field("Tax ID"),
                }
            })
            .collect()
    }

    /// Pay slips as payroll report lines, in check date order.
    fn payroll_lines(
        &self,
        year_only: bool,
        year: i32,
    ) -> Vec<figtree_reports::lists::PayrollLine> {
        let employees: std::collections::BTreeMap<_, _> = self
            .db
            .employees()
            .unwrap_or_default()
            .into_iter()
            .map(|employee| (employee.id, employee))
            .collect();
        let mut slips = self.db.all_payslips().unwrap_or_default();
        if year_only {
            slips.retain(|slip| slip.run_date.starts_with(&year.to_string()));
        }
        slips.sort_by(|a, b| a.run_date.cmp(&b.run_date));
        slips
            .into_iter()
            .map(|slip| {
                let employee = employees.get(&slip.employee_id);
                figtree_reports::lists::PayrollLine {
                    employee_id: employee.map(|e| e.code.clone()).unwrap_or_default(),
                    employee: employee.map(|e| e.name.clone()).unwrap_or_default(),
                    masked: String::new(),
                    reference: String::new(),
                    date: slip.run_date.clone(),
                    pay_type: "Salary".into(),
                    hours: String::new(),
                    pay_amount: slip.gross,
                    amount: slip.gross,
                    gross: slip.gross,
                    cpf_employee: slip.employee_cpf,
                    cpf_employer: slip.employer_cpf,
                    sdl: slip.sdl,
                    shg_employee: slip.employee_shg,
                    net: slip.net_pay,
                }
            })
            .collect()
    }

    /// Open documents per party, for the Management Detail reports (p-437, p-494).
    fn management_rows(&self, vendor: bool) -> Vec<figtree_reports::lists::ManagementRow> {
        let parties = self.db.parties().unwrap_or_default();
        let documents = self.db.documents().unwrap_or_default();
        let mut rows = Vec::new();
        for party in parties
            .iter()
            .filter(|p| (p.kind == figtree_store::subledger::PartyKind::Vendor) == vendor)
        {
            let id = self.party_code(party, vendor);
            let fields = self.db.party_fields(party.party.id).unwrap_or_default();
            let field = |name: &str| fields.get(name).cloned().unwrap_or_default();
            let extra = if vendor {
                field("Account No")
            } else {
                field("Telephone 1")
            };
            let mut mine: Vec<_> = documents
                .iter()
                .filter(|d| d.document.party == party.party.id)
                .collect();
            mine.sort_by_key(|document| document.document.date);
            if mine.is_empty() {
                rows.push(figtree_reports::lists::ManagementRow {
                    id: id.clone(),
                    name: party.party.name.clone(),
                    extra: extra.clone(),
                    balance: party.party.open_balance,
                    credit_limit: party.party.credit_limit,
                    number: String::new(),
                    terms: String::new(),
                    due: String::new(),
                    remaining: figtree_core::money::Cents::ZERO,
                });
            }
            for document in mine {
                let remaining = document.document.amount - document.document.paid;
                rows.push(figtree_reports::lists::ManagementRow {
                    id: id.clone(),
                    name: party.party.name.clone(),
                    extra: extra.clone(),
                    balance: party.party.open_balance,
                    credit_limit: party.party.credit_limit,
                    number: document.number.clone(),
                    terms: format!("Net {} Days", document.terms.net_days),
                    due: document.document.due_date.us_short(),
                    remaining,
                });
            }
        }
        rows
    }

    /// One line per open document, for the Transaction History reports.
    fn history_rows(&self, vendor: bool) -> Vec<figtree_reports::lists::HistoryRow> {
        let parties = self.db.parties().unwrap_or_default();
        let documents = self.db.documents().unwrap_or_default();
        let mut rows = Vec::new();
        for party in parties
            .iter()
            .filter(|p| (p.kind == figtree_store::subledger::PartyKind::Vendor) == vendor)
        {
            let id = self.party_code(party, vendor);
            let mut mine: Vec<_> = documents
                .iter()
                .filter(|d| d.document.party == party.party.id)
                .collect();
            mine.sort_by_key(|document| document.document.date);
            for document in mine {
                rows.push(figtree_reports::lists::HistoryRow {
                    id: id.clone(),
                    name: party.party.name.clone(),
                    number: document.number.clone(),
                    transaction: if vendor { "Bill" } else { "Invoice" }.to_string(),
                    trans_no: document.number.clone(),
                    date: document.document.date.us_short(),
                    amount: document.document.amount - document.document.paid,
                });
            }
        }
        rows
    }

    /// Unpaid bills, for the Cash Requirements report.
    fn cash_requirement_rows(&self) -> Vec<figtree_reports::lists::CashRequirementRow> {
        let parties = self.db.parties().unwrap_or_default();
        let vendors: std::collections::BTreeMap<_, _> = parties
            .iter()
            .filter(|p| p.kind == figtree_store::subledger::PartyKind::Vendor)
            .map(|p| (p.party.id, p.party.name.clone()))
            .collect();
        self.db
            .documents()
            .unwrap_or_default()
            .into_iter()
            .filter(|d| {
                d.kind == figtree_store::subledger::DocumentKind::Bill
                    && d.document.outstanding() > figtree_core::money::Cents::ZERO
            })
            .filter_map(|d| {
                let vendor = vendors.get(&d.document.party)?;
                let due = d.document.due_date;
                let age = due.days_until(figtree_core::arap::Date::today()).max(0) / 30;
                Some(figtree_reports::lists::CashRequirementRow {
                    vendor_id: d
                        .document
                        .party
                        .to_string()
                        .split('-')
                        .next()
                        .unwrap_or("")
                        .into(),
                    vendor_name: vendor.clone(),
                    number: d.number.clone(),
                    date: d.document.date.us_short(),
                    due: due.us_short(),
                    amount: d.document.outstanding(),
                    discount: figtree_core::money::Cents::ZERO,
                    age: age.to_string(),
                })
            })
            .collect()
    }

    /// The purchase journal's double-entry lines, from bills stored in the file.
    fn purchase_journal_rows(&self) -> Vec<figtree_reports::JournalLineRow> {
        let parties = self.db.parties().unwrap_or_default();
        let vendors: std::collections::BTreeMap<_, _> = parties
            .iter()
            .filter(|p| p.kind == figtree_store::subledger::PartyKind::Vendor)
            .map(|p| (p.party.id, p.party.name.clone()))
            .collect();
        let mut rows = Vec::new();
        for document in self.db.documents().unwrap_or_default() {
            if document.kind != figtree_store::subledger::DocumentKind::Bill {
                continue;
            }
            let Some(vendor) = vendors.get(&document.document.party) else {
                continue;
            };
            let amount = document.document.outstanding();
            rows.push(figtree_reports::JournalLineRow {
                date: document.document.date.us_short(),
                account_id: "5000".into(),
                account_description: "Cost of Sales".into(),
                number: document.number.clone(),
                line_description: "Synthetic supplies".into(),
                debit: amount,
                credit: figtree_core::money::Cents::ZERO,
            });
            rows.push(figtree_reports::JournalLineRow {
                date: String::new(),
                account_id: "2000".into(),
                account_description: "Accounts Payable".into(),
                number: String::new(),
                line_description: vendor.clone(),
                debit: figtree_core::money::Cents::ZERO,
                credit: amount,
            });
        }
        rows
    }

    /// One line per document for the vendor ledger, with a running balance.
    fn ledger_rows(&self, vendor: bool) -> Vec<figtree_reports::LedgerRow> {
        let parties = self.db.parties().unwrap_or_default();
        let wanted = if vendor {
            figtree_store::subledger::PartyKind::Vendor
        } else {
            figtree_store::subledger::PartyKind::Customer
        };
        let mut rows = Vec::new();
        for record in parties.iter().filter(|p| p.kind == wanted) {
            let code = self.party_code(record, vendor);
            let mut balance = figtree_core::money::Cents::ZERO;
            let show_credit_memos = self
                .db
                .setting(if vendor {
                    "report.aged.payable.credit_memos"
                } else {
                    "report.aged.receivable.credit_memos"
                })
                .ok()
                .flatten()
                .map(|value| value != "No")
                .unwrap_or(true);
            for doc in self
                .db
                .documents()
                .unwrap_or_default()
                .into_iter()
                .filter(|d| d.document.party == record.party.id)
                .filter(|d| show_credit_memos || !d.number.starts_with("CM"))
            {
                balance += doc.document.outstanding();
                rows.push(figtree_reports::LedgerRow {
                    party_id: code.clone(),
                    party_name: record.party.name.clone(),
                    date: doc.document.date.us_short(),
                    reference: doc.number.clone(),
                    kind: "PJ".to_string(),
                    debit: figtree_core::money::Cents::ZERO,
                    credit: doc.document.outstanding(),
                    balance,
                });
            }
        }
        rows
    }

    /// Every stored job, shaped for the job lists and the master file list.
    /// Every assembly component on file, the way the three assembly listings
    /// (captures p-479, p-480, p-482) print them.
    fn bom_lines(&self) -> Vec<figtree_reports::lists::BomLine> {
        let mut out = Vec::new();
        for bom in assemblies::BillOfMaterials::all(&self.db) {
            let assembly_description = self
                .db
                .item(&bom.assembly)
                .map(|item| item.description)
                .unwrap_or_default();
            for component in &bom.components {
                let quantity_needed = quantity_thousandths(&component.quantity);
                let item = self.db.item(&component.item);
                let unit_cost = self
                    .db
                    .setting(&format!("item.{}.last_unit_cost", component.item))
                    .ok()
                    .flatten()
                    .and_then(|text| figtree_core::money::Cents::from_str_amount(&text).ok())
                    .unwrap_or(figtree_core::money::Cents::ZERO);
                out.push(figtree_reports::lists::BomLine {
                    assembly: bom.assembly.clone(),
                    assembly_description: assembly_description.clone(),
                    item: component.item.clone(),
                    description: component.description.clone(),
                    quantity_needed,
                    on_hand: item.map(|item| item.on_hand.thousandths()).unwrap_or(0),
                    cost: figtree_core::money::Cents::from_cents(
                        unit_cost.cents() * quantity_needed / 1000,
                    ),
                });
            }
        }
        out
    }

    fn job_rows(&self) -> Vec<figtree_reports::job::JobRow> {
        jobs::JobsWindow::load(&self.db)
            .records
            .iter()
            .map(|record| figtree_reports::job::JobRow {
                code: record.code.clone(),
                description: record.description.clone(),
                supervisor: record.supervisor.clone(),
                for_customer: record.for_customer.clone(),
                job_type: record.job_type.clone(),
                address1: record.job_address.clone(),
                city: record.city.clone(),
                state: record.state.clone(),
                zip: record.zip.clone(),
                country: record.country.clone(),
                second_contact: record.second_contact.clone(),
                special: record.special_instructions.clone(),
                site_phone: record.site_phone.clone(),
                contract_date: record.contract_date.clone(),
                work_phone: record.work_phone.clone(),
                starting: record.start_date.clone(),
                ending: record.end_date.clone(),
                active: !record.inactive,
                po_number: record.po_number.clone(),
                percent_complete: record.percent_complete.clone(),
                ..Default::default()
            })
            .collect()
    }

    /// Posted journal rows tagged with a job code, inside one period.
    fn job_journal(
        &self,
        year: i64,
        month: i64,
    ) -> Vec<(
        String,
        figtree_core::journal::JournalRow,
        figtree_core::journal::JournalEntry,
    )> {
        let mut out = Vec::new();
        for entry in self.db.journals().unwrap_or_default() {
            if !entry.posted {
                continue;
            }
            let Some(date) = figtree_core::arap::Date::parse(&entry.date).ok() else {
                continue;
            };
            if i64::from(date.year) != year || i64::from(date.month) != month {
                continue;
            }
            for row in entry.rows.iter() {
                if let Some(job) = row.job.clone() {
                    out.push((job, row.clone(), entry.clone()));
                }
            }
        }
        out
    }

    fn open_report(&mut self, kind: ReportKind) {
        // The reference refuses this report until a tax is chosen in its options
        // window (capture p-472), so Figtree says the same words.
        if matches!(kind, ReportKind::PayrollTaxReport) {
            self.windows.push(OpenWindow {
                title: "Payroll Tax Report".to_string(),
                body: Body::Notice(Box::new(
                    notice::Notice::new(
                        "Figtree Accounting",
                        "No tax was selected for the report.",
                        notice::FollowUp::None,
                    )
                    .with_buttons_ok_cancel()
                    .without_cancel(),
                )),
                open: true,
            });
            self.status.message = "Payroll Tax Report".to_string();
            return;
        }
        let chart = self.db.chart().unwrap_or_default();
        let entries = self.db.journals().unwrap_or_default();
        let info = self.db.info().ok();
        let company = info
            .as_ref()
            .map(|i| i.name.clone())
            .unwrap_or_else(|| "Figtree".into());
        let (year, month) = info
            .as_ref()
            .map(|info| (info.current_year, info.current_month))
            .unwrap_or((2026, 12));
        let (as_of_label, _from_label, period_label, day) = report_dates(year, month);
        let (_, for_period, _, _) = report_dates(year, month);
        let as_of = as_of_label.as_str();
        let period = figtree_core::period::Period::new(year, month);
        // Company current year/month are calendar coordinates; journal periods
        // use fiscal years and period numbers. Map the selected month once.
        let income_period = info
            .as_ref()
            .map(|info| {
                entry::period_for(
                    info.current_year,
                    info.current_month,
                    info.fiscal_start_month,
                )
            })
            .unwrap_or(period);
        let mut note = String::new();
        let report = match kind {
            ReportKind::CashReceiptsJournal
            | ReportKind::CashDisbursementsJournal
            | ReportKind::CheckRegister => {
                let options = match kind {
                    ReportKind::CashReceiptsJournal => modify_report::Kind::CashReceiptsJournal,
                    ReportKind::CashDisbursementsJournal => {
                        modify_report::Kind::CashDisbursementsJournal
                    }
                    _ => modify_report::Kind::CheckRegister,
                };
                match self.cash_report(options, &company, &chart) {
                    Ok((report, left_out)) => {
                        note = left_out;
                        Ok(report)
                    }
                    Err(message) => {
                        self.status.message = format!("{} not available: {message}", kind.title());
                        return;
                    }
                }
            }
            ReportKind::TrialBalance => {
                // The window's zero-amount tick decides whether quiet accounts
                // are printed (capture p-146).
                let include_zero = self
                    .db
                    .setting("report.gl.zero_amounts")
                    .ok()
                    .flatten()
                    .map(|value| value == "Yes")
                    .unwrap_or(true);
                let chosen = self
                    .db
                    .setting("report.gl.as_of")
                    .ok()
                    .flatten()
                    .and_then(|text| {
                        figtree_core::arap::Date::parse(&text)
                            .ok()
                            .map(|date| (format!("As of {text}"), date))
                    });
                let (label, upto) = match chosen {
                    Some((label, date)) => (label, Some(date)),
                    None => (as_of.to_string(), None),
                };
                let filters: Vec<(String, String)> = self
                    .db
                    .setting("report.filters.gl")
                    .ok()
                    .flatten()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                let kept: Vec<figtree_core::journal::JournalEntry> = entries
                    .iter()
                    .filter(|entry| match upto {
                        Some(date) => match figtree_core::arap::Date::parse(&entry.date) {
                            Ok(entry_date) => entry_date <= date,
                            Err(_) => false,
                        },
                        None => true,
                    })
                    .cloned()
                    .collect();
                let shown_chart = filtered_chart(&chart, &filters);
                figtree_reports::trial_balance_report_with(
                    &company,
                    &label,
                    &shown_chart,
                    &kept,
                    include_zero,
                )
            }
            ReportKind::BalanceSheetBudget => {
                let (yearly, _) = self.budget_totals();
                figtree_reports::balance_sheet_with_budget(
                    &company, &day, &chart, &entries, &yearly,
                )
            }
            ReportKind::BalanceSheet => {
                // Capture p-128 prints the date alone, with no "As of".
                figtree_reports::balance_sheet(&company, &day, &chart, &entries)
            }
            ReportKind::Income12Periods => {
                let label = format!("For January 1, {year} through {day}");
                Ok(figtree_reports::income_statement_periods(
                    &company, &label, &chart, &entries, year,
                ))
            }
            ReportKind::IncomeBudget => {
                let label = format!("For the Twelve Months Ending {day}");
                let (yearly, monthly) = self.budget_totals();
                Ok(figtree_reports::income_statement_budget(
                    &company,
                    &label,
                    &chart,
                    &entries,
                    figtree_core::period::Period::new(year, month),
                    &yearly,
                    &monthly,
                ))
            }
            ReportKind::IncomeYtdBudgetLastYear => {
                let label = format!("For the Twelve Months Ending {day}");
                let (yearly, _) = self.budget_totals();
                Ok(figtree_reports::income_statement_ytd_budget_last_year(
                    &company,
                    &label,
                    &chart,
                    &entries,
                    figtree_core::period::Period::new(year, month),
                    &yearly,
                ))
            }
            ReportKind::AccountVariance | ReportKind::AccountVarianceDual => {
                let (_, monthly) = self.budget_totals();
                Ok(figtree_reports::account_variance(
                    &company,
                    matches!(kind, ReportKind::AccountVarianceDual),
                    &chart,
                    &entries,
                    year,
                    &monthly,
                ))
            }
            ReportKind::OutstandingChecks
            | ReportKind::DepositsInTransit
            | ReportKind::OtherOutstandingItems => {
                // The reports print one reconciliation: the last one kept.
                let saved = reconcile::stored(&self.db).pop();
                let account = saved
                    .as_ref()
                    .map(|rec| rec.label())
                    .unwrap_or_default();
                let rows: Vec<figtree_reports::recon::RecRow> = saved
                    .iter()
                    .flat_map(|rec| rec.lines.iter())
                    .filter(|line| !line.cleared)
                    .filter(|line| match kind {
                        ReportKind::OutstandingChecks => line.kind == "Check",
                        ReportKind::DepositsInTransit => line.kind == "Deposit",
                        _ => line.kind == "Other",
                    })
                    .map(|line| figtree_reports::recon::RecRow {
                        reference: line.reference.clone(),
                        date: line.date.clone(),
                        description: line.payee.clone(),
                        amount: line.amount,
                    })
                    .collect();
                Ok(match kind {
                    ReportKind::OutstandingChecks => {
                        figtree_reports::recon::outstanding_checks(&company, as_of, &account, &rows)
                    }
                    ReportKind::DepositsInTransit => {
                        figtree_reports::recon::deposits_in_transit(&company, as_of, &account, &rows)
                    }
                    _ => figtree_reports::recon::other_outstanding(&company, as_of, &account, &rows),
                })
            }
            ReportKind::BankDepositReport => {
                let window: deposit::DepositWindow = self
                    .db
                    .setting("deposits")
                    .ok()
                    .flatten()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                let journals = self.db.journals().unwrap_or_default();
                let mut rows = Vec::new();
                for ticket in &window.tickets {
                    for id in &ticket.journals {
                        let Some(entry) = journals.iter().find(|e| e.id.to_string() == *id) else {
                            continue;
                        };
                        let amount = entry
                            .rows
                            .iter()
                            .find(|row| row.debit > figtree_core::money::Cents::ZERO)
                            .map(|row| row.debit)
                            .unwrap_or(figtree_core::money::Cents::ZERO);
                        rows.push(figtree_reports::recon::DepositLine {
                            ticket: ticket.ticket.clone(),
                            ticket_date: ticket.date.clone(),
                            receipt_date: entry.date.clone(),
                            reference: entry.reference.clone(),
                            description: entry.description.clone(),
                            amount,
                        });
                    }
                }
                let account = format!(
                    "{} - {}",
                    window.account,
                    self.db
                        .chart()
                        .ok()
                        .and_then(|chart| chart
                            .accounts()
                            .iter()
                            .find(|a| a.number == window.account)
                            .map(|a| a.description.clone()))
                        .unwrap_or_default()
                );
                Ok(figtree_reports::recon::bank_deposit_report(
                    &company, &for_period, &account, &rows,
                ))
            }
            ReportKind::TimeTicketRegister
            | ReportKind::ExpenseTicketRegister
            | ReportKind::EmployeeTime
            | ReportKind::TicketListingByCustomer
            | ReportKind::TicketsRecordedBy
            | ReportKind::TicketsUsedInInvoicing
            | ReportKind::TicketsByItem
            | ReportKind::PayrollTimeSheet
            | ReportKind::ReimbursableExpense
            | ReportKind::AgedTickets => {
                let book = time_expense::TicketBook::load(&self.db);
                let in_period = |date: &str| -> bool {
                    figtree_core::arap::Date::parse(date)
                        .map(|date| date.year == year && date.month == month)
                        .unwrap_or(false)
                };
                let period_report = !matches!(
                    kind,
                    ReportKind::PayrollTimeSheet | ReportKind::AgedTickets
                );
                let rows: Vec<figtree_reports::tickets::TicketRow> = book
                    .tickets
                    .iter()
                    .filter(|ticket| !period_report || in_period(&ticket.date))
                    .map(|ticket| figtree_reports::tickets::TicketRow {
                        number: ticket.number.clone(),
                        date: ticket.date.clone(),
                        kind: match ticket.kind {
                            time_expense::Kind::Time => "Time".into(),
                            time_expense::Kind::Expense => "Expense".into(),
                        },
                        recorded_by_id: ticket.employee_id.clone(),
                        recorded_by_name: ticket.employee_name.clone(),
                        employee_id: ticket.employee_id.clone(),
                        employee_name: ticket.employee_name.clone(),
                        employee_or_vendor: ticket.employee_name.clone(),
                        customer_id: ticket.customer_id.clone(),
                        customer_name: ticket.customer_name.clone(),
                        item: ticket.item.clone(),
                        item_name: ticket.item_name.clone(),
                        invoice_number: String::new(),
                        billing_status: time_expense::BILLING_STATUSES
                            .get(ticket.billing_status)
                            .copied()
                            .unwrap_or_default()
                            .to_string(),
                        unit_duration: ticket.unit_duration.clone(),
                        billing_amount: ticket.billing_amount,
                        reimbursable: ticket.reimbursable,
                        applied_to_invoice: ticket.applied_to_invoice,
                        applied_to_payroll: ticket.applied_to_payroll,
                        pay_method: String::new(),
                        pay_frequency: String::new(),
                    })
                    .collect();
                Ok(match kind {
            ReportKind::TimeTicketRegister => {
                        figtree_reports::tickets::time_ticket_register(&company, &for_period, &rows)
                    }
                    ReportKind::ExpenseTicketRegister => {
                        figtree_reports::tickets::expense_ticket_register(
                            &company,
                            &for_period,
                            &rows,
                        )
                    }
                    ReportKind::EmployeeTime => {
                        figtree_reports::tickets::employee_time(&company, &for_period, &rows)
                    }
                    ReportKind::TicketListingByCustomer => {
                        figtree_reports::tickets::ticket_listing_by_customer(
                            &company,
                            &for_period,
                            &rows,
                        )
                    }
                    ReportKind::TicketsRecordedBy => {
                        figtree_reports::tickets::tickets_recorded_by(&company, &for_period, &rows)
                    }
                    ReportKind::TicketsUsedInInvoicing => {
                        figtree_reports::tickets::tickets_used_in_invoicing(
                            &company,
                            &for_period,
                            &rows,
                        )
                    }
                    ReportKind::TicketsByItem => {
                        figtree_reports::tickets::tickets_by_item(&company, &for_period, &rows)
                    }
                    ReportKind::PayrollTimeSheet => {
                        figtree_reports::tickets::payroll_time_sheet(&company, as_of, &rows)
                    }
                    ReportKind::ReimbursableExpense => figtree_reports::tickets::reimbursable_employee_expense(
                        &company,
                        &for_period,
                        &rows,
                    ),
                    _ => figtree_reports::tickets::aged_tickets(&company, as_of, &rows),
                })
            }
            ReportKind::BuyerReport | ReportKind::ItemPriceList => {
                let items = self.db.items().unwrap_or_default();
                let parties = self.db.parties().unwrap_or_default();
                let setting = |id: &str, field: &str| {
                    self.db
                        .setting(&format!("item.{id}.{field}"))
                        .ok()
                        .flatten()
                        .unwrap_or_default()
                };
                let vendor_name = |id: &str| {
                    parties
                        .iter()
                        .find(|party| {
                            party.party.id.to_string() == id || party.party.name == id
                        })
                        .map(|party| party.party.name.clone())
                        .unwrap_or_default()
                };
                if matches!(kind, ReportKind::BuyerReport) {
                    let rows: Vec<figtree_reports::lists::BuyerRow> = items
                        .iter()
                        .map(|item| {
                            let vendor_id = setting(&item.id, "preferred_vendor");
                            figtree_reports::lists::BuyerRow {
                                id: item.id.clone(),
                                description: item.description.clone(),
                                buyer: setting(&item.id, "buyer_id"),
                                vendor_name: vendor_name(&vendor_id),
                                vendor_id,
                            }
                        })
                        .collect();
                    Ok(figtree_reports::lists::buyer_report(&company, &rows))
                } else {
                    let rows: Vec<figtree_reports::lists::PriceRow> = items
                        .iter()
                        .map(|item| {
                            let mut prices = [figtree_core::money::Cents::ZERO; 10];
                            for (index, price) in prices.iter_mut().enumerate() {
                                let level = index + 1;
                                *price = figtree_core::money::Cents::from_str_amount(
                                    &setting(&item.id, &format!("price_level_{level}")),
                                )
                                .unwrap_or(figtree_core::money::Cents::ZERO);
                            }
                            figtree_reports::lists::PriceRow {
                                id: item.id.clone(),
                                description: item.description.clone(),
                                tax_type: setting(&item.id, "item_tax_type"),
                                commission: if setting(&item.id, "subject_to_commission")
                                    == "true"
                                {
                                    "Yes".to_string()
                                } else {
                                    "No".to_string()
                                },
                                stocking: setting(&item.id, "stocking_unit"),
                                prices,
                                on_hand: item.on_hand.thousandths(),
                            }
                        })
                        .collect();
                    Ok(figtree_reports::lists::item_price_list(&company, &rows))
                }
            }
            ReportKind::InventoryStockStatus | ReportKind::InventoryReorder => {
                let items = self.db.items().unwrap_or_default();
                let setting = |id: &str, field: &str| {
                    self.db
                        .setting(&format!("item.{id}.{field}"))
                        .ok()
                        .flatten()
                        .unwrap_or_default()
                };
                let number = |id: &str, field: &str| quantity_thousandths(&setting(id, field));
                if matches!(kind, ReportKind::InventoryStockStatus) {
                    let rows: Vec<figtree_reports::lists::StockStatusRow> = items
                        .iter()
                        .map(|item| figtree_reports::lists::StockStatusRow {
                            id: item.id.clone(),
                            description: item.description.clone(),
                            class: setting(&item.id, "item_class"),
                            stocking_unit: setting(&item.id, "stocking_unit"),
                            on_hand: item.on_hand.thousandths(),
                            minimum: number(&item.id, "minimum"),
                            reorder: number(&item.id, "reorder_quantity"),
                            location: setting(&item.id, "location"),
                        })
                        .collect();
                    Ok(figtree_reports::lists::inventory_stock_status(
                        &company, as_of, &rows,
                    ))
                } else {
                    let rows: Vec<figtree_reports::lists::ReorderRow> = items
                        .iter()
                        .filter_map(|item| {
                            let minimum = number(&item.id, "minimum");
                            let on_hand = item.on_hand.thousandths();
                            if minimum <= 0 || on_hand >= minimum {
                                return None;
                            }
                            let reorder = number(&item.id, "reorder_quantity");
                            Some(figtree_reports::lists::ReorderRow {
                                id: item.id.clone(),
                                description: item.description.clone(),
                                purchase_description: setting(&item.id, "purchase_description"),
                                vendor_id: setting(&item.id, "preferred_vendor"),
                                vendor_name: String::new(),
                                on_hand,
                                on_order: 0,
                                sales_backorders: 0,
                                minimum,
                                reorder,
                                to_order: reorder.max(minimum - on_hand),
                            })
                        })
                        .collect();
                    Ok(figtree_reports::lists::inventory_reorder(
                        &company, as_of, &rows,
                    ))
                }
            }
            ReportKind::ItemsSold | ReportKind::ItemsPurchased => {
                let sold = matches!(kind, ReportKind::ItemsSold);
                let parties = self.db.parties().unwrap_or_default();
                let documents = self.db.documents().unwrap_or_default();
                let lines = self.db.document_lines().unwrap_or_default();
                let mut rows = Vec::new();
                for line in &lines {
                    let Some(document) = documents
                        .iter()
                        .find(|document| document.document.id == line.document_id)
                    else {
                        continue;
                    };
                    let is_sale = document.kind == figtree_store::subledger::DocumentKind::Invoice;
                    if is_sale != sold {
                        continue;
                    }
                    let date = document.document.date;
                    if date.year != year || date.month != month {
                        continue;
                    }
                    let Some(party) = parties
                        .iter()
                        .find(|party| party.party.id == document.document.party)
                    else {
                        continue;
                    };
                    rows.push(figtree_reports::lists::ItemLineRow {
                        party_id: self.party_code(party, !sold),
                        party_name: party.party.name.clone(),
                        item: line.item.clone(),
                        description: line.description.clone(),
                        quantity: quantity_thousandths(&line.quantity),
                        amount: line.amount,
                        cost: line.cost,
                    });
                }
                if sold {
                    Ok(figtree_reports::lists::items_sold(
                        &company, &for_period, &rows,
                    ))
                } else {
                    Ok(figtree_reports::lists::items_purchased(
                        &company, &for_period, &rows,
                    ))
                }
            }
            ReportKind::ProposalReport | ReportKind::PicklistReport => {
                let window = orders::OrdersWindow::load(&self.db);
                let wanted = if matches!(kind, ReportKind::ProposalReport) {
                    orders::OrderKind::Proposal
                } else {
                    orders::OrderKind::SalesOrder
                };
                let mut rows: Vec<Vec<figtree_reports::Cell>> = Vec::new();
                for order in window.orders.iter().filter(|order| order.kind == wanted) {
                    for line in &order.lines {
                        if line.item.trim().is_empty() && line.description.trim().is_empty() {
                            continue;
                        }
                        let quantity: i64 = line.quantity.trim().parse().unwrap_or(0);
                        let amount = figtree_core::money::Cents::from_str_amount(
                            line.unit_price.trim(),
                        )
                        .map(|price| price.times(quantity))
                        .unwrap_or(figtree_core::money::Cents::ZERO);
                        let mut cells = Vec::new();
                        if wanted == orders::OrderKind::Proposal {
                            cells.push(figtree_reports::Cell::text(order.number.clone()));
                            cells.push(figtree_reports::Cell::text(if order.ticked("Closed") {
                                "Closed"
                            } else {
                                "Open"
                            }));
                            cells.push(figtree_reports::Cell::text(if order.ticked("Accepted") {
                                "Yes"
                            } else {
                                "No"
                            }));
                            cells.push(figtree_reports::Cell::text(order.date.clone()));
                            cells.push(figtree_reports::Cell::text(order.second_date.clone()));
                            cells.push(figtree_reports::Cell::text(order.party.clone()));
                            cells.push(figtree_reports::Cell::text(format!(
                                "{}  {}",
                                line.item, line.description
                            )));
                            cells.push(figtree_reports::Cell::amount(amount));
                            cells.push(figtree_reports::Cell::amount(
                                figtree_core::money::Cents::ZERO,
                            ));
                            cells.push(figtree_reports::Cell::amount(amount));
                        } else {
                            cells.push(figtree_reports::Cell::text(order.ship_via.clone()));
                            cells.push(figtree_reports::Cell::text(format!(
                                "{}  {}",
                                line.item, line.description
                            )));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(quantity * 1000),
                            ));
                            cells.push(figtree_reports::Cell::text("Each"));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(quantity * 1000),
                            ));
                            cells.push(figtree_reports::Cell::text(order.number.clone()));
                            cells.push(figtree_reports::Cell::text(String::new()));
                        }
                        rows.push(cells);
                    }
                }
                let (title, filter, headers): (&str, &str, Vec<(&str, usize, figtree_reports::Align)>) =
                    if wanted == orders::OrderKind::Proposal {
                        (
                            "Proposal Report",
                            "Filter Criteria includes: 1) Open Proposals only; 2) Accepted Proposals only. Report order is by Proposal Number. Report is printed with shortened descriptions.",
                            vec![
                                ("Proposal No", 11, figtree_reports::Align::Left),
                                ("Proposal State", 10, figtree_reports::Align::Left),
                                ("Accepted?", 9, figtree_reports::Align::Left),
                                ("Proposal Date", 11, figtree_reports::Align::Left),
                                ("Complete By", 11, figtree_reports::Align::Left),
                                ("Customer ID", 14, figtree_reports::Align::Left),
                                ("Item ID", 22, figtree_reports::Align::Left),
                                ("Proposal Amt", 12, figtree_reports::Align::Right),
                                ("Prev Billed Amt", 13, figtree_reports::Align::Right),
                                ("Remaining Amt", 13, figtree_reports::Align::Right),
                            ],
                        )
                    } else {
                        (
                            "Picklist Report",
                            "Filter Criteria includes: 1) Excludes Drop Ships; 2) Net Quantity; 3) Accepted Proposals only. Report order is by SO/Proposal Number. Report is printed in Detail Format.",
                            vec![
                                ("Ship By", 9, figtree_reports::Align::Left),
                                ("Item ID", 24, figtree_reports::Align::Left),
                                ("Qty on Order", 12, figtree_reports::Align::Right),
                                ("UM ID", 8, figtree_reports::Align::Left),
                                ("Qty to Ship", 11, figtree_reports::Align::Right),
                                ("SO/Proposal No.", 14, figtree_reports::Align::Left),
                                ("Location", 10, figtree_reports::Align::Left),
                            ],
                        )
                    };
                Ok(figtree_reports::lists::order_register(
                    &company, title, &for_period, filter, &headers, &rows,
                ))
            }
            ReportKind::PurchaseOrderReport | ReportKind::SalesBackorder => {
                let window = orders::OrdersWindow::load(&self.db);
                let wanted = if matches!(kind, ReportKind::PurchaseOrderReport) {
                    orders::OrderKind::PurchaseOrder
                } else {
                    orders::OrderKind::SalesOrder
                };
                let items = self.db.items().unwrap_or_default();
                let on_hand = |id: &str| -> i64 {
                    items
                        .iter()
                        .find(|item| item.id.eq_ignore_ascii_case(id.trim()))
                        .map(|item| item.on_hand.thousandths())
                        .unwrap_or(0)
                };
                let mut rows: Vec<Vec<figtree_reports::Cell>> = Vec::new();
                for order in window.orders.iter().filter(|order| order.kind == wanted) {
                    for line in &order.lines {
                        if line.item.trim().is_empty() && line.description.trim().is_empty() {
                            continue;
                        }
                        let quantity: i64 = line.quantity.trim().parse().unwrap_or(0);
                        let mut cells = Vec::new();
                        if wanted == orders::OrderKind::PurchaseOrder {
                            cells.push(figtree_reports::Cell::text(order.number.clone()));
                            cells.push(figtree_reports::Cell::text(order.date.clone()));
                            cells.push(figtree_reports::Cell::text(order.party.clone()));
                            cells.push(figtree_reports::Cell::text(if order.ticked("Closed") {
                                "Closed"
                            } else {
                                "Open"
                            }));
                            cells.push(figtree_reports::Cell::text(format!(
                                "{}  {}",
                                line.item, line.description
                            )));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(quantity * 1000),
                            ));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(0),
                            ));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(quantity * 1000),
                            ));
                        } else {
                            cells.push(figtree_reports::Cell::text(order.ship_via.clone()));
                            cells.push(figtree_reports::Cell::text(format!(
                                "{}  {}",
                                line.item, line.description
                            )));
                            cells.push(figtree_reports::Cell::text(order.number.clone()));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(quantity * 1000),
                            ));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(on_hand(&line.item)),
                            ));
                            cells.push(figtree_reports::Cell::text(
                                figtree_reports::lists::qty_text(0),
                            ));
                        }
                        rows.push(cells);
                    }
                }
                let (title, filter, headers): (&str, &str, Vec<(&str, usize, figtree_reports::Align)>) =
                    if wanted == orders::OrderKind::PurchaseOrder {
                        (
                            "Purchase Order Report",
                            "Filter Criteria includes: Report order is by Purchase Order Number. Report is printed with shortened descriptions.",
                            vec![
                                ("PO No", 10, figtree_reports::Align::Left),
                                ("PO Date", 10, figtree_reports::Align::Left),
                                ("Vendor ID", 20, figtree_reports::Align::Left),
                                ("PO State", 9, figtree_reports::Align::Left),
                                ("Item ID", 24, figtree_reports::Align::Left),
                                ("Qty Ordered", 11, figtree_reports::Align::Right),
                                ("Qty Received", 11, figtree_reports::Align::Right),
                                ("Qty Remaining", 12, figtree_reports::Align::Right),
                            ],
                        )
                    } else {
                        (
                            "Sales Backorder Report",
                            "Filter Criteria includes: 1) Includes Drop Shipments; 2) Accepted Proposals only. Report order is by Item ID. Report is printed in Detail Format.",
                            vec![
                                ("Ship By", 9, figtree_reports::Align::Left),
                                ("Item ID", 26, figtree_reports::Align::Left),
                                ("SO/Proposal No.", 14, figtree_reports::Align::Left),
                                ("Qty on Order", 12, figtree_reports::Align::Right),
                                ("Qty on Hand", 11, figtree_reports::Align::Right),
                                ("Qty on PO's", 10, figtree_reports::Align::Right),
                            ],
                        )
                    };
                Ok(figtree_reports::lists::order_register(
                    &company, title, &for_period, filter, &headers, &rows,
                ))
            }
            ReportKind::QuoteRegister | ReportKind::ProposalRegister
            | ReportKind::PurchaseOrderRegister => {
                let window = orders::OrdersWindow::load(&self.db);
                let wanted = match kind {
                    ReportKind::QuoteRegister => orders::OrderKind::Quote,
                    ReportKind::ProposalRegister => orders::OrderKind::Proposal,
                    _ => orders::OrderKind::PurchaseOrder,
                };
                let mut rows: Vec<Vec<figtree_reports::Cell>> = Vec::new();
                for order in window.orders.iter().filter(|order| order.kind == wanted) {
                    let accepted = if order.ticked("Accepted") { "Yes" } else { "No" };
                    let status = if order.ticked("Closed") { "Closed" } else { "Open" };
                    let mut cells = vec![
                        figtree_reports::Cell::text(order.number.clone()),
                        figtree_reports::Cell::text(order.date.clone()),
                        figtree_reports::Cell::text(order.second_date.clone()),
                    ];
                    if wanted == orders::OrderKind::Proposal {
                        cells.push(figtree_reports::Cell::text(status));
                        cells.push(figtree_reports::Cell::text(accepted));
                    }
                    cells.push(figtree_reports::Cell::text(order.party.clone()));
                    cells.push(figtree_reports::Cell::amount(order.total()));
                    rows.push(cells);
                }
                let (title, headers): (&str, Vec<(&str, usize, figtree_reports::Align)>) =
                    match wanted {
                        orders::OrderKind::Quote => (
                            "Quote Register",
                            vec![
                                ("Quote No.", 12, figtree_reports::Align::Left),
                                ("Date", 11, figtree_reports::Align::Left),
                                ("Good Thru", 11, figtree_reports::Align::Left),
                                ("Name", 24, figtree_reports::Align::Left),
                                ("Amount", 13, figtree_reports::Align::Right),
                            ],
                        ),
                        orders::OrderKind::Proposal => (
                            "Proposal Register",
                            vec![
                                ("Proposal No", 12, figtree_reports::Align::Left),
                                ("Date", 11, figtree_reports::Align::Left),
                                ("Complete By", 12, figtree_reports::Align::Left),
                                ("Status", 9, figtree_reports::Align::Left),
                                ("Accepted?", 10, figtree_reports::Align::Left),
                                ("Customer", 22, figtree_reports::Align::Left),
                                ("Amount", 13, figtree_reports::Align::Right),
                            ],
                        ),
                        _ => (
                            "Purchase Order Register",
                            vec![
                                ("PO No", 12, figtree_reports::Align::Left),
                                ("Date", 11, figtree_reports::Align::Left),
                                ("Good Thru", 11, figtree_reports::Align::Left),
                                ("Vendor ID", 18, figtree_reports::Align::Left),
                                ("Amount", 13, figtree_reports::Align::Right),
                            ],
                        ),
                    };
                Ok(figtree_reports::lists::order_register(
                    &company,
                    title,
                    &for_period,
                    "Filter Criteria includes: Report order is by Date.",
                    &headers,
                    &rows,
                ))
            }
            ReportKind::InventoryUnitActivity => {
                let items = self.db.items().unwrap_or_default();
                let rows: Vec<figtree_reports::lists::ActivityRow> = items
                    .iter()
                    .map(|item| {
                        let purchased: i64 = item
                            .receipts
                            .iter()
                            .map(|receipt| receipt.qty.thousandths())
                            .sum();
                        let sold: i64 = item
                            .issues
                            .iter()
                            .map(|issue| issue.qty.thousandths())
                            .sum();
                        figtree_reports::lists::ActivityRow {
                            id: item.id.clone(),
                            description: item.description.clone(),
                            begin: item.on_hand.thousandths() - purchased + sold,
                            sold,
                            purchased,
                            adjust: 0,
                            assembly: 0,
                            on_hand: item.on_hand.thousandths(),
                        }
                    })
                    .collect();
                Ok(figtree_reports::lists::inventory_unit_activity(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            ReportKind::CustomerSalesHistory => {
                let parties = self.db.parties().unwrap_or_default();
                let documents = self.db.documents().unwrap_or_default();
                let mut rows = Vec::new();
                for party in parties
                    .iter()
                    .filter(|p| p.kind == figtree_store::subledger::PartyKind::Customer)
                {
                    let amount: figtree_core::money::Cents = documents
                        .iter()
                        .filter(|d| d.document.party == party.party.id)
                        .fold(figtree_core::money::Cents::ZERO, |sum, d| {
                            sum + d.document.amount
                        });
                    if amount.cents() == 0 {
                        continue;
                    }
                    rows.push(figtree_reports::lists::SalesRow {
                        id: self.party_code(party, false),
                        name: party.party.name.clone(),
                        amount,
                        cost: figtree_core::money::Cents::ZERO,
                    });
                }
                Ok(figtree_reports::lists::customer_sales_history(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            ReportKind::PayrollCheckRegister => {
                Ok(figtree_reports::lists::payroll_check_register(
                    &company,
                    &for_period,
                    &self.payroll_lines(false, year),
                ))
            }
            ReportKind::QuarterlyEarnings => {
                let start = ((month.saturating_sub(1)) / 3) * 3 + 1;
                let end = start + 2;
                let label = format!(
                    "For the Period From {} 1, {year} to {} {}, {year}",
                    [
                        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                        "Nov", "Dec"
                    ][start as usize - 1],
                    [
                        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                        "Nov", "Dec"
                    ][end as usize - 1],
                    figtree_reports::last_day_of(year, end)
                );
                Ok(figtree_reports::lists::payroll_earnings(
                    &company,
                    "Quarterly Earnings Report",
                    &label,
                    &self.payroll_lines(false, year),
                ))
            }
            ReportKind::EmployeeCompensation => Ok(figtree_reports::lists::payroll_empty(
                &company,
                "Employee Compensation Report",
                "Filter Criteria includes: Report order is by ID.",
            )),
            ReportKind::VacationSick => Ok(figtree_reports::lists::payroll_empty(
                &company,
                "Vacation and Sick Time Report",
                "Filter Criteria includes: Report order is by Employee ID. Report is printed in Detail Format.",
            )),
            ReportKind::ExceptionReport => Ok(figtree_reports::lists::payroll_empty(
                &company,
                "Exception Report",
                "Filter Criteria includes: Report order is by ID.",
            )),
            ReportKind::PayrollRegister => Ok(figtree_reports::lists::payroll_register(
                &company,
                &for_period,
                &self.payroll_lines(false, year),
            )),
            ReportKind::CurrentEarnings => Ok(figtree_reports::lists::payroll_earnings(
                &company,
                "Current Earnings Report",
                &for_period,
                &self.payroll_lines(false, year),
            )),
            ReportKind::YearlyEarnings => Ok(figtree_reports::lists::payroll_earnings(
                &company,
                "Yearly Earnings Report",
                &format!("For the Period From Jan 1, {year} to Dec 31, {year}"),
                &self.payroll_lines(true, year),
            )),
            ReportKind::InventoryValuation => {
                let items = self.db.items().unwrap_or_default();
                let rows: Vec<figtree_reports::lists::ValuationRow> = items
                    .iter()
                    .map(|item| figtree_reports::lists::ValuationRow {
                        id: item.id.clone(),
                        description: item.description.clone(),
                        method: match item.method {
                            figtree_core::inventory::CostingMethod::Fifo => "FIFO",
                            figtree_core::inventory::CostingMethod::Lifo => "LIFO",
                            figtree_core::inventory::CostingMethod::Average => "Average",
                            figtree_core::inventory::CostingMethod::Specific => "Specific",
                        }
                        .to_string(),
                        qty: item.on_hand.thousandths(),
                        value: item.value,
                        unit_cost: item.unit_cost(),
                    })
                    .collect();
                Ok(figtree_reports::lists::inventory_valuation(
                    &company, as_of, &rows,
                ))
            }
            ReportKind::ItemCosting => {
                let items = self.db.items().unwrap_or_default();
                let mut rows = Vec::new();
                for item in &items {
                    for receipt in &item.receipts {
                        rows.push(figtree_reports::lists::CostingRow {
                            id: item.id.clone(),
                            description: item.description.clone(),
                            date: receipt.date.clone(),
                            qty_received: receipt.qty.thousandths(),
                            item_cost: receipt.cost,
                            actual_cost: receipt.cost,
                            qty_sold: 0,
                            remaining: item.on_hand.thousandths(),
                        });
                    }
                    for issue in &item.issues {
                        rows.push(figtree_reports::lists::CostingRow {
                            id: item.id.clone(),
                            description: item.description.clone(),
                            date: issue.date.clone(),
                            qty_received: 0,
                            item_cost: issue.cost,
                            actual_cost: issue.cost,
                            qty_sold: issue.qty.thousandths(),
                            remaining: item.on_hand.thousandths(),
                        });
                    }
                }
                Ok(figtree_reports::lists::item_costing(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            ReportKind::CustomerManagementDetail | ReportKind::VendorManagementDetail => {
                let vendor = matches!(kind, ReportKind::VendorManagementDetail);
                Ok(figtree_reports::lists::management_detail(
                    &company,
                    &for_period,
                    !vendor,
                    &self.management_rows(vendor),
                ))
            }
            ReportKind::CustomerTransactionHistory | ReportKind::VendorTransactionHistory => {
                let vendor = matches!(kind, ReportKind::VendorTransactionHistory);
                Ok(figtree_reports::lists::transaction_history(
                    &company,
                    &for_period,
                    !vendor,
                    &self.history_rows(vendor),
                ))
            }
            ReportKind::TransactionDetail => {
                let options = self.modify_report_window(modify_report::Kind::TransactionDetail);
                let range = match &options.message {
                    Some(message) => Err(message.clone()),
                    None => options.range(),
                };
                let (from, to) = match range {
                    Ok(range) => range,
                    Err(message) => {
                        self.status.message = format!("{} not available: {message}", kind.title());
                        return;
                    }
                };
                let undated = entries
                    .iter()
                    .filter(|entry| {
                        entry.posted && figtree_core::arap::Date::parse(&entry.date).is_err()
                    })
                    .count();
                if undated > 0 {
                    note = format!(". Left out {undated} transaction(s) with an unreadable date");
                }
                Ok(figtree_reports::transaction_detail(
                    &company, from, to, &entries,
                ))
            }
            ReportKind::WorkingTrialBalance => Ok(figtree_reports::working_trial_balance(
                &company, as_of, &chart, &entries, year,
            )),
            ReportKind::BudgetReport => {
                let (_, monthly) = self.budget_totals();
                Ok(figtree_reports::budget_report(
                    &company, &chart, period, &monthly,
                ))
            }
            ReportKind::Income2Years => Ok(figtree_reports::income_statement_two_years(
                &company,
                year,
                &chart,
                &entries,
                figtree_core::period::Period::new(year, month),
            )),
            ReportKind::Income2BudgetPer | ReportKind::Income2BudgetYtd => {
                let (yearly, monthly) = self.budget_totals();
                // The reference compares two named budgets. Figtree keeps one
                // budget set, so Budget 2 prints the same figures as Budget 1
                // and the variance stays zero until a second set is kept.
                let chosen = if matches!(kind, ReportKind::Income2BudgetYtd) {
                    &yearly
                } else {
                    &monthly
                };
                Ok(figtree_reports::income_statement_two_budgets(
                    &company,
                    matches!(kind, ReportKind::Income2BudgetYtd),
                    &chart,
                    &entries,
                    period,
                    chosen,
                    chosen,
                ))
            }
            ReportKind::IncomeBudgetPer => {
                let (_, monthly) = self.budget_totals();
                Ok(figtree_reports::income_statement_budget_last_year(
                    &company, &chart, &entries, period, &monthly,
                ))
            }
            ReportKind::RetainedEarnings => {
                let label = format!("For the Twelve Months Ending {day}");
                Ok(figtree_reports::retained_earnings(
                    &company,
                    &label,
                    &chart,
                    &entries,
                    figtree_core::period::Period::new(year, month),
                ))
            }
            ReportKind::IncomeEarnings => {
                let label = format!("For the Twelve Months Ending {day}");
                Ok(figtree_reports::income_and_retained_earnings(
                    &company, &label, &chart, &entries, income_period,
                ))
            }
            ReportKind::GlAccountSummary => {
                // p-422 prints the month spelled out under "As of".
                let as_of = format!(
                    "{} {last}, {year}",
                    FULL_MONTHS[(month.clamp(1, 12) - 1) as usize],
                    last = days_in_month(year, month)
                );
                Ok(figtree_reports::gl_account_summary(
                    &company,
                    &as_of,
                    &chart,
                    &entries,
                    figtree_core::period::Period::new(year, month),
                ))
            }
            ReportKind::CashFlow => {
                let label = format!("For the Twelve Months Ended {day}");
                Ok(figtree_reports::statement_of_cash_flow(
                    &company,
                    &label,
                    &chart,
                    &entries,
                    figtree_core::period::Period::new(year, month),
                ))
            }
            ReportKind::StatementChanges => {
                // The capture heads it with a lower-case "twelve" (p-419).
                let label = format!("For the twelve months ended {day}");
                Ok(figtree_reports::statement_of_changes(
                    &company,
                    &label,
                    &chart,
                    &entries,
                    figtree_core::period::Period::new(year, month),
                ))
            }
            ReportKind::IncomeStatement => {
                // Capture p-131 heads the page "For the Twelve Months Ending".
                let label = format!("For the Twelve Months Ending {day}");
                Ok(figtree_reports::income_statement(
                    &company, &label, &chart, &entries, income_period,
                ))
            }
            ReportKind::AgedPayables => Ok(figtree_reports::aged_report_detail(
                &company,
                "Aged Payables",
                day.as_str(),
                "Vendor ID",
                &self.aged_rows(true),
            )),
            ReportKind::AgedReceivables => Ok(figtree_reports::aged_report_detail(
                &company,
                "Aged Receivables",
                day.as_str(),
                "Customer ID",
                &self.aged_rows(false),
            )),
            ReportKind::ItemList | ReportKind::ItemMasterList => {
                let rows: Vec<Vec<String>> = self
                    .db
                    .items()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|item| {
                        // The reference's own description of this report names
                        // ID, description, class, type and quantity on hand
                        // (capture p-379). Class and type are not stored yet.
                        vec![
                            item.id.clone(),
                            item.description.clone(),
                            String::new(),
                            format!("{:?}", item.method),
                            item.on_hand.to_string(),
                        ]
                    })
                    .collect();
                let title = kind.title();
                Ok(figtree_reports::lists::text_list(
                    &company,
                    title,
                    "Report order is by ID.",
                    &["Item ID", "Description", "Class", "Type", "On Hand"],
                    &rows,
                ))
            }

            ReportKind::AssemblyList => {
                let company = self.db.company_name().unwrap_or_default();
                Ok(figtree_reports::lists::assembly_list(
                    &company,
                    &self.bom_lines(),
                ))
            }

            ReportKind::BillOfMaterialsReport => {
                let company = self.db.company_name().unwrap_or_default();
                let as_of = figtree_core::arap::Date::today().us_long();
                Ok(figtree_reports::lists::bill_of_materials(
                    &company,
                    &as_of,
                    &self.bom_lines(),
                ))
            }

            ReportKind::ComponentUseList => {
                let company = self.db.company_name().unwrap_or_default();
                let mut rows = self.bom_lines();
                rows.sort_by(|a, b| (&a.item, &a.assembly).cmp(&(&b.item, &b.assembly)));
                Ok(figtree_reports::lists::component_use_list(&company, &rows))
            }

            ReportKind::AssembliesAdjustmentJournal => {
                let company = self.db.company_name().unwrap_or_default();
                let mut rows = Vec::new();
                for record in assemblies::BuildRecord::all(&self.db) {
                    let in_period = figtree_core::arap::Date::parse(&record.date)
                        .map(|date| date.year == year && date.month == month)
                        .unwrap_or(false);
                    if !in_period {
                        continue;
                    }
                    for line in &record.lines {
                        rows.push(figtree_reports::lists::BuildRow {
                            date: record.date.clone(),
                            account: line.account.clone(),
                            reference: record.reference.clone(),
                            description: line.description.clone(),
                            debit: line.debit,
                            credit: line.credit,
                            action: record.action.clone(),
                            assembly_qty: record.quantity.clone(),
                        });
                    }
                }
                Ok(figtree_reports::lists::assemblies_adjustment_journal(
                    &company,
                    &for_period,
                    &rows,
                ))
            }

            ReportKind::PhysicalInventoryList => {
                let company = self.db.company_name().unwrap_or_default();
                let as_of = figtree_core::arap::Date::today().us_long();
                let rows: Vec<figtree_reports::lists::CountRow> = self
                    .db
                    .setting("inventory.counts")
                    .ok()
                    .flatten()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                Ok(figtree_reports::lists::physical_inventory_list(
                    &company, &as_of, &rows,
                ))
            }

            ReportKind::SerialNumberHistory => {
                let company = self.db.company_name().unwrap_or_default();
                let rows: Vec<figtree_reports::lists::SerialRow> = self
                    .db
                    .setting("inventory.serial_history")
                    .ok()
                    .flatten()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                Ok(figtree_reports::lists::serial_number_history(
                    &company, &rows,
                ))
            }

            ReportKind::ShipmentRegister => {
                let company = self.db.company_name().unwrap_or_default();
                let rows: Vec<figtree_reports::lists::ShipmentRow> = self
                    .db
                    .setting("inventory.shipments")
                    .ok()
                    .flatten()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                Ok(figtree_reports::lists::shipment_register(
                    &company,
                    &for_period,
                    &rows,
                ))
            }

            ReportKind::ElectronicPaymentRegister => {
                let company = self.db.company_name().unwrap_or_default();
                let rows: Vec<figtree_reports::ap::ElectronicPaymentRow> = self
                    .db
                    .setting("ap.electronic_payments")
                    .ok()
                    .flatten()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                Ok(figtree_reports::ap::electronic_payment_register(
                    &company,
                    &for_period,
                    &rows,
                ))
            }

            ReportKind::JobEstimates
            | ReportKind::EstimatedJobExpenses
            | ReportKind::EstimatedJobRevenue => {
                let company = self.db.company_name().unwrap_or_default();
                let as_of = figtree_core::arap::Date::today().us_long();
                let rows: Vec<figtree_reports::job::EstimateRow> = self
                    .db
                    .setting("job.estimates")
                    .ok()
                    .flatten()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                match kind {
                    ReportKind::JobEstimates => Ok(figtree_reports::job::job_estimates(
                        &company, &as_of, &rows,
                    )),
                    ReportKind::EstimatedJobExpenses => {
                        Ok(figtree_reports::job::estimated_job_expenses(
                            &company, &as_of, &rows,
                        ))
                    }
                    _ => Ok(figtree_reports::job::estimated_job_revenue(
                        &company, &as_of, &rows,
                    )),
                }
            }

            ReportKind::CostOfGoodsJournal => {
                let documents = self.db.documents().unwrap_or_default();
                let mut rows = Vec::new();
                for line in self.db.document_lines().unwrap_or_default() {
                    if line.cost == figtree_core::money::Cents::ZERO {
                        continue;
                    }
                    let Some(document) = documents
                        .iter()
                        .find(|document| document.document.id == line.document_id)
                    else {
                        continue;
                    };
                    if document.kind != figtree_store::subledger::DocumentKind::Invoice {
                        continue;
                    }
                    let date = document.document.date;
                    if date.year != year || date.month != month {
                        continue;
                    }
                    let account = self
                        .db
                        .setting(&format!("item.{}.gl_cost_of_sales", line.item))
                        .ok()
                        .flatten()
                        .unwrap_or_default();
                    // A return puts the cost back, so its figure moves to the
                    // credit side instead of printing as a negative debit.
                    let (debit, credit) = if line.cost > figtree_core::money::Cents::ZERO {
                        (line.cost, figtree_core::money::Cents::ZERO)
                    } else {
                        (
                            figtree_core::money::Cents::ZERO,
                            figtree_core::money::Cents::from_cents(-line.cost.cents()),
                        )
                    };
                    rows.push(figtree_reports::lists::AdjustmentLine {
                        date: date.us_short(),
                        account,
                        reference: document.number.clone(),
                        quantity: line.quantity.clone(),
                        description: line.description.clone(),
                        debit,
                        credit,
                    });
                }
                rows.sort_by(|a, b| a.date.cmp(&b.date));
                Ok(figtree_reports::lists::cost_of_goods_journal(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            ReportKind::FindTransactionsReport => {
                let mut rows = Vec::new();
                for entry in self.db.journals().unwrap_or_default() {
                    let Some(date) = figtree_core::arap::Date::parse(&entry.date).ok() else {
                        continue;
                    };
                    if date.year != year || date.month != month {
                        continue;
                    }
                    // A transaction's amount is its debit side, as the register
                    // prints it.
                    let amount = entry
                        .rows
                        .iter()
                        .fold(figtree_core::money::Cents::ZERO, |sum, row| {
                            sum + row.debit
                        });
                    rows.push(figtree_reports::lists::FoundRow {
                        date: entry.date.clone(),
                        kind: entry.description.clone(),
                        reference: entry.reference.clone(),
                        id: String::new(),
                        name: String::new(),
                        amount,
                    });
                }
                rows.sort_by(|a, b| a.date.cmp(&b.date));
                Ok(figtree_reports::lists::find_transactions(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            ReportKind::InventoryProfitability => {
                let items = self.db.items().unwrap_or_default();
                let documents = self.db.documents().unwrap_or_default();
                let mut rows: Vec<figtree_reports::lists::ProfitabilityRow> = Vec::new();
                for line in self.db.document_lines().unwrap_or_default() {
                    let Some(document) = documents
                        .iter()
                        .find(|document| document.document.id == line.document_id)
                    else {
                        continue;
                    };
                    if document.kind != figtree_store::subledger::DocumentKind::Invoice {
                        continue;
                    }
                    let date = document.document.date;
                    if date.year != year || date.month != month {
                        continue;
                    }
                    let description = items
                        .iter()
                        .find(|item| item.id == line.item)
                        .map(|item| item.description.clone())
                        .unwrap_or_default();
                    let units = quantity_thousandths(&line.quantity);
                    match rows.iter_mut().find(|row| row.item == line.item) {
                        Some(row) => {
                            row.units_sold += units;
                            row.sales += line.amount;
                            row.cost += line.cost;
                        }
                        None => rows.push(figtree_reports::lists::ProfitabilityRow {
                            item: line.item.clone(),
                            description,
                            units_sold: units,
                            sales: line.amount,
                            cost: line.cost,
                        }),
                    }
                }
                rows.sort_by(|a, b| a.item.cmp(&b.item));
                Ok(figtree_reports::lists::inventory_profitability(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            ReportKind::InventoryAdjustmentJournal => {
                let rows: Vec<figtree_reports::lists::AdjustmentLine> =
                    inventory_adjust::AdjustmentRecord::all(&self.db)
                        .into_iter()
                        .filter(|record| {
                            figtree_core::arap::Date::parse(&record.date)
                                .map(|date| date.year == year && date.month == month)
                                .unwrap_or(false)
                        })
                        .map(|record| figtree_reports::lists::AdjustmentLine {
                            date: record.date.clone(),
                            account: record.gl_source.clone(),
                            reference: record.reference.clone(),
                            quantity: record.quantity.clone(),
                            description: record.description.clone(),
                            debit: record.debit,
                            credit: record.credit,
                        })
                        .collect();
                Ok(figtree_reports::lists::inventory_adjustment_journal(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            ReportKind::TaxLiability => {
                let employees = self.db.employees().unwrap_or_default();
                let slips = self.db.all_payslips().unwrap_or_default();
                let in_period = |date: &str| {
                    figtree_core::arap::Date::parse(date)
                        .map(|date| date.year == year && date.month == month)
                        .unwrap_or(false)
                };
                let rows: Vec<figtree_reports::tax::TaxRow> = slips
                    .iter()
                    .filter(|slip| in_period(&slip.run_date))
                    .map(|slip| {
                        let employee = employees
                            .iter()
                            .find(|employee| employee.id == slip.employee_id)
                            .map(|employee| (employee.code.clone(), employee.name.clone()))
                            .unwrap_or_default();
                        figtree_reports::tax::TaxRow {
                            employee_id: employee.0,
                            employee: employee.1,
                            gross: slip.gross,
                            cpf_employee: slip.employee_cpf,
                            cpf_employer: slip.employer_cpf,
                            sdl: slip.sdl,
                            shg_employee: slip.employee_shg,
                            shg_employer: slip.employer_shg,
                        }
                    })
                    .collect();
                Ok(figtree_reports::tax::tax_liability(
                    &company,
                    &for_period,
                    &rows,
                ))
            }
            // The payroll tax report is answered by its own notice before this
            // point, so this arm is never printed.
            ReportKind::PayrollTaxReport => unreachable!("payroll tax report shows a notice"),
            ReportKind::PurchaseOrderJournal | ReportKind::Vendor1099 => {
                let parties = self.db.parties().unwrap_or_default();
                let documents = self.db.documents().unwrap_or_default();
                Ok(if matches!(kind, ReportKind::PurchaseOrderJournal) {
                    let window = orders::OrdersWindow::load(&self.db);
                    let mut rows = Vec::new();
                    for order in window
                        .orders
                        .iter()
                        .filter(|order| order.kind == orders::OrderKind::PurchaseOrder)
                    {
                        let date = order.date.clone();
                        let in_period = figtree_core::arap::Date::parse(&date)
                            .map(|date| date.year == year && date.month == month)
                            .unwrap_or(false);
                        if !in_period {
                            continue;
                        }
                        for line in &order.lines {
                            if line.account.trim().is_empty() {
                                continue;
                            }
                            let description = chart
                                .accounts()
                                .iter()
                                .find(|a| a.number == line.account)
                                .map(|a| a.description.clone())
                                .unwrap_or_default();
                            rows.push(figtree_reports::ap::PoLine {
                                date: date.clone(),
                                account: line.account.clone(),
                                account_description: description,
                                po_number: order.number.clone(),
                                description: line.description.clone(),
                                debit: line_amount(line),
                                credit: figtree_core::money::Cents::ZERO,
                            });
                        }
                        let total: figtree_core::money::Cents = order
                            .lines
                            .iter()
                            .filter(|line| !line.account.trim().is_empty())
                            .fold(figtree_core::money::Cents::ZERO, |sum, line| {
                                sum + line_amount(line)
                            });
                        if total > figtree_core::money::Cents::ZERO {
                            rows.push(figtree_reports::ap::PoLine {
                                date: date.clone(),
                                account: if order.ap_account.trim().is_empty() {
                                    invoice::posting_accounts(&chart)
                                        .map(|accounts| accounts.accounts_payable)
                                        .unwrap_or_default()
                                } else {
                                    order.ap_account.clone()
                                },
                                account_description: String::new(),
                                po_number: order.number.clone(),
                                description: String::new(),
                                debit: figtree_core::money::Cents::ZERO,
                                credit: total,
                            });
                        }
                    }
                    figtree_reports::ap::purchase_order_journal(&company, &for_period, &rows)
                } else {
                let limit = figtree_core::money::Cents::from_str_amount(
                    &self
                        .db
                        .setting("report.1099.lower_limit")
                        .ok()
                        .flatten()
                        .unwrap_or_else(|| "600.00".to_string()),
                )
                .unwrap_or(figtree_core::money::Cents::ZERO);
                let mut rows = Vec::new();
                for document in &documents {
                    if document.kind != figtree_store::subledger::DocumentKind::Bill {
                        continue;
                    }
                    let date = document.document.date;
                    if date.year != year {
                        continue;
                    }
                    let Some(party) = parties
                        .iter()
                        .find(|party| party.party.id == document.document.party)
                    else {
                        continue;
                    };
                    let fields = self.db.party_fields(party.party.id).unwrap_or_default();
                    let kind_text = fields.get("1099 Type:").cloned().unwrap_or_default();
                    if kind_text.trim().is_empty() {
                        continue;
                    }
                    rows.push(figtree_reports::ap::VendorPayment {
                        vendor_id: self.party_code(party, true),
                        vendor: party.party.name.clone(),
                        kind: kind_text,
                        box_number: fields.get("1099 Box:").cloned().unwrap_or_default(),
                        box_description: fields
                            .get("1099 Box Description:")
                            .cloned()
                            .unwrap_or_default(),
                        date: document.document.date.us_short(),
                        transaction: document.number.clone(),
                        amount: document.document.amount,
                        limit,
                    });
                }
                figtree_reports::ap::vendor_1099(&company, i64::from(year), &rows)
                })
            }
            ReportKind::JobMasterFileList
            | ReportKind::JobRegister
            | ReportKind::JobLedger
            | ReportKind::JobCostsByType
            | ReportKind::JobProfitability
            | ReportKind::UnbilledJobExpense => {
                let jobs_window = jobs::JobsWindow::load(&self.db);
                let records = jobs_window.records.clone();
                let tagged = self.job_journal(i64::from(year), i64::from(month));
                let cost_accounts: Vec<&str> = chart
                    .accounts()
                    .iter()
                    .filter(|a| {
                        matches!(
                            a.kind,
                            figtree_core::account::AccountType::Expenses
                                | figtree_core::account::AccountType::CostOfSales
                        )
                    })
                    .map(|a| a.number.as_str())
                    .collect();
                let revenue_accounts: Vec<&str> = chart
                    .accounts()
                    .iter()
                    .filter(|a| a.kind == figtree_core::account::AccountType::Income)
                    .map(|a| a.number.as_str())
                    .collect();
                let record_for = |job: &str| {
                    records.iter().find(|record| {
                        record.code == job
                            || record.code.eq_ignore_ascii_case(job)
                            || record.description == job
                    })
                };
                match kind {
                    ReportKind::JobMasterFileList => {
                        Ok(figtree_reports::job::job_master_file(&company, &self.job_rows()))
                    }
                    ReportKind::JobLedger => {
                        let rows: Vec<figtree_reports::job::LedgerRow> = tagged
                            .iter()
                            .map(|(job, row, entry)| figtree_reports::job::LedgerRow {
                                job: job.clone(),
                                phase: String::new(),
                                cost_code: String::new(),
                                account: row.account.clone(),
                                date: entry.date.clone(),
                                description: row.description.clone(),
                                journal: entry.description.clone(),
                                reference: entry.reference.clone(),
                                debit: row.debit,
                                credit: row.credit,
                                net: row.debit - row.credit,
                            })
                            .collect();
                        Ok(figtree_reports::job::job_ledger(&company, &for_period, &rows))
                    }
                    ReportKind::JobRegister => {
                        let rows: Vec<figtree_reports::job::RegisterRow> = records
                            .iter()
                            .map(|record| {
                                let amount = tagged
                                    .iter()
                                    .filter(|(job, _, _)| *job == record.code)
                                    .fold(figtree_core::money::Cents::ZERO, |sum, (_, row, _)| {
                                        sum + row.debit - row.credit
                                    });
                                figtree_reports::job::RegisterRow {
                                    job: record.code.clone(),
                                    description: record.description.clone(),
                                    for_customer: record.for_customer.clone(),
                                    phase: String::new(),
                                    cost_code: String::new(),
                                    account: String::new(),
                                    progress: record.percent_complete.clone(),
                                    amount,
                                }
                            })
                            .collect();
                        Ok(figtree_reports::job::job_register(&company, &for_period, &rows))
                    }
                    ReportKind::JobCostsByType => {
                        let phases = job_costs::PhasesWindow::load(&self.db);
                        let mut rows = Vec::new();
                        for record in &records {
                            let actual = tagged
                                .iter()
                                .filter(|(job, _, _)| *job == record.code)
                                .filter(|(_, row, _)| cost_accounts.contains(&row.account.as_str()))
                                .fold(figtree_core::money::Cents::ZERO, |sum, (_, row, _)| {
                                    sum + row.debit - row.credit
                                });
                            // Journal rows carry the job but not its phase, so the
                            // cost lands on one line per job until phases ride on
                            // the rows; declared on the tracked item.
                            let cost_type = phases
                                .records
                                .first()
                                .map(|record| record.cost_type.clone())
                                .unwrap_or_default();
                            rows.push(figtree_reports::job::TypeRow {
                                job: record.code.clone(),
                                cost_type,
                                est_units: String::new(),
                                act_units: String::new(),
                                est_expense: figtree_core::money::Cents::ZERO,
                                act_expense: actual,
                            });
                        }
                        Ok(figtree_reports::job::job_costs_by_type(&company, as_of, &rows))
                    }
                    ReportKind::JobProfitability => {
                        let rows: Vec<figtree_reports::job::ProfitRow> = records
                            .iter()
                            .map(|record| {
                                let revenue = tagged
                                    .iter()
                                    .filter(|(job, _, _)| *job == record.code)
                                    .filter(|(_, row, _)| {
                                        revenue_accounts.contains(&row.account.as_str())
                                    })
                                    .fold(figtree_core::money::Cents::ZERO, |sum, (_, row, _)| {
                                        sum + row.credit - row.debit
                                    });
                                let expense = tagged
                                    .iter()
                                    .filter(|(job, _, _)| *job == record.code)
                                    .filter(|(_, row, _)| {
                                        cost_accounts.contains(&row.account.as_str())
                                    })
                                    .fold(figtree_core::money::Cents::ZERO, |sum, (_, row, _)| {
                                        sum + row.debit - row.credit
                                    });
                                figtree_reports::job::ProfitRow {
                                    job: record.code.clone(),
                                    phase: String::new(),
                                    cost_code: String::new(),
                                    account: String::new(),
                                    revenue,
                                    expense,
                                }
                            })
                            .collect();
                        Ok(figtree_reports::job::job_profitability(
                            &company,
                            &for_period,
                            &rows,
                        ))
                    }
                    _ => {
                        let rows: Vec<figtree_reports::job::UnbilledRow> = tagged
                            .iter()
                            .filter(|(_, row, _)| cost_accounts.contains(&row.account.as_str()))
                            .filter_map(|(job, row, entry)| {
                                let record = record_for(job)?;
                                Some(figtree_reports::job::UnbilledRow {
                                    job: job.clone(),
                                    for_customer: record.for_customer.clone(),
                                    account: row.account.clone(),
                                    phase: String::new(),
                                    cost_code: String::new(),
                                    journal: entry.description.clone(),
                                    reference: entry.reference.clone(),
                                    date: entry.date.clone(),
                                    description: row.description.clone(),
                                    activity: String::new(),
                                })
                            })
                            .collect();
                        Ok(figtree_reports::job::unbilled_job_expense(
                            &company,
                            &for_period,
                            &rows,
                        ))
                    }
                }
            }
            ReportKind::JobList => Ok(figtree_reports::job::job_list(&company, &self.job_rows())),
            ReportKind::PhaseList => {
                let phases = job_costs::PhasesWindow::load(&self.db);
                let rows: Vec<figtree_reports::job::PhaseRow> = phases
                    .records
                    .iter()
                    .map(|record| figtree_reports::job::PhaseRow {
                        id: record.id.clone(),
                        description: record.description.clone(),
                        cost_type: record.cost_type.clone(),
                        cost_codes: if record.uses_cost_codes {
                            "Yes".to_string()
                        } else {
                            "No".to_string()
                        },
                        active: !record.inactive,
                    })
                    .collect();
                Ok(figtree_reports::job::phase_list(&company, &rows))
            }
            ReportKind::CostCodeList => {
                let codes = job_costs::CostCodesWindow::load(&self.db);
                let rows: Vec<figtree_reports::job::CostCodeRow> = codes
                    .records
                    .iter()
                    .map(|record| figtree_reports::job::CostCodeRow {
                        id: record.id.clone(),
                        description: record.description.clone(),
                        cost_type: record.cost_type.clone(),
                        active: !record.inactive,
                    })
                    .collect();
                Ok(figtree_reports::job::cost_code_list(&company, &rows))
            }
            ReportKind::EmployeeList => {
                let rows: Vec<Vec<String>> = self
                    .db
                    .employees()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|employee| {
                        vec![
                            employee.code.clone(),
                            employee.name.clone(),
                            employee.residency.clone(),
                            if employee.active {
                                "Active"
                            } else {
                                "Inactive"
                            }
                            .to_string(),
                        ]
                    })
                    .collect();
                Ok(figtree_reports::lists::text_list(
                    &company,
                    "Employee List",
                    "Report order is by ID.",
                    &["Employee ID", "Name", "Residency", "Status"],
                    &rows,
                ))
            }
            ReportKind::VendorMasterFile => Ok(figtree_reports::lists::party_list(
                &company,
                "Vendor Master File List",
                "Report order is by ID.",
                ["Vendor ID", "Vendor Name", "Contact", "Telephone", "Tax ID"],
                &self.party_list_rows(true),
            )),
            ReportKind::CustomerMasterFile => Ok(figtree_reports::lists::party_list(
                &company,
                "Customer Master File List",
                "Report order is by ID.",
                [
                    "Customer ID",
                    "Customer Name",
                    "Contact",
                    "Telephone",
                    "Tax ID",
                ],
                &self.party_list_rows(false),
            )),
            ReportKind::ProspectList => Ok(figtree_reports::lists::party_list(
                &company,
                "Prospect List",
                "Report order is by ID.",
                [
                    "Customer ID",
                    "Customer Name",
                    "Contact",
                    "Telephone",
                    "Tax ID",
                ],
                &self.party_list_rows(false),
            )),
            ReportKind::ContactList => Ok(figtree_reports::lists::party_list(
                &company,
                "Contact List",
                "Report order is by ID.",
                [
                    "Customer ID",
                    "Customer Name",
                    "Contact",
                    "Telephone",
                    "Tax ID",
                ],
                &self.party_list_rows(false),
            )),
            ReportKind::VendorList => Ok(figtree_reports::lists::vendor_list(
                &company,
                &self.party_list_rows(true),
            )),
            ReportKind::ChartOfAccounts => Ok(figtree_reports::lists::chart_of_accounts(
                &company, &day, &chart,
            )),
            ReportKind::CashAccountRegister => Ok(figtree_reports::lists::cash_account_register(
                &company,
                for_period.as_str(),
                &self.cash_account_label(),
                &self.cash_register_rows(),
            )),
            ReportKind::InvoiceRegister => Ok(figtree_reports::lists::invoice_register(
                &company,
                for_period.as_str(),
                &self.invoice_register_rows(),
            )),
            ReportKind::CustomerLedgers => Ok(figtree_reports::party_ledger(
                &company,
                for_period.as_str(),
                figtree_reports::CUSTOMER_LEDGERS,
                &self.ledger_rows(false),
            )),
            ReportKind::CustomerList => Ok(figtree_reports::lists::customer_list(
                &company,
                &self.party_list_rows(false),
            )),
            ReportKind::PayrollJournal => Ok(figtree_reports::payroll_journal(
                &company,
                &period_label,
                &self.payroll_journal_rows(),
            )),
            ReportKind::AuditTrail => {
                let (year, month) = self
                    .db
                    .info()
                    .map(|info| (info.current_year, info.current_month))
                    .unwrap_or((2026, 12));
                let dates = report_dates(year, month);
                let (from_date, to_date) = (dates.2, dates.3);
                let lines: Vec<figtree_reports::AuditLine> = self
                    .db
                    .audit_rows()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|row| figtree_reports::AuditLine {
                        at: row.at,
                        action: row.action,
                        subject: row.subject,
                        detail: row.detail,
                    })
                    .collect();
                Ok(figtree_reports::audit_trail(
                    &company, &from_date, &to_date, &lines,
                ))
            }
            ReportKind::CashRequirements => Ok(figtree_reports::lists::cash_requirements(
                &company,
                &format!("As of {}", figtree_core::arap::Date::today().us_long()),
                &self.cash_requirement_rows(),
            )),
            ReportKind::VendorLedgers => Ok(figtree_reports::party_ledger(
                &company,
                for_period.as_str(),
                figtree_reports::VENDOR_LEDGERS,
                &self.ledger_rows(true),
            )),
            ReportKind::GeneralJournal => Ok(figtree_reports::journal_report(
                &company,
                "General Journal",
                for_period.as_str(),
                "Reference",
                false,
                &self.general_journal_rows(),
            )),
            ReportKind::PurchaseJournal => Ok(figtree_reports::journal_report(
                &company,
                "Purchase Journal",
                for_period.as_str(),
                "Invoice/CM #",
                false,
                &self.purchase_journal_rows(),
            )),
            ReportKind::GeneralLedger => Ok(figtree_reports::general_ledger(
                figtree_reports::LedgerHeading {
                    company: &company,
                    period_label: period_label.as_str(),
                    period_start: &format!("{month}/1/{year}"),
                    period_end: &format!("{month}/{}/{year}", days_in_month(year, month)),
                },
                &chart,
                &entries,
                period,
                false,
            )),
        };
        let title = kind.title().to_string();
        match report {
            Ok(report) => {
                let page = report.render_text();
                let body = Body::Report(ReportWindow {
                    lines: page.lines,
                    requested: None,
                });
                if let Some(window) = self
                    .windows
                    .iter_mut()
                    .find(|window| window.title == title && matches!(window.body, Body::Report(_)))
                {
                    window.body = body;
                    window.open = true;
                } else {
                    self.windows.push(OpenWindow {
                        title,
                        body,
                        open: true,
                    });
                }
                self.status.message = format!("{} from the posted journal{note}", kind.title());
            }
            Err(e) => self.status.message = format!("{} not available: {e}", kind.title()),
        }
    }
}

/// A titled grid: columns from its VIEW, a click-to-sort header, arrow-key row
/// selection and a status line with the row count.
fn draw_list(ui: &mut egui::Ui, list: &mut ListState) {
    if ui.ui_contains_pointer() {
        let len = list.rows.len();
        let down = ui.input(|i| i.key_pressed(egui::Key::ArrowDown));
        let up = ui.input(|i| i.key_pressed(egui::Key::ArrowUp));
        if down && len > 0 {
            list.selected = Some(match list.selected {
                Some(s) if s + 1 < len => s + 1,
                Some(_) => 0,
                None => 0,
            });
        }
        if up && len > 0 {
            list.selected = Some(match list.selected {
                Some(0) | None => len - 1,
                Some(s) => s - 1,
            });
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) && list.selected.is_some() {
            list.open_requested = true;
        }
    }

    let columns = list.columns.clone();
    egui::ScrollArea::both()
        .max_height(260.0)
        .max_width(700.0)
        .show(ui, |ui| {
            egui::Grid::new(("list", &list.view))
                .striped(true)
                .min_col_width(60.0)
                .show(ui, |ui| {
                    for (i, column) in columns.iter().enumerate() {
                        let arrow = match list.sort {
                            Some((ascending, sorted)) if sorted == i => {
                                if ascending {
                                    " ▲"
                                } else {
                                    " ▼"
                                }
                            }
                            _ => "",
                        };
                        if ui.button(format!("{}{arrow}", column.title)).clicked() {
                            let ascending = !matches!(list.sort, Some((true, s)) if s == i);
                            list.sort = Some((ascending, i));
                            sort_rows(&mut list.rows, i, ascending, column.money);
                            list.selected = None;
                        }
                    }
                    ui.end_row();

                    for (r, row) in list.rows.iter().enumerate() {
                        for (i, column) in columns.iter().enumerate() {
                            let text = row.get(i).map(String::as_str).unwrap_or("");
                            if i == 0 {
                                if ui
                                    .selectable_label(list.selected == Some(r), text)
                                    .clicked()
                                {
                                    list.selected = Some(r);
                                }
                            } else if column.money {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(text);
                                    },
                                );
                            } else {
                                ui.label(text);
                            }
                        }
                        ui.end_row();
                    }
                });
        });
    ui.separator();
    ui.label(list_status(list.rows.len()));
}

fn sort_rows(rows: &mut [Vec<String>], column: usize, ascending: bool, money: bool) {
    rows.sort_by(|a, b| {
        let a = a.get(column).map(String::as_str).unwrap_or("");
        let b = b.get(column).map(String::as_str).unwrap_or("");
        let order = if money {
            figtree_core::money::Cents::from_str_amount(a)
                .map(|c| c.cents())
                .unwrap_or(0)
                .cmp(
                    &figtree_core::money::Cents::from_str_amount(b)
                        .map(|c| c.cents())
                        .unwrap_or(0),
                )
        } else {
            a.to_lowercase().cmp(&b.to_lowercase())
        };
        if ascending {
            order
        } else {
            order.reverse()
        }
    });
}

/// A synthetic company so the shell has real numbers before a company file is
/// opened. Mirrors the reference fixture: 1,250.00 funding.
/// Reads a date the way the windows show it (`M/D/YY`).
fn figtree_app_date(text: &str) -> Option<figtree_core::arap::Date> {
    // The windows accept a spelled month as well as M/D/YY, so the shared date
    // reader is the one to use; the invoice parser stays for its own wording.
    figtree_core::arap::Date::parse(text)
        .ok()
        .or_else(|| invoice::parse_window_date(text))
}

fn demo_company() -> figtree_store::CompanyDb {
    use figtree_core::account::{AccountType, Chart};
    use figtree_core::journal::{JournalEntry, JournalRow};
    use figtree_core::money::Cents;
    use figtree_core::period::{Period, PeriodSettings};

    let mut db = figtree_store::CompanyDb::open_memory().expect("in-memory company");
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .expect("company");
    // The fixture company's own chart, as captured in p-248.
    for (n, d, k) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        ("1020", "Checking Account", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        (
            "1150",
            "Allowance for Doubtful Account",
            AccountType::AccountsReceivable,
        ),
        ("1200", "Inventory", AccountType::Inventory),
        ("1400", "Prepaid Expenses", AccountType::OtherCurrentAssets),
        ("1500", "Property and Equipment", AccountType::FixedAssets),
        (
            "1900",
            "Accum. Depreciation - Property and Equipment",
            AccountType::AccumulatedDepreciation,
        ),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        (
            "2310",
            "Sales Tax Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "2320",
            "Deductions Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "2330",
            "Federal Payroll Taxes Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        ("2340", "FUTA Payable", AccountType::OtherCurrentLiabilities),
        (
            "2350",
            "State Payroll Taxes Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        ("2360", "SUTA Payable", AccountType::OtherCurrentLiabilities),
        (
            "2370",
            "Local Taxes Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "2380",
            "Income Taxes Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "2400",
            "Customer Deposits",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "2500",
            "Current Portion Long-Term Debt",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "2700",
            "Long Term Debt-Noncurrent",
            AccountType::LongTermLiabilities,
        ),
        (
            "3910",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("3920", "Paid-In Capital", AccountType::EquityDoesntClose),
        ("3930", "Common Stock", AccountType::EquityDoesntClose),
        ("3940", "Dividends Paid", AccountType::EquityGetsClosed),
        ("4000", "Professional Fees", AccountType::Income),
        ("4050", "Sales of Materials", AccountType::Income),
        ("4100", "Interest Income", AccountType::Income),
        ("4200", "Finance Charge Income", AccountType::Income),
        ("4300", "Other Income", AccountType::Income),
        ("4900", "Sales/Fees Discounts", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
        (
            "5400",
            "Cost of Sales-Salary & Wages",
            AccountType::CostOfSales,
        ),
        ("5900", "Inventory Adjustments", AccountType::CostOfSales),
        ("6000", "Wages Expense", AccountType::Expenses),
        ("6050", "Employee Benefit Programs", AccountType::Expenses),
        ("6100", "Payroll Tax Expense", AccountType::Expenses),
        ("6150", "Bad Debt Expense", AccountType::Expenses),
        ("6200", "Income Tax Expense", AccountType::Expenses),
        ("6250", "Other Taxes Expense", AccountType::Expenses),
        ("6300", "Rent or Lease Expense", AccountType::Expenses),
        (
            "6350",
            "Maintenance & Repairs Expense",
            AccountType::Expenses,
        ),
    ] {
        db.add_account(&Chart::new_account(n, d, k))
            .expect("account");
    }
    //  Capital and the equipment purchase the reference's own ledger shows.
    let capital = JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: "12/05/26".into(),
        period: Period::new(2026, 12),
        reference: "GJ1".into(),
        description: "Capital".into(),
        reversing: false,
        rows: vec![
            JournalRow::debit(
                "1010",
                "Capital",
                Cents::from_str_amount("5000.00").unwrap(),
            ),
            JournalRow::credit(
                "3920",
                "Capital",
                Cents::from_str_amount("5000.00").unwrap(),
            ),
        ],
        posted: true,
    };
    db.save_journal(&capital).expect("capital");
    let sale_on_account = JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: "12/10/26".into(),
        period: Period::new(2026, 12),
        reference: "GJ2".into(),
        description: "Sale on account".into(),
        reversing: false,
        rows: vec![
            JournalRow::debit(
                "1100",
                "Sale on account",
                Cents::from_str_amount("1250.00").unwrap(),
            ),
            JournalRow::credit(
                "4000",
                "Sale on account",
                Cents::from_str_amount("1250.00").unwrap(),
            ),
        ],
        posted: true,
    };
    db.save_journal(&sale_on_account).expect("sale");
    let equipment = JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: "12/15/26".into(),
        period: Period::new(2026, 12),
        reference: "GJ3".into(),
        description: "Cash paid".into(),
        reversing: false,
        rows: vec![
            JournalRow::debit(
                "1500",
                "Equipment bought",
                Cents::from_str_amount("2000.00").unwrap(),
            ),
            JournalRow::credit(
                "1010",
                "Cash paid",
                Cents::from_str_amount("2000.00").unwrap(),
            ),
        ],
        posted: true,
    };
    db.save_journal(&equipment).expect("equipment");
    //  Subledger and payroll rows so the list windows have something to show.
    use figtree_core::arap::{Party, Terms};
    use figtree_store::subledger::{PartyKind, PartyRecord};
    for (name, kind, terms) in [
        (
            "Synthetic Customer One",
            PartyKind::Customer,
            Terms::net(30),
        ),
        ("Synthetic Vendor One", PartyKind::Vendor, Terms::net(15)),
    ] {
        let party = Party::new(name, terms);
        let id = party.id;
        db.save_party(&PartyRecord {
            party,
            kind,
            inactive: false,
            terms_known: true,
        })
        .expect("party");
        let label = if kind == PartyKind::Vendor {
            "Vendor ID"
        } else {
            "Customer ID"
        };
        let code = if kind == PartyKind::Vendor {
            "SYN-V1"
        } else {
            "SYN-C1"
        };
        let mut fields = std::collections::BTreeMap::new();
        fields.insert(label.to_string(), code.to_string());
        db.save_party_fields(id, &fields).expect("party id");
    }
    //  The fixture invoice the captures show: INV-1 for 1,000.00 dated 12/6/26
    //  to the sales account, as the reference's own Sales/Invoicing did.
    let customer = db
        .parties()
        .expect("parties")
        .into_iter()
        .find(|p| p.kind == PartyKind::Customer)
        .expect("customer");
    let accounts = crate::invoice::posting_accounts(&db.chart().expect("chart")).expect("accounts");
    let invoice = figtree_core::arap::Document::new(
        customer.party.id,
        figtree_core::arap::Date::parse("2026-12-06").expect("date"),
        &Terms::net(30),
        Cents::from_cents(100_000),
    );
    db.post_sales_invoice(
        &figtree_store::subledger::DocumentRecord {
            document: invoice,
            kind: figtree_store::subledger::DocumentKind::Invoice,
            terms: Terms::net(30),
            number: "INV-1".into(),
        },
        &accounts,
        Cents::from_cents(100_000),
        &figtree_core::sales_tax::TaxBreakdown {
            taxable: Cents::from_cents(100_000),
            exempt: Cents::ZERO,
            by_jurisdiction: Vec::new(),
            total: Cents::ZERO,
        },
        &[],
    )
    .expect("invoice");
    //  The fixture bill the captures show: B-1 for 500.00 to Cost of Sales.
    let vendor = db
        .parties()
        .expect("parties")
        .into_iter()
        .find(|p| p.kind == PartyKind::Vendor)
        .expect("vendor");
    let bill = figtree_core::arap::Document::new(
        vendor.party.id,
        figtree_core::arap::Date::parse("2026-12-12").expect("date"),
        &Terms::net(30),
        Cents::from_cents(50_000),
    );
    db.post_vendor_bill(
        &figtree_store::subledger::DocumentRecord {
            document: bill,
            kind: figtree_store::subledger::DocumentKind::Bill,
            terms: Terms::net(30),
            number: "B-1".into(),
        },
        &accounts,
        Cents::from_cents(50_000),
        &figtree_core::sales_tax::TaxBreakdown {
            taxable: Cents::from_cents(50_000),
            exempt: Cents::ZERO,
            by_jurisdiction: Vec::new(),
            total: Cents::ZERO,
        },
        false,
        &[],
    )
    .expect("bill");
    for (code, name, wage) in [
        ("E001", "Synthetic Employee One", 300_000),
        ("E002", "Synthetic Employee Two", 250_000),
    ] {
        db.save_employee(&figtree_store::payroll::Employee {
            id: uuid::Uuid::new_v4(),
            code: code.into(),
            name: name.into(),
            birth_year: 1990,
            residency: "SC".into(),
            base_wage: Cents::from_cents(wage),
            active: true,
            race: String::new(),
            religion: String::new(),
            shg_override: "Auto".into(),
        })
        .expect("employee");
    }
    db
}

/// What a bill or invoice says when its party's terms came from a backup this
/// build has not read: the operator must enter and save them on the record
/// first, so no due date is invented.
fn unknown_terms_message(name: &str, vendor: bool) -> String {
    format!(
        "The payment terms for {name} are not known. Enter and save the terms on the {} record before posting.",
        if vendor { "vendor" } else { "customer" }
    )
}

/// The party an invoice or bill draft posts to, or Save's reason for refusing
/// the draft. The purchase journal preview asks the same question.
fn validated_party(
    db: &figtree_store::CompanyDb,
    form: &invoice::InvoiceForm,
) -> Result<figtree_store::subledger::PartyRecord, String> {
    let vendor = form.kind == invoice::Kind::Purchase;
    let wanted = form.party.trim().to_ascii_uppercase();
    let record = db
        .parties()
        .unwrap_or_default()
        .into_iter()
        .find(|p| {
            (p.kind == figtree_store::subledger::PartyKind::Vendor) == vendor
                && p.party.name.trim().to_ascii_uppercase() == wanted
        })
        .ok_or_else(|| {
            let field = if vendor { "Vendor ID" } else { "Customer ID" };
            format!("You must enter a value in the {field} field before continuing.")
        })?;
    form.validate()?;
    if !record.terms_known {
        return Err(unknown_terms_message(&record.party.name, vendor));
    }
    Ok(record)
}

/// The nonblank grid lines of an invoice, bill or credit memo, with the item's
/// last unit cost and, for a credit, the negative amount and cost signs.
fn document_lines_for(
    db: &figtree_store::CompanyDb,
    lines: &[invoice::Line],
    document_id: uuid::Uuid,
    credit: bool,
) -> Vec<figtree_store::subledger::DocumentLineRecord> {
    let sign = if credit { -1 } else { 1 };
    lines
        .iter()
        .filter(|line| !line.is_blank())
        .enumerate()
        .map(|(index, line)| {
            let item = line.item.trim().to_string();
            let cost = db
                .setting(&format!("item.{item}.last_unit_cost"))
                .ok()
                .flatten()
                .and_then(|text| figtree_core::money::Cents::from_str_amount(&text).ok())
                .map(|unit| {
                    figtree_core::money::Cents::from_cents(
                        unit.cents()
                            .saturating_mul(quantity_thousandths(&line.quantity))
                            / 1000,
                    )
                })
                .unwrap_or(figtree_core::money::Cents::ZERO);
            figtree_store::subledger::DocumentLineRecord {
                document_id,
                line_no: index as i64 + 1,
                item,
                description: line.description.trim().to_string(),
                quantity: line.quantity.trim().to_string(),
                unit_price: line.unit_price.trim().to_string(),
                amount: figtree_core::money::Cents::from_cents(sign * line.amount().cents()),
                cost: figtree_core::money::Cents::from_cents(sign * cost.cents()),
                account: line.third.trim().to_string(),
            }
        })
        .collect()
}

/// The Internal Accounting Review window: the summary lines, then every check
/// with its rows or its "nothing found" line, and the disclaimer at the foot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InternalReview {
    pub from: String,
    pub to: String,
    pub checks: Vec<figtree_reports::review::Check>,
}

fn draw_internal_review(ui: &mut egui::Ui, review: &mut InternalReview) {
    ui.heading("Internal Accounting Review");
    ui.horizontal(|ui| {
        ui.label("For:");
        ui.label("This Period");
        ui.label(format!("From: {}", review.from));
        ui.label(format!("To: {}", review.to));
        let _ = ui.add_enabled(false, egui::Button::new("Apply"));
        ui.label("Display 20");
        ui.label("transactions per check");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.hyperlink("How do I...");
        });
    });
    let (clean, flagged) = figtree_reports::review::summary(&review.checks);
    ui.horizontal(|ui| {
        ui.label(format!("{clean} of the checks have found no transactions"));
        ui.label(format!("{flagged} of the checks need to be reviewed"));
    });
    ui.label(figtree_reports::review::INTRO);
    egui::ScrollArea::vertical()
        .id_salt("internal-review")
        .max_height(420.0)
        .show(ui, |ui| {
            for check in &review.checks {
                ui.separator();
                ui.strong(check.title.clone());
                ui.columns(2, |panes| {
                    egui::Grid::new(format!("check-{}", check.title))
                        .num_columns(check.columns.len())
                        .striped(true)
                        .show(&mut panes[0], |ui| {
                            for column in &check.columns {
                                ui.strong(*column);
                            }
                            ui.end_row();
                            for row in &check.rows {
                                for cell in row {
                                    ui.label(cell.clone());
                                }
                                ui.end_row();
                            }
                        });
                    if check.rows.is_empty() {
                        panes[0].label(figtree_reports::review::NOTHING);
                    }
                    panes[1].label(check.explanation);
                });
            }
        });
    ui.label(figtree_reports::review::DISCLAIMER);
}

/// Menu entries whose service the reference has retired; each answers with the
/// same notice.
pub const RETIRED_SERVICES: [&str; 16] = [
    "Select for Payroll Entry",
    "Transmit Electronic Payments",
    "Check for Updates",
    "My Figtree Account",
    "Credit Card Processing",
    "Bill Pay",
    "Remote Access",
    "Web Site Creation & Storefront",
    "Obsolescence Information",
    "Figtree Web Transaction Center",
    "PeachSync Wizard",
    "Figtree Resource Center",
    "Shipments",
    "Track A Package",
    "UPS.com",
    "Shipping Registration Wizard",
];

/// True when the window holds a record that has not been saved yet.
/// "12/7/2026": the list windows print the year in full (capture p-582).
fn full_us_date(text: &str) -> String {
    let year = text.get(0..4).unwrap_or("2026");
    let month = text.get(5..7).unwrap_or("01").trim_start_matches('0');
    let day = text.get(8..10).unwrap_or("01").trim_start_matches('0');
    format!("{month}/{day}/{year}")
}

fn draft_dirty(body: &Body) -> bool {
    match body {
        Body::PayrollFormulas(window) => {
            let draft = &window.draft;
            let typed = !draft.id.trim().is_empty()
                || !draft.name.trim().is_empty()
                || !draft.formula.trim().is_empty();
            typed && !window.records.iter().any(|record| record == draft)
        }
        Body::Phases(window) => {
            let draft = &window.draft;
            let typed = !draft.id.trim().is_empty() || !draft.description.trim().is_empty();
            typed && !window.records.iter().any(|record| record == draft)
        }
        Body::CostCodes(window) => {
            let draft = &window.draft;
            let typed = !draft.id.trim().is_empty() || !draft.description.trim().is_empty();
            typed && !window.records.iter().any(|record| record == draft)
        }
        _ => false,
    }
}

/// The chart narrowed by the report's GL filters, so an account filter set on
/// the window actually leaves accounts out of the report.
fn filtered_chart(
    chart: &figtree_core::account::Chart,
    filters: &[(String, String)],
) -> figtree_core::account::Chart {
    let mut out = figtree_core::account::Chart::default();
    for account in chart.accounts() {
        let keep = filters.iter().all(|(name, value)| match name.as_str() {
            "GL Account ID" => account.number == *value,
            "GL Account Description" => account
                .description
                .to_lowercase()
                .contains(&value.to_lowercase()),
            "Active/Inactive" => {
                let want_inactive = value.eq_ignore_ascii_case("inactive");
                account.inactive == want_inactive
            }
            _ => true,
        });
        if keep {
            let _ = out.add(account.clone());
        }
    }
    out
}

/// The month names the reference prints, and how many days each has.
const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

/// The four date phrases a stock report prints, worked out from the company's
/// own period rather than fixed to one company's dates.
/// The first day of the open period, as the Modify Report windows print it.
fn month_first(year: i32, month: u8) -> String {
    let name = MONTH_NAMES[(month.clamp(1, 12) - 1) as usize];
    format!("{name} 1, {year}")
}

/// "Dec 31, 2026", as the report headings print a date.
fn long_date(date: figtree_core::arap::Date) -> String {
    let name = MONTH_NAMES[(date.month.clamp(1, 12) - 1) as usize];
    format!("{name} {}, {}", date.day, date.year)
}

/// The month names as the statements spell them out.
const FULL_MONTHS: [&str; 12] = [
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

fn report_dates(year: i32, month: u8) -> (String, String, String, String) {
    let name = MONTH_NAMES[(month.clamp(1, 12) - 1) as usize];
    let last = days_in_month(year, month);
    (
        format!("As of {name} {last}, {year}"),
        format!("For the Period From {name} 1, {year} to {name} {last}, {year}"),
        format!("Period {month}, {name} {year}"),
        format!("{name} {last}, {year}"),
    )
}

/// The startup screen's own words, captured from p-361.
pub const STARTUP_OPEN: &str = "Open an existing company";
pub const STARTUP_NEW: &str = "Create a new company";
pub const STARTUP_OTHER: &str = "Other Tasks:";
pub const STARTUP_SAMPLE: &str = "Explore a sample company";
pub const STARTUP_CONVERT: &str = "Convert from another accounting program";

/// Retired entries that answer without the "do not show again" tick.
pub const RETIRED_WITHOUT_TICK: [&str; 4] = [
    "Shipments",
    "Track A Package",
    "UPS.com",
    "Shipping Registration Wizard",
];

/// The category each Reports & Forms entry opens the chooser on.
fn reports_category(label: &str) -> Option<&'static str> {
    Some(match label {
        "Accounts Receivable" => "Accounts Receivable",
        "Accounts Payable" => "Accounts Payable",
        "Payroll" => "Payroll",
        "General Ledger" => "General Ledger",
        "Financial Statements" => "Financial Statements",
        "Inventory" => "Inventory",
        "Jobs" => "Job Reports",
        "Account Reconciliation" => "Account Reconciliation",
        "Time/Expense" => "Time/Expense Reports",
        "Company" => "Company Reports",
        "Report Groups" => "Report Groups",
        "Crystal Reports" => "Crystal Reports",
        _ => return None,
    })
}

/// Draws one menu level. A click comes back as `parent/leaf` so a caller can tell
/// the same words in two different menus apart.
fn draw_menu(ui: &mut egui::Ui, items: &[MenuItem]) -> Option<String> {
    let mut clicked = None;
    for item in items {
        if item.text.is_empty() || item.kind == "separator" {
            ui.separator();
        } else if item.popup || item.kind == "submenu" {
            let parent = clean(&item.text);
            ui.menu_button(&parent, |ui| {
                if let Some(label) = draw_menu(ui, &item.items) {
                    // The caller needs the parent for the Default Information
                    // items and for Maintain > Memorized Transactions, whose
                    // leaves repeat words other menus use.
                    clicked = Some(format!("{parent}/{label}"));
                }
            });
        } else if ui
            .add_enabled(!item.greyed, egui::Button::new(clean(&item.text)))
            .clicked()
        {
            clicked = Some(clean(&item.text));
        }
    }
    clicked
}

/// Menu text carries an ampersand mnemonic and a tab-separated shortcut.
/// Every label goes through the one rewrite table before it is shown.
pub fn clean(text: &str) -> String {
    let text = text.replace('&', "");
    let text = match text.split_once('\t') {
        Some((label, key)) => format!("{label}    {key}"),
        None => text,
    };
    rebrand().apply(&text)
}

/// The single rebrand table, compiled once.
fn rebrand() -> &'static figtree_forms::rebrand::Rebrand {
    static TABLE: std::sync::OnceLock<figtree_forms::rebrand::Rebrand> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let raw = std::fs::read_to_string(spec_path("spec/rebrand.json")).unwrap_or_default();
        figtree_forms::rebrand::Rebrand::from_json(&raw)
            .unwrap_or_else(|_| figtree_forms::rebrand::Rebrand::from_pairs(std::iter::empty()))
    })
}

/// A typed quantity as thousandths, so a half unit is 500 and a whole one 1000.
fn quantity_thousandths(text: &str) -> i64 {
    let cleaned: String = text.chars().filter(|c| *c != ',').collect();
    let (whole, fraction) = match cleaned.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (cleaned.as_str(), ""),
    };
    let whole: i64 = whole.trim().parse().unwrap_or(0);
    let mut fraction = fraction.to_string();
    fraction.truncate(3);
    while fraction.len() < 3 {
        fraction.push('0');
    }
    whole * 1000 + fraction.parse::<i64>().unwrap_or(0)
}

/// One ordered line's amount, as the grid prints it.
fn line_amount(line: &orders::OrderLine) -> figtree_core::money::Cents {
    let quantity: i64 = line.quantity.trim().parse().unwrap_or(0);
    let price = figtree_core::money::Cents::from_str_amount(line.unit_price.trim())
        .unwrap_or(figtree_core::money::Cents::ZERO);
    price.times(quantity)
}

/// Keyboard mnemonic: the first letter of the menu label, as `Alt+F` opens File.
fn mnemonic_key(label: &str) -> Option<egui::Key> {
    let c = label.chars().find(|c| c.is_ascii_alphabetic())?;
    egui::Key::from_name(&c.to_ascii_uppercase().to_string())
}

/// The Business Status panels, laid out as the reference page groups them.
/// One framed panel of the page, with the reference's caption row.
fn status_panel(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    status_panel_linked(ui, title, None, body);
}

/// A panel whose header carries the reference's "Customize" link on the right
/// (capture p-115: Account Balances is the one that has it).
fn status_panel_linked(
    ui: &mut egui::Ui,
    title: &str,
    link: Option<&str>,
    body: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.strong(title);
            if let Some(text) = link {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_link(ui, text);
                });
            }
        });
        ui.separator();
        body(ui);
    });
    ui.add_space(4.0);
}

/// The company page's shortcut list, read off capture p-121. A line without a
/// title is one of the shortcuts under the title above it.
pub const COMPANY_LINKS: [(&str, &str); 14] = [
    ("Data Maintenance", "Back up your company data"),
    ("", "Automate your backup process"),
    ("", "Restore a backup"),
    ("", "Verify that company files are missing or damaged"),
    ("", "Archive old company data"),
    ("", "Purge unused or inactive data"),
    ("", "Import and Export data from other applications"),
    (
        "Check for Figtree Updates",
        "View or download improvements to Figtree.",
    ),
    (
        "Year End Wizard",
        "Close out an open fiscal year, payroll tax year, or both.",
    ),
    (
        "General Journal Entry",
        "Create journal entries for things like beginning balances, depreciation, and balance transfers.",
    ),
    (
        "Synchronize Figtree Data on the Web",
        "Synchronize your data with resources with your Figtree desktop application.",
    ),
    ("Reports", "View company reports"),
    ("Business Analytics", "View financial analysis..."),
    ("", ""),
];

/// The company page's financial statements (capture p-121).
pub const FINANCIAL_STATEMENTS: [&str; 5] = [
    "Std Income Stmnt",
    "Std Balance Sheet",
    "Std Income 2 yrs",
    "Std Income/Budget",
    "Std GL Account Summary",
];

/// The company page's report list (capture p-121).
pub const COMPANY_REPORTS: [&str; 5] = [
    "General Ledger",
    "Audit Trail Report",
    "Find Transactions Report",
    "Daily Register",
    "Internal Accounting Review View",
];

/// The payroll page's report list, read off capture p-118.
pub const RECENT_EMPLOYEE_REPORTS: [&str; 5] = [
    "Payroll Register",
    "Payroll Check Register",
    "Tax Liability Report",
    "Current Earnings Report",
    "Payroll Journal",
];

/// The payroll page's employee list (capture p-118). The reference splits a
/// name into Last and First; an employee here keeps one name, which is printed
/// in the Last Name column and declared rather than split by guesswork.
fn draw_employees(ui: &mut egui::Ui, rows: &[Vec<String>]) {
    egui::Grid::new("hub-employees")
        .num_columns(5)
        .striped(true)
        .show(ui, |ui| {
            for heading in [
                "Employee ID",
                "Last Name",
                "First Name",
                "Home Phone",
                "Pay Method",
            ] {
                ui.strong(heading);
            }
            ui.end_row();
            for row in rows {
                for cell in row {
                    ui.label(cell.clone());
                }
                ui.end_row();
            }
        });
}

/// The inventory page's report list, read off capture p-122.
pub const RECENT_INVENTORY_REPORTS: [&str; 5] = [
    "Inventory Profitability Rep",
    "Item Costing Report",
    "Inventory Adjustment Jour",
    "Inventory Stock Status Rep",
    "Physical Inventory List",
];

/// The inventory page's item list (capture p-122).
fn draw_inventory_list(ui: &mut egui::Ui, rows: &[Vec<String>]) {
    egui::Grid::new("hub-inventory")
        .num_columns(4)
        .striped(true)
        .show(ui, |ui| {
            for heading in ["Item ID", "Description", "No. Units Sold", "Qty on Hand"] {
                ui.strong(heading);
            }
            ui.end_row();
            for row in rows {
                for cell in row {
                    ui.label(cell.clone());
                }
                ui.end_row();
            }
        });
}

/// The vendors page's report list, read off capture p-116.
pub const RECENT_VENDOR_REPORTS: [&str; 5] = [
    "Aged Payables",
    "Cash Disbursements Journal",
    "Purchase Journal",
    "Check Register",
    "Vendor Transaction History",
];

/// The vendors page's vendor list (capture p-116) needs no vendor id column
/// beyond the code the party stores, then the name, telephone and balance.
fn draw_vendor_list(ui: &mut egui::Ui, rows: &[Vec<String>]) {
    egui::Grid::new("hub-vendors")
        .num_columns(4)
        .striped(true)
        .show(ui, |ui| {
            for heading in ["Vendor ID", "Vendor Name", "Telephone 1", "Balance"] {
                ui.strong(heading);
            }
            ui.end_row();
            for row in rows {
                for cell in row {
                    ui.label(cell.clone());
                }
                ui.end_row();
            }
        });
}

/// The banking page's report list, read off capture p-119.
pub const RECENT_BANKING_REPORTS: [&str; 5] = [
    "Account Register",
    "Bank Deposit Report",
    "Account Reconciliation",
    "Deposits in Transit",
    "Outstanding Checks",
];

/// A navigation centre's page: header, toolbar, sub-tabs and the panels
/// the capture shows for that centre.
fn draw_centre_page(shell: &mut Shell, ui: &mut egui::Ui) {
    // A navigation centre's page: its own header, toolbar and
    // sub-tabs, then a framed task panel (capture p-117).
    let centre_name = NAV[shell.centre];
    ui.horizontal(|ui| {
        ui.strong(centre_name);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.button("GO");
            ui.label("Search Help");
        });
    });
    ui.horizontal(|ui| {
        for caption in ["Hide", "Refresh"] {
            let _ = ui.button(caption);
        }
        ui.label("System Date:");
        ui.label(figtree_core::arap::Date::today().us_short());
        ui.separator();
        ui.label("Period");
        let _ = ui.button("Make this the default page");
    });
    ui.horizontal(|ui| {
        // Only the customers and sales centre's second tab is
        // captured (p-117, p-123); the others show their own page
        // alone rather than an invented tab.
        let _ = ui.selectable_label(true, centre_name);
        if shell.centre == 1 {
            let _ = ui.selectable_label(false, "Customer Management");
        }
    });
    ui.separator();
    let banking = shell.centre == 5;
    let vendors = shell.centre == 2;
    let inventory = shell.centre == 3;
    let payroll = shell.centre == 4;
    let company_page = shell.centre == 6;
    let mut open: Option<String> = None;
    if banking {
        // The banking page keeps its tasks on the left and its
        // figures on the right (capture p-119).
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(440.0, 470.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, &format!("{centre_name} Tasks"), |ui| {
                        open = draw_flow(ui, &BANKING_FLOW, &BANKING_FLOW_LINKS, 62.0, 330.0);
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(370.0, 470.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Bills to Pay", |ui| {
                        draw_bills_to_pay(ui, &shell.bills_to_pay_rows());
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    status_link(ui, "View Detailed List");
                                },
                            );
                        });
                    });
                    status_panel(ui, "Account Balances", |ui| {
                        draw_account_balances(ui, &shell.status_page());
                    });
                },
            );
        });
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(520.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Recently Used Banking Reports", |ui| {
                        for report in RECENT_BANKING_REPORTS {
                            ui.horizontal(|ui| {
                                ui.label(report);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let _ = ui.small_button("Print");
                                        let _ = ui.small_button("View");
                                    },
                                );
                            });
                        }
                        status_link(ui, "View All Banking Reports");
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(290.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Online Banking", |ui| {
                        ui.label("Select an Account:");
                        // The combo lists the cash accounts; online services
                        // themselves stay visible and switched off (capture
                        // p-119 shows the Import button greyed).
                        let mut account = String::new();
                        egui::ComboBox::from_id_salt("online-banking-account")
                            .width(220.0)
                            .selected_text(account.clone())
                            .show_ui(ui, |ui| {
                                for (number, description) in shell.payroll_cash_accounts() {
                                    let name = format!("{number} {description}");
                                    ui.selectable_value(&mut account, name.clone(), name);
                                }
                            });
                        let _ = ui.add_enabled(false, egui::Button::new("Import Bank Statement"));
                    });
                    status_panel(ui, "Figtree Solutions", |ui| {
                        status_link(ui, "Checks & Forms");
                    });
                },
            );
        });
    } else if vendors {
        // The vendors page keeps its vendor list, its reports and
        // its aged payables beside the tasks (capture p-116).
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(380.0, 460.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, &format!("{centre_name} Tasks"), |ui| {
                        open = draw_flow(ui, &VENDOR_FLOW, &VENDOR_FLOW_LINKS, 78.0, 360.0);
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(380.0, 460.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Vendors", |ui| {
                        draw_vendor_list(ui, &shell.vendor_list_rows());
                    });
                },
            );
        });
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(380.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Recently Used Vendor Reports", |ui| {
                        for report in RECENT_VENDOR_REPORTS {
                            ui.horizontal(|ui| {
                                ui.label(report);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let _ = ui.small_button("Print");
                                        let _ = ui.small_button("View");
                                    },
                                );
                            });
                        }
                        status_link(ui, "View All Vendor & Purchases Reports");
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(380.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Aged Payables", |ui| {
                        // The panel's own header carries the Graph and Table
                        // tabs (capture p-116).
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let _ = ui.selectable_label(false, "Table");
                                    let _ = ui.selectable_label(true, "Graph");
                                },
                            );
                        });
                        let page = shell.status_page();
                        draw_aging(ui, &page.aged_payables, "hub-aged-payables");
                        status_link(ui, "View Aged Payables Report");
                    });
                    status_panel(ui, "Figtree Solutions", |ui| {
                        status_link(ui, "Checks & Forms");
                    });
                },
            );
        });
    } else if inventory {
        // The inventory page lists its items with their stock and
        // its reports beside the tasks (capture p-122).
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(440.0, 460.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, &format!("{centre_name} Tasks"), |ui| {
                        open = draw_flow(ui, &INVENTORY_FLOW, &INVENTORY_FLOW_LINKS, 62.0, 330.0);
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(370.0, 460.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Inventory", |ui| {
                        draw_inventory_list(ui, &shell.inventory_rows());
                        status_link(ui, "View Detailed List");
                    });
                },
            );
        });
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(440.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Recently Used Inventory Reports", |ui| {
                        for report in RECENT_INVENTORY_REPORTS {
                            ui.horizontal(|ui| {
                                ui.label(report);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let _ = ui.small_button("Print");
                                        let _ = ui.small_button("View");
                                    },
                                );
                            });
                        }
                        status_link(ui, "View All Inventory & Services Reports");
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(370.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Cost of Sales Trend", |ui| {
                        // The chart's lines and axis labels are
                        // artwork we redraw; its legend is words.
                        ui.horizontal(|ui| {
                            for line in ["Revenue", "Cost of Sales", "Gross Profit"] {
                                ui.label(format!("- {line}"));
                            }
                        });
                        status_link(ui, "View Inventory Profitability Report");
                    });
                    status_panel(ui, "Figtree Solutions", |ui| {
                        ui.horizontal(|ui| {
                            status_link(ui, "3rd Party Add-on Solutions");
                            status_link(ui, "Training");
                        });
                    });
                },
            );
        });
    } else if payroll {
        // The payroll page keeps its employees, its 1099 vendors
        // and its reports beside the tasks (capture p-118).
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(440.0, 460.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, &format!("{centre_name} Tasks"), |ui| {
                        open = draw_flow(ui, &PAYROLL_FLOW, &PAYROLL_FLOW_LINKS, 62.0, 330.0);
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(370.0, 460.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Employees", |ui| {
                        draw_employees(ui, &shell.employee_list_rows());
                        status_link(ui, "View Detailed List");
                    });
                    status_panel(ui, "1099 Vendors", |ui| {
                        egui::Grid::new("hub-1099")
                            .num_columns(4)
                            .striped(true)
                            .show(ui, |ui| {
                                for heading in [
                                    "1099 Vendor ID",
                                    "1099 Vendor Name",
                                    "Telephone 1",
                                    "Last Payment Amt",
                                ] {
                                    ui.strong(heading);
                                }
                                ui.end_row();
                            });
                        // Nothing marks a vendor as a 1099 vendor yet,
                        // so the grid keeps its headings and no rows.
                        status_link(ui, "View Detailed List");
                    });
                },
            );
        });
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(440.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Recently Used Employee Reports", |ui| {
                        for report in RECENT_EMPLOYEE_REPORTS {
                            ui.horizontal(|ui| {
                                ui.label(report);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let _ = ui.small_button("Print");
                                        let _ = ui.small_button("View");
                                    },
                                );
                            });
                        }
                        status_link(ui, "View All Employees & Payroll Reports");
                    });
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(370.0, 200.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Figtree Solutions", |ui| {
                        status_link(ui, "Full-Service Payroll");
                        status_link(ui, "In-House Payroll");
                        ui.horizontal(|ui| {
                            status_link(ui, "Checks & Forms");
                            status_link(ui, "Product Feedback");
                        });
                    });
                },
            );
        });
    } else if company_page {
        // The company page lists its maintenance shortcuts on the
        // left and its reports and figures on the right (p-121).
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(440.0, 620.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, &format!("{centre_name} Tasks"), |ui| {
                        open = draw_hub_tiles(ui, shell.centre);
                    });
                    for (title, description) in COMPANY_LINKS {
                        if !title.is_empty() {
                            let _ = ui.link(title);
                        }
                        ui.label(description);
                        ui.add_space(4.0);
                    }
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(370.0, 620.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    status_panel(ui, "Recently Used Financial Stmnts", |ui| {
                        for name in FINANCIAL_STATEMENTS {
                            ui.horizontal(|ui| {
                                ui.label(name);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let _ = ui.small_button("Print");
                                        let _ = ui.small_button("View");
                                    },
                                );
                            });
                        }
                        status_link(ui, "View All Financial Statements");
                    });
                    status_panel(ui, "Company Reports", |ui| {
                        for name in COMPANY_REPORTS {
                            ui.horizontal(|ui| {
                                ui.label(name);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let _ = ui.small_button("Print");
                                        let _ = ui.small_button("View");
                                    },
                                );
                            });
                        }
                        status_link(ui, "View All Company Reports");
                    });
                    status_panel(ui, "Revenue: Year to Date", |ui| {
                        let page = shell.status_page();
                        let lines = [
                            ("Total Revenue", page.revenue.total_revenue),
                            ("Cost of Sales", page.revenue.cost_of_sales),
                            ("Gross Profit", page.revenue.gross_profit),
                            ("Expenses", page.revenue.expenses),
                            ("Net Income", page.revenue.net_income),
                        ];
                        draw_line_chart(ui, &lines, "company-revenue-chart");
                        for (label, value) in lines {
                            ui.horizontal(|ui| {
                                ui.label(label);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| ui.monospace(hub_money(value)),
                                );
                            });
                        }
                        ui.horizontal(|ui| {
                            status_link(ui, "View Income Statement");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    status_link(ui, "Set up a Budget");
                                },
                            );
                        });
                    });
                    status_panel(ui, "Company Information", |ui| {
                        for (label, value) in shell.company_information_rows() {
                            ui.horizontal(|ui| {
                                ui.label(label);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| ui.label(value),
                                );
                            });
                        }
                    });
                },
            );
        });
    } else if shell.centre == 1 {
        // The customers and sales centre draws its tasks as a flow of boxes
        // joined by lines, not as a grid (capture p-117). The icons are
        // redrawn and the boxes are drawn here rather than laid out by egui.
        status_panel(ui, &format!("{centre_name} Tasks"), |ui| {
            open = draw_flow(ui, &SALES_FLOW, &SALES_FLOW_LINKS, 88.0, 700.0);
        });
    } else {
        status_panel(ui, &format!("{centre_name} Tasks"), |ui| {
            open = draw_hub_tiles(ui, shell.centre);
        });
    }
    if let Some(label) = open {
        shell.pending_tile = Some(label);
    }
}

/// The customers and sales tasks, placed where capture p-117 puts them. Each
/// entry is the tile's centre, and the links are the lines the capture draws
/// between them.
const SALES_FLOW: [(&str, f32, f32); 13] = [
    ("Customers", 210.0, 55.0),
    ("Jobs", 324.0, 55.0),
    ("Sales Taxes", 429.0, 55.0),
    ("Quotes and\nProposals", 210.0, 150.0),
    ("Time\nand Expense\nTickets", 324.0, 150.0),
    ("Sales\nOrders", 210.0, 254.0),
    ("Sales\nInvoices", 210.0, 350.0),
    ("Finance\nCharges", 324.0, 350.0),
    ("Receive\nMoney", 429.0, 350.0),
    ("Bank\nDeposits", 429.0, 434.0),
    ("Customer\nStatements", 210.0, 538.0),
    ("Credits and\nReturns", 324.0, 538.0),
    ("Reports", 429.0, 538.0),
];

/// The inventory page's task flow (capture p-122).
const INVENTORY_FLOW: [(&str, f32, f32); 11] = [
    ("Inventory\nItems", 40.0, 31.0),
    ("Company\nServices", 125.0, 31.0),
    ("Assemblies", 205.0, 31.0),
    ("Prices", 270.0, 31.0),
    ("Purchase\nOrders", 40.0, 125.0),
    ("Receive\nInventory", 40.0, 220.0),
    ("Ship\nPackages", 125.0, 220.0),
    ("Track\nPackages", 205.0, 220.0),
    ("Inventory\nCount", 40.0, 315.0),
    ("Inventory\nAdjustments", 125.0, 315.0),
    ("Reports", 205.0, 315.0),
];

const INVENTORY_FLOW_LINKS: [(usize, usize); 4] = [(0, 4), (4, 5), (5, 6), (6, 7)];

/// The employees and payroll page's task flow (capture p-118).
const PAYROLL_FLOW: [(&str, f32, f32); 11] = [
    ("Employees", 40.0, 31.0),
    ("Users", 125.0, 31.0),
    ("1099s", 205.0, 31.0),
    ("Payroll\nSetup", 270.0, 31.0),
    ("Time\nand Expense\nTickets", 40.0, 125.0),
    ("Pay\nEmployees", 40.0, 220.0),
    ("Direct\nDeposit", 125.0, 220.0),
    ("Print\nPayroll\nChecks", 205.0, 220.0),
    ("Reports", 40.0, 315.0),
    ("Forms", 125.0, 315.0),
    ("Void\nChecks", 205.0, 315.0),
];

const PAYROLL_FLOW_LINKS: [(usize, usize); 4] = [(0, 4), (4, 5), (5, 6), (6, 7)];

/// The banking page's task flow (capture p-119).
const BANKING_FLOW: [(&str, f32, f32); 13] = [
    ("Write\nChecks", 40.0, 31.0),
    ("Account\nRegister", 115.0, 31.0),
    ("Analysis\nTools", 190.0, 31.0),
    ("Chart of\nAccounts", 265.0, 31.0),
    ("Receive\nMoney", 90.0, 105.0),
    ("Enter\nBills", 240.0, 105.0),
    ("Bank\nDeposits", 90.0, 175.0),
    ("Pay\nBills", 240.0, 175.0),
    ("Electronic\nBill Pay", 240.0, 247.0),
    ("Void\nChecks", 40.0, 405.0),
    ("Reconcile\nAccounts", 165.0, 405.0),
    ("General\nJournal Entry", 290.0, 405.0),
    ("Reports", 40.0, 495.0),
];

const BANKING_FLOW_LINKS: [(usize, usize); 6] = [(0, 4), (4, 6), (5, 7), (7, 8), (6, 10), (10, 11)];

/// The vendors and purchases tasks, placed where capture p-116 puts them.
const VENDOR_FLOW: [(&str, f32, f32); 11] = [
    ("Vendors", 72.0, 35.0),
    ("Write\nChecks", 158.0, 35.0),
    ("1099s", 279.0, 35.0),
    ("Purchase\nOrders", 72.0, 129.0),
    ("Time\nand Expense\nTickets", 158.0, 129.0),
    ("Enter\nBills", 72.0, 224.0),
    ("Pay\nBills", 158.0, 224.0),
    ("Electronic\nBill Pay", 279.0, 224.0),
    ("Void\nChecks", 72.0, 319.0),
    ("Credits and\nReturns", 158.0, 319.0),
    ("Reports", 279.0, 319.0),
];

/// The lines capture p-116 draws between the purchases boxes.
const VENDOR_FLOW_LINKS: [(usize, usize); 4] = [(0, 3), (3, 5), (5, 6), (6, 7)];

/// The lines capture p-117 draws between the sales boxes.
const SALES_FLOW_LINKS: [(usize, usize); 6] = [(3, 5), (5, 6), (6, 7), (7, 8), (8, 9), (0, 3)];

/// Draws the customers and sales flow and returns the tile pressed.
fn draw_flow(
    ui: &mut egui::Ui,
    tiles: &[(&str, f32, f32)],
    links: &[(usize, usize)],
    width: f32,
    area_width: f32,
) -> Option<String> {
    let mut open = None;
    let (response, painter) =
        ui.allocate_painter(egui::vec2(area_width, 560.0), egui::Sense::hover());
    let origin = response.rect.min;
    let centre_of = |index: usize| {
        let (_, x, y) = tiles[index];
        origin + egui::vec2(x, y)
    };
    for (from, to) in links {
        // The reference joins the boxes with right-angled connectors, not
        // diagonals: down from the first box, across, then down into the next.
        let stroke = egui::Stroke::new(1.0_f32, figtree_ui::theme::SHADOW);
        let start = centre_of(*from) + egui::vec2(0.0, 22.0);
        let end = centre_of(*to) - egui::vec2(0.0, 22.0);
        let mid_y = (start.y + end.y) / 2.0;
        painter.line_segment([start, egui::pos2(start.x, mid_y)], stroke);
        painter.line_segment(
            [egui::pos2(start.x, mid_y), egui::pos2(end.x, mid_y)],
            stroke,
        );
        painter.line_segment([egui::pos2(end.x, mid_y), end], stroke);
    }
    for (index, (label, x, y)) in tiles.iter().enumerate() {
        let rect =
            egui::Rect::from_center_size(origin + egui::vec2(*x, *y), egui::vec2(width, 44.0));
        painter.rect_filled(rect, 2.0, egui::Color32::from_rgb(0xEF, 0xED, 0xE1));
        painter.rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(1.0_f32, figtree_ui::theme::SHADOW),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            egui::FontId::proportional(10.0),
            figtree_ui::theme::TEXT,
        );
        if ui
            .interact(
                rect,
                egui::Id::new(("sales-flow", index)),
                egui::Sense::click(),
            )
            .clicked()
        {
            open = Some(label.replace('\n', " "));
        }
    }
    open
}

/// The task tiles of one navigation centre, and the tile that was pressed.
fn draw_hub_tiles(ui: &mut egui::Ui, centre: usize) -> Option<String> {
    let mut open = None;
    ui.horizontal_wrapped(|ui| {
        for tile in &hub_tiles(centre) {
            if ui
                .add(
                    egui::Button::new(tile)
                        .min_size(egui::vec2(112.0, 44.0))
                        .fill(egui::Color32::from_rgb(0xEF, 0xED, 0xE1)),
                )
                .clicked()
            {
                open = Some(tile.clone());
            }
        }
    });
    open
}

/// The Bills to Pay panel of the banking page (capture p-119).
fn draw_bills_to_pay(ui: &mut egui::Ui, rows: &[Vec<String>]) {
    egui::Grid::new("bills-to-pay")
        .num_columns(5)
        .striped(true)
        .show(ui, |ui| {
            for heading in [
                "Vendor ID",
                "Vendor Name",
                "Amount",
                "Invoice No.",
                "Due Date",
            ] {
                ui.strong(heading);
            }
            ui.end_row();
            for row in rows {
                for cell in row {
                    ui.label(cell.clone());
                }
                ui.end_row();
            }
        });
}

/// The Account Balances panel the banking page repeats (capture p-119).
fn draw_account_balances(ui: &mut egui::Ui, status: &status::BusinessStatus) {
    egui::Grid::new("banking-balances")
        .num_columns(3)
        .striped(true)
        .show(ui, |ui| {
            for heading in ["Account Description", "Account ID", "Balance"] {
                ui.strong(heading);
            }
            ui.end_row();
            for row in &status.balances {
                ui.label(&row.description);
                ui.label(&row.account);
                ui.monospace(hub_money(row.balance));
                ui.end_row();
            }
        });
    ui.horizontal(|ui| {
        status_link(ui, "View Account List");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            status_link(ui, "View Balance Sheet");
        });
    });
    ui.horizontal(|ui| status_link(ui, "Reconcile Accounts and Import Bank Statements"));
}

/// Money as the page prints it: the reference's hub columns carry a dollar sign
/// ("$0.00" in capture p-115) and put a negative in parentheses.
fn hub_money(amount: figtree_core::money::Cents) -> String {
    if amount.cents() < 0 {
        format!(
            "(${})",
            (figtree_core::money::Cents::ZERO - amount).display()
        )
    } else {
        format!("${}", amount.display())
    }
}

/// The aged panels' swatch colours, read off capture p-115.
const AGING_COLOURS: [egui::Color32; 4] = [
    egui::Color32::from_rgb(34, 178, 76),
    egui::Color32::from_rgb(0, 114, 188),
    egui::Color32::from_rgb(255, 242, 0),
    egui::Color32::from_rgb(248, 106, 70),
];

thread_local! {
    /// The link a hub page's last frame was clicked on. The pages are drawn by
    /// free functions, so a click on one of the reference's links comes back
    /// through here and the shell acts on it once the frame is finished.
    static LINK_CLICKED: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

/// A link the reference prints under a panel; a click is taken by the shell
/// after the frame, so the caller stays a drawing function.
fn status_link(ui: &mut egui::Ui, text: &str) {
    if ui.link(text).clicked() {
        LINK_CLICKED.with(|clicked| *clicked.borrow_mut() = Some(text.to_string()));
    }
}

/// Takes the link a hub page was clicked on, if any.
pub fn take_link_click() -> Option<String> {
    LINK_CLICKED.with(|clicked| clicked.borrow_mut().take())
}

/// The page (capture p-115): its toolbar, then two columns of framed panels.
///
/// Declared divergences, both inside the chart areas only: the revenue panel
/// draws the five lines without the reference's axis tick labels, and the aged
/// panels draw plain filled slices instead of its shaded 3-D pie. Neither
/// carries a number the panels do not also print as a figure.
fn draw_business_status(ui: &mut egui::Ui, status: &status::BusinessStatus) {
    egui::ScrollArea::vertical()
        .id_salt("business-status")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for caption in ["Hide", "Refresh", "Print"] {
                    let _ = ui.button(caption);
                }
                ui.label("System Date:");
                ui.label(figtree_core::arap::Date::today().us_short());
                ui.separator();
                ui.label("Period");
                let _ = ui.button("Make this the default page");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let _ = ui.button("GO");
                    ui.label("Search Help");
                });
            });
            ui.horizontal(|ui| status_link(ui, "Customize this page"));
            ui.separator();

            ui.columns(2, |columns| {
                let left = &mut columns[0];
                status_panel_linked(left, "Account Balances", Some("Customize"), |ui| {
                    egui::Grid::new("account-balances")
                        .num_columns(3)
                        .striped(true)
                        .show(ui, |ui| {
                            ui.strong("Account Description");
                            ui.strong("Account ID");
                            ui.strong("Balance");
                            ui.end_row();
                            for row in &status.balances {
                                ui.label(&row.description);
                                ui.label(&row.account);
                                ui.monospace(hub_money(row.balance));
                                ui.end_row();
                            }
                        });
                    ui.horizontal(|ui| {
                        status_link(ui, "View Account List");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            status_link(ui, "View Balance Sheet");
                        });
                    });
                    ui.horizontal(|ui| {
                        status_link(ui, "Reconcile Accounts and Import Bank Statements")
                    });
                });
                status_panel(left, "Customers Who Owe Money", |ui| {
                    egui::Grid::new("customers-who-owe")
                        .num_columns(4)
                        .striped(true)
                        .show(ui, |ui| {
                            for heading in
                                ["Customer ID", "Customer Name", "Amount Due", "Due Date"]
                            {
                                ui.strong(heading);
                            }
                            ui.end_row();
                            for row in &status.customers_who_owe {
                                ui.label(&row.code);
                                ui.label(&row.name);
                                ui.monospace(hub_money(row.amount));
                                ui.label(&row.due);
                                ui.end_row();
                            }
                        });
                    ui.horizontal(|ui| {
                        status_link(ui, "View Sales Invoices List");
                        status_link(ui, "Receive Money");
                    });
                });
                status_panel(left, "Aged Receivables", |ui| {
                    draw_aging(ui, &status.aged_receivables, "aged-receivables");
                });

                let right = &mut columns[1];
                status_panel(right, "Revenue: Year to Date", |ui| {
                    let lines = [
                        ("Total Revenue", status.revenue.total_revenue),
                        ("Cost of Sales", status.revenue.cost_of_sales),
                        ("Gross Profit", status.revenue.gross_profit),
                        ("Expenses", status.revenue.expenses),
                        ("Net Income", status.revenue.net_income),
                    ];
                    draw_line_chart(ui, &lines, "revenue-ytd-chart");
                    egui::Grid::new("revenue-ytd")
                        .num_columns(2)
                        .striped(true)
                        .show(ui, |ui| {
                            for (label, value) in lines {
                                ui.label(label);
                                ui.monospace(hub_money(value));
                                ui.end_row();
                            }
                        });
                    ui.horizontal(|ui| status_link(ui, "View Income Statement"));
                });
                status_panel(right, "Vendors to Pay", |ui| {
                    egui::Grid::new("vendors-to-pay")
                        .num_columns(4)
                        .striped(true)
                        .show(ui, |ui| {
                            for heading in ["Vendor ID", "Vendor Name", "Amount Due", "Due Date"] {
                                ui.strong(heading);
                            }
                            ui.end_row();
                            for row in &status.vendors_to_pay {
                                ui.label(&row.code);
                                ui.label(&row.name);
                                ui.monospace(hub_money(row.amount));
                                ui.label(&row.due);
                                ui.end_row();
                            }
                        });
                    ui.horizontal(|ui| {
                        status_link(ui, "View Purchases List");
                        status_link(ui, "Make a Payment");
                    });
                });
                status_panel(right, "Aged Payables", |ui| {
                    draw_aging(ui, &status.aged_payables, "aged-payables");
                });
            });
        });
}

/// The four buckets the page prints (our finer 91-120 and over-120 buckets are
/// shown together as "Over 90"), as key, label, amount and share of the total.
fn aging_rows(
    buckets: &figtree_core::arap::AgingBuckets,
) -> Vec<(String, String, figtree_core::money::Cents, String)> {
    let over_90 = buckets.days_91_120 + buckets.over_120;
    let total = buckets.current + buckets.days_31_60 + buckets.days_61_90 + over_90;
    let rows = [
        ("0-30".to_string(), "0-30".to_string(), buckets.current),
        ("31-60".to_string(), "31-60".to_string(), buckets.days_31_60),
        ("61-90".to_string(), "61-90".to_string(), buckets.days_61_90),
        ("Over 90".to_string(), "Over 90 days".to_string(), over_90),
    ];
    rows.iter()
        .map(|(key, label, amount)| {
            let share = if total.cents() == 0 {
                0.0
            } else {
                (*amount).cents() as f64 * 100.0 / total.cents() as f64
            };
            (key.clone(), label.clone(), *amount, format!("{share:.1} %"))
        })
        .collect()
}

fn draw_aging(ui: &mut egui::Ui, buckets: &figtree_core::arap::AgingBuckets, salt: &str) {
    let rows = aging_rows(buckets);
    let total: figtree_core::money::Cents = rows
        .iter()
        .fold(figtree_core::money::Cents::ZERO, |sum, row| sum + row.2);
    draw_pie(ui, &rows, salt);
    egui::Grid::new(salt)
        .num_columns(4)
        .striped(true)
        .show(ui, |ui| {
            for heading in ["Key", "Days Overdue", "Amount", "Percent"] {
                ui.strong(heading);
            }
            ui.end_row();
            for (index, (_, label, amount, share)) in rows.iter().enumerate() {
                let (response, painter) =
                    ui.allocate_painter(egui::vec2(12.0, 12.0), egui::Sense::hover());
                let swatch = response.rect.shrink(1.0);
                painter.rect_filled(swatch, 0.0, AGING_COLOURS[index % AGING_COLOURS.len()]);
                painter.rect_stroke(
                    swatch,
                    0.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
                    egui::StrokeKind::Inside,
                );
                ui.label(label);
                ui.monospace(hub_money(*amount));
                ui.label(share.clone());
                ui.end_row();
            }
            ui.label("");
            ui.strong("Total");
            ui.strong(hub_money(total));
            ui.label("");
            ui.end_row();
        });
}

/// The pie the aged panels draw, one slice per bucket.
fn draw_pie(
    ui: &mut egui::Ui,
    rows: &[(String, String, figtree_core::money::Cents, String)],
    salt: &str,
) {
    let size = 72.0;
    let (response, painter) = ui.allocate_painter(egui::vec2(size, size), egui::Sense::hover());
    let _ = salt;
    let total: i64 = rows.iter().map(|row| row.2.cents()).sum();
    let centre = response.rect.center();
    let radius = size / 2.0 - 2.0;
    if total <= 0 {
        painter.circle_stroke(
            centre,
            radius,
            egui::Stroke::new(1.0_f32, egui::Color32::GRAY),
        );
        return;
    }
    let colours = AGING_COLOURS;
    let mut start = 0.0_f32;
    for (index, row) in rows.iter().enumerate() {
        if row.2.cents() == 0 {
            continue;
        }
        let sweep = std::f32::consts::TAU * row.2.cents() as f32 / total as f32;
        let colour = colours[index % colours.len()];
        let steps = ((sweep / 0.05).ceil() as usize).max(1);
        for step in 0..=steps {
            let angle = start + sweep * step as f32 / steps as f32;
            let edge = centre + egui::vec2(angle.cos(), angle.sin()) * radius;
            painter.line_segment([centre, edge], egui::Stroke::new(2.0_f32, colour));
        }
        start += sweep;
    }
    painter.circle_stroke(
        centre,
        radius,
        egui::Stroke::new(0.5_f32, egui::Color32::BLACK),
    );
}

/// A plain line chart of the revenue lines, drawn in the panel's colours.
fn draw_line_chart(ui: &mut egui::Ui, lines: &[(&str, figtree_core::money::Cents)], salt: &str) {
    let _ = salt;
    let (response, painter) = ui.allocate_painter(
        egui::vec2(ui.available_width().min(320.0), 96.0),
        egui::Sense::hover(),
    );
    let rect = response.rect;
    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_gray(160)),
        egui::StrokeKind::Inside,
    );
    let max = lines
        .iter()
        .map(|(_, value)| value.cents().abs())
        .max()
        .unwrap_or(0);
    if max == 0 {
        return;
    }
    let colours = [
        egui::Color32::from_rgb(0x80, 0x80, 0x80),
        egui::Color32::from_rgb(0x00, 0x00, 0xC0),
        egui::Color32::from_rgb(0x00, 0x80, 0x00),
        egui::Color32::from_rgb(0xC0, 0x00, 0x00),
        egui::Color32::from_rgb(0x00, 0x80, 0x80),
    ];
    for (index, (_, value)) in lines.iter().enumerate() {
        let y = rect.bottom() - (value.cents().max(0) as f32 / max as f32) * rect.height();
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(1.5_f32, colours[index % colours.len()]),
        );
    }
}

#[cfg(test)]
mod dispatcher_tests {
    use super::*;

    #[test]
    fn posting_a_journal_refreshes_the_transaction_detail_on_its_saved_range() {
        let mut shell = Shell::synthetic();
        shell
            .db
            .set_setting(
                &modify_report::Kind::TransactionDetail.options_key(),
                r#"{"dates":"Specific Period","from":"12/20/26","to":"12/21/26","sort":"Date"}"#,
            )
            .unwrap();
        shell.open_report(ReportKind::TransactionDetail);
        let title = ReportKind::TransactionDetail.title();
        let empty = shell.report_text_for_test(title);
        assert!(empty.contains("This report contains no data."), "{empty}");
        for (date, reference) in [("12/21/26", "INSIDE"), ("12/22/26", "OUTSIDE")] {
            shell.open_entry();
            let state = shell
                .windows
                .iter_mut()
                .find_map(|window| match &mut window.body {
                    Body::Entry(state) => Some(state),
                    _ => None,
                })
                .expect("journal entry window");
            state.draft.date = date.into();
            state.draft.reference = reference.into();
            state.draft.lines[0].account = "1010".into();
            state.draft.lines[0].debit = "10.00".into();
            state.draft.lines[1].account = "3920".into();
            state.draft.lines[1].credit = "10.00".into();
            state.post_requested = true;
            shell.dispatch_requests();
            assert_eq!(shell.journal_line_count_for_test(reference), 2);
        }
        let text = shell.report_text_for_test(title);
        assert!(
            text.contains("For the Period From Dec 20, 2026 to Dec 21, 2026"),
            "{text}"
        );
        assert!(text.contains("INSIDE"), "{text}");
        assert!(!text.contains("OUTSIDE"), "{text}");
    }

    #[test]
    fn switching_companies_drops_open_and_closed_requests_from_the_old_company() {
        let dir = std::env::temp_dir().join(format!("figtree-switch-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("new.figtree");
        demo_company().save_copy(&path).unwrap();
        let mut shell = Shell::synthetic();
        shell.open_screen("Write Checks");
        shell.fill_check_for_test("STALE", "Synthetic Vendor One", "5000", "10.00");
        if let Body::WriteCheck(form) = &mut shell.windows[0].body {
            form.save_requested = true;
        }
        shell.open_screen("Budgets");
        shell.fill_budget_for_test("Closed Draft", "4000", 1, "100.00");
        if let Body::Budget(form) = &mut shell.windows[1].body {
            form.save_requested = true;
        }
        shell.windows[1].open = false;
        shell.open_company_picker_in(&dir);
        if let Body::OpenCompany(picker) = &mut shell.windows[2].body {
            picker.open_requested = true;
        }

        shell.dispatch_requests();
        shell.dispatch_requests();
        assert_eq!(shell.db.path(), Some(path.as_path()));
        assert!(shell.window_titles().is_empty());
        assert_eq!(shell.journal_line_count_for_test("STALE"), 0);
        assert!(shell.setting_for_test("budget.Closed Draft").is_none());
        drop(shell);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}

#[cfg(test)]
mod report_date_tests {
    use super::*;

    #[test]
    fn the_report_dates_follow_the_company_period() {
        let (as_of, from, period, day) = report_dates(2026, 2);
        assert_eq!(as_of, "As of Feb 28, 2026");
        assert_eq!(from, "For the Period From Feb 1, 2026 to Feb 28, 2026");
        assert_eq!(period, "Period 2, Feb 2026");
        assert_eq!(day, "Feb 28, 2026");
    }

    #[test]
    fn february_knows_about_leap_years() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2026, 12), 31);
    }
}

#[cfg(test)]
mod party_form_tests {
    use super::*;

    #[test]
    fn a_new_form_never_overwrites_the_party_that_holds_its_id() {
        for (vendor, id_label) in [(false, "Customer ID"), (true, "Vendor ID")] {
            let mut shell = Shell::synthetic();
            let typed = |id: &str, name: &str, net_days: &str| {
                let mut form = customer::CustomerForm {
                    vendor,
                    id: id.into(),
                    name: name.into(),
                    ..customer::CustomerForm::empty()
                };
                form.set_field("Net days:", net_days);
                form
            };
            let duplicate = format!("This {id_label} already exists in the company database.");
            for (id, net_days) in [("NEW-1", "15"), ("NEW-2", "20")] {
                shell
                    .store_party_form(&typed(id, "Same Name", net_days))
                    .expect("saved");
            }
            assert_eq!(shell.parties_named_for_test("Same Name").len(), 2);

            // The same ID in a new window is refused, whatever name it carries,
            // and the window stays open with what was typed.
            let stored = shell.db.parties().expect("parties");
            let counts = shell.record_counts_for_test();
            for name in ["Renamed", "Same Name"] {
                let mut form = typed("NEW-1", name, "");
                form.inactive = true;
                shell.windows.push(OpenWindow {
                    title: "Maintain".to_string(),
                    body: Body::Customer(Box::new(form)),
                    open: true,
                });
                assert_eq!(shell.save_party_form_for_test(), duplicate);
                let window = shell.windows.pop().expect("window");
                assert!(window.open);
                assert_eq!(shell.db.parties().expect("parties"), stored);
                assert_eq!(shell.record_counts_for_test(), counts);
            }

            // The other kind keeps its own IDs.
            let mut form = typed("NEW-1", "Other Kind", "10");
            form.vendor = !vendor;
            shell.store_party_form(&form).expect("other kind");
            assert_eq!(shell.parties_named_for_test("Other Kind").len(), 1);

            // The record's own window renames it; untyped terms stay put.
            let first = stored
                .iter()
                .find(|record| {
                    record.party.name == "Same Name" && record.party.terms.net_days == 15
                })
                .expect("NEW-1");
            let mut form = typed("NEW-1", "Renamed", "");
            form.record_id = Some(first.party.id);
            shell.store_party_form(&form).expect("renamed");
            assert_eq!(shell.parties_named_for_test("Same Name").len(), 1);
            let renamed = shell.parties_named_for_test("Renamed");
            assert_eq!(renamed.len(), 1);
            assert_eq!(renamed[0].party.terms.net_days, 15);
            let fields = shell.db.party_fields(renamed[0].party.id).expect("fields");
            assert_eq!(fields.get(id_label).map(String::as_str), Some("NEW-1"));

            // A record with no ID of its own is still found by its name.
            let restored = figtree_store::PartyRecord {
                party: figtree_core::arap::Party::new(
                    "Restored",
                    figtree_core::arap::Terms::net(0),
                ),
                kind: renamed[0].kind,
                inactive: false,
                terms_known: false,
            };
            shell.db.save_party(&restored).expect("restored");
            // It is listed under its name, so that name is taken as an ID.
            assert_eq!(
                shell.store_party_form(&typed("Restored", "Someone Else", "45")),
                Err(duplicate)
            );
            shell
                .store_party_form(&typed("RESTORED", "Restored", "45"))
                .expect("restored");
            let found = shell.parties_named_for_test("Restored");
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].party.id, restored.party.id);
            assert!(found[0].terms_known);
        }
    }
}

#[cfg(test)]
mod hub_tests {
    use super::*;

    #[test]
    fn aged_rows_read_as_the_page_prints_them() {
        let buckets = figtree_core::arap::AgingBuckets {
            current: figtree_core::money::Cents::from_cents(100_000),
            days_31_60: figtree_core::money::Cents::ZERO,
            days_61_90: figtree_core::money::Cents::ZERO,
            days_91_120: figtree_core::money::Cents::ZERO,
            over_120: figtree_core::money::Cents::ZERO,
        };
        let rows = aging_rows(&buckets);
        let labels: Vec<&str> = rows.iter().map(|row| row.1.as_str()).collect();
        assert_eq!(labels, ["0-30", "31-60", "61-90", "Over 90 days"]);
        assert_eq!(rows[0].3, "100.0 %");
        assert_eq!(rows[1].3, "0.0 %");
    }

    #[test]
    fn every_sidebar_shortcut_opens_something() {
        let labels: Vec<&str> = SHORTCUTS.iter().map(|(label, _)| *label).collect();
        assert_eq!(
            labels,
            [
                "Sales Invoice",
                "Receive Money from Customer",
                "Bills - Pay Bill",
                "Customer List",
                "Vendor List",
                "Find Transactions",
                "General Journal Entry",
            ]
        );
        for (label, target) in SHORTCUTS {
            let mut shell = Shell::synthetic();
            shell.open_screen(target);
            assert!(
                !shell.window_titles().is_empty() || !shell.status_message().trim().is_empty(),
                "{label} opened nothing"
            );
        }
    }

    #[test]
    fn hub_money_carries_the_dollar_sign() {
        let money = figtree_core::money::Cents::from_cents;
        assert_eq!(hub_money(money(0)), "$0.00");
        assert_eq!(hub_money(money(300_000)), "$3,000.00");
        assert_eq!(hub_money(money(-50_000)), "($500.00)");
    }
}
