//! The List window every transaction window opens from its List button
//! (captures p-559 Payment List, p-573 Sales Invoice List): the reference's own
//! chrome, a date range, the search row, the Tasks and Reports sidebar, the
//! grid, and the "<thing> Listed: <n>" line under it.

pub const TOOLBAR: [&str; 7] = [
    "Close", "New", "Open", "Print", "Settings", "Refresh", "Send To",
];

/// The sidebar of the Sales Invoice List (p-573).
pub const SALES_TASKS: [&str; 4] = [
    "View all sales orders",
    "View all customers",
    "View all payments received",
    "View item sales by customer",
];

pub const SALES_REPORTS: [&str; 6] = [
    "Customer Transaction History",
    "Customer Ledgers",
    "Items Sold to Customers",
    "Job Ledger",
    "Serial Number History",
    "Unbilled Job Expense",
];

/// The sidebar of the Payment List (p-559).
pub const PURCHASES_TASKS: [&str; 4] = [
    "View all purchase orders",
    "View all purchases",
    "View all vendors",
    "View all vendor credit memos",
];

pub const PURCHASES_REPORTS: [&str; 6] = [
    "Aged Payables",
    "Cash Requirements",
    "Check Register",
    "Job Ledger",
    "Vendor Ledgers",
    "Vendor Transaction History",
];

/// What one list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListWindow {
    /// The window's own title, e.g. "Sales Invoice List".
    pub title: String,
    /// The plural the foot line names, e.g. "Invoices".
    pub counted: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// The reference shows a date range only on transaction lists; a record
    /// list such as the Customer List (capture p-01) has none.
    pub date_range: Option<String>,
    pub search_field: String,
    pub search: String,
    pub sidebar_centre: String,
    pub tasks: Vec<String>,
    pub reports: Vec<String>,
}

impl ListWindow {
    /// The line under the grid: "Invoices Listed: 1".
    pub fn counted_line(&self) -> String {
        format!("{} Listed: {}", self.counted, self.rows.len())
    }

    /// The range the reference prints beside the Date Range box.
    pub fn range_line(&self) -> String {
        self.date_range.clone().unwrap_or_default()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        egui::Frame::window(ui.style()).show(ui, |ui| self.draw_body(ui));
    }

    fn draw_body(&mut self, ui: &mut egui::Ui) {
        // A fixed frame keeps the wide grid scrolling inside the window instead
        // of spilling over the page behind it.
        ui.set_max_width(880.0);
        ui.horizontal(|ui| {
            for label in TOOLBAR {
                let _ = ui.button(label);
            }
        });
        if self.date_range.is_some() {
            ui.horizontal(|ui| {
                ui.label("Date Range:");
                ui.label("This Period");
                ui.label(self.range_line());
            });
        }
        ui.horizontal(|ui| {
            ui.label("Search For:");
            ui.text_edit_singleline(&mut self.search);
            ui.label("in");
            ui.label(self.search_field.clone());
            let _ = ui.button("Search");
            let _ = ui.button("Clear Search");
        });
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(200.0, 360.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.label("Tasks");
                    for task in &self.tasks {
                        ui.label(task.clone());
                    }
                    ui.separator();
                    ui.label("Reports");
                    for report in &self.reports {
                        ui.label(report.clone());
                    }
                    ui.separator();
                    ui.label(self.sidebar_centre.clone());
                },
            );
            ui.vertical(|ui| {
                egui::ScrollArea::both()
                    .max_height(360.0)
                    .max_width(560.0)
                    .show(ui, |ui| {
                        egui::Grid::new("list-window-grid")
                            .num_columns(self.columns.len().max(1))
                            .striped(true)
                            .show(ui, |ui| {
                                for column in &self.columns {
                                    ui.strong(column.clone());
                                }
                                ui.end_row();
                                for row in &self.rows {
                                    for cell in row {
                                        ui.label(cell.clone());
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                ui.label(self.counted_line());
            });
        });
    }
}

/// The Sales Invoice List the Sales/Invoicing List button opens (p-573).
pub fn invoice_list(rows: Vec<Vec<String>>, date_range: &str) -> ListWindow {
    ListWindow {
        title: "Sales Invoice List".to_string(),
        counted: "Invoices".to_string(),
        columns: [
            "Customer ID",
            "Invoice No.",
            "Period",
            "Date",
            "Status",
            "Invoice Total",
            "Net Due",
        ]
        .iter()
        .map(|c| (*c).to_string())
        .collect(),
        rows,
        date_range: Some(date_range.to_string()),
        search_field: "Customer ID".to_string(),
        search: String::new(),
        sidebar_centre: "Customers & Sales".to_string(),
        tasks: SALES_TASKS.iter().map(|t| (*t).to_string()).collect(),
        reports: SALES_REPORTS.iter().map(|t| (*t).to_string()).collect(),
    }
}

/// The sidebar of the Customer List (capture p-01).
pub const CUSTOMER_TASKS: [&str; 11] = [
    "View sales invoices",
    "View sales orders",
    "View quotes",
    "View payments received",
    "View all jobs",
    "View item sales by customer",
    "Create sales invoice",
    "Create sales order",
    "Create quote",
    "Create receipt",
    "E-mail customer",
];

pub const CUSTOMER_REPORTS: [&str; 1] = ["Aged Receivables"];

/// The Customer List the Lists menu opens (capture p-01): six columns, no date
/// range, and the customer sidebar.
pub fn customer_list(rows: Vec<Vec<String>>) -> ListWindow {
    ListWindow {
        title: "Customer List".to_string(),
        counted: "Customers".to_string(),
        columns: [
            "Customer ID",
            "Customer Name",
            "Contact",
            "Telephone 1",
            "Type",
            "Balance",
        ]
        .iter()
        .map(|c| (*c).to_string())
        .collect(),
        rows,
        date_range: None,
        search_field: "Customer ID".to_string(),
        search: String::new(),
        sidebar_centre: "Customers & Sales".to_string(),
        tasks: CUSTOMER_TASKS.iter().map(|t| (*t).to_string()).collect(),
        reports: CUSTOMER_REPORTS.iter().map(|t| (*t).to_string()).collect(),
    }
}

/// The sidebar of the Vendor List (capture p-09).
pub const VENDOR_TASKS: [&str; 9] = [
    "View purchases",
    "View purchase orders",
    "View payments",
    "View vendor credit memos",
    "E-mail vendor",
    "Create payment",
    "Create purchase",
    "Create purchase order",
    "Create vendor credit memo",
];

pub const VENDOR_REPORTS: [&str; 3] = [
    "Aged Payables",
    "Check Register",
    "Items Purchased from Vendors",
];

/// The Vendor List the Lists menu opens (capture p-09): the customer list's
/// chrome with the vendor sidebar and the vendor's own search field.
pub fn vendor_list(rows: Vec<Vec<String>>) -> ListWindow {
    ListWindow {
        title: "Vendor List".to_string(),
        counted: "Vendors".to_string(),
        columns: [
            "Vendor ID",
            "Vendor Name",
            "Contact",
            "Telephone 1",
            "Type",
            "Balance",
        ]
        .iter()
        .map(|c| (*c).to_string())
        .collect(),
        rows,
        date_range: None,
        search_field: "Vendor ID".to_string(),
        search: String::new(),
        sidebar_centre: "Vendors & Purchases".to_string(),
        tasks: VENDOR_TASKS.iter().map(|t| (*t).to_string()).collect(),
        reports: VENDOR_REPORTS.iter().map(|t| (*t).to_string()).collect(),
    }
}

/// The sidebar of the Account List (capture p-133).
pub const ACCOUNT_TASKS: [&str; 5] = [
    "View all general journal entries",
    "General Journal",
    "Reconcile account",
    "Open Account Register",
    "Open Internal Accounting Review",
];

pub const ACCOUNT_REPORTS: [&str; 6] = [
    "Account Reconciliation",
    "Account Register",
    "Account Variance",
    "Chart of Accounts",
    "General Journal",
    "General Ledger",
];

/// The Account List the Lists menu opens (capture p-133).
pub fn account_list(rows: Vec<Vec<String>>) -> ListWindow {
    ListWindow {
        title: "Account List".to_string(),
        counted: "Accounts".to_string(),
        columns: ["Account ID", "Description", "Type", "Running Balance"]
            .iter()
            .map(|c| (*c).to_string())
            .collect(),
        rows,
        date_range: None,
        search_field: "Account ID".to_string(),
        search: String::new(),
        sidebar_centre: "Banking".to_string(),
        tasks: ACCOUNT_TASKS.iter().map(|t| (*t).to_string()).collect(),
        reports: ACCOUNT_REPORTS.iter().map(|t| (*t).to_string()).collect(),
    }
}

/// The sidebar of the General Journal List (capture p-16).
pub const JOURNAL_TASKS: [&str; 3] = [
    "View all accounts",
    "Open Account Register",
    "Open Internal Accounting Review",
];

pub const JOURNAL_REPORTS: [&str; 6] = [
    "<Standard> Balance Sheet",
    "Chart of Accounts",
    "General Journal",
    "General Ledger",
    "General Ledger Trial Balance",
    "<Standard> Income Statement",
];

/// The General Journal List the Lists menu opens (capture p-16): a transaction
/// list, so it keeps the date range row.
pub fn general_journal_list(rows: Vec<Vec<String>>, date_range: &str) -> ListWindow {
    ListWindow {
        title: "General Journal List".to_string(),
        counted: "Journal Entries".to_string(),
        columns: [
            "Reference No.",
            "Period",
            "Date",
            "Amount",
            "Reverse Transaction",
        ]
        .iter()
        .map(|c| (*c).to_string())
        .collect(),
        rows,
        date_range: Some(date_range.to_string()),
        search_field: "Reference No.".to_string(),
        search: String::new(),
        sidebar_centre: "Banking".to_string(),
        tasks: JOURNAL_TASKS.iter().map(|t| (*t).to_string()).collect(),
        reports: JOURNAL_REPORTS.iter().map(|t| (*t).to_string()).collect(),
    }
}

/// The Payment List the Payments List button opens (p-559).
pub fn payment_list(rows: Vec<Vec<String>>, date_range: &str) -> ListWindow {
    ListWindow {
        title: "Payment List".to_string(),
        counted: "Payments".to_string(),
        columns: [
            "Customer/Vendor ID",
            "Check No.",
            "Period",
            "Date",
            "Amount",
        ]
        .iter()
        .map(|c| (*c).to_string())
        .collect(),
        rows,
        date_range: Some(date_range.to_string()),
        search_field: "Customer/Vendor ID".to_string(),
        search: String::new(),
        sidebar_centre: "Vendors & Purchases".to_string(),
        tasks: PURCHASES_TASKS.iter().map(|t| (*t).to_string()).collect(),
        reports: PURCHASES_REPORTS.iter().map(|t| (*t).to_string()).collect(),
    }
}

/// The Write Checks List the Write Checks List button opens (p-582).
pub fn write_checks_list(rows: Vec<Vec<String>>, date_range: &str) -> ListWindow {
    ListWindow {
        title: "Write Checks List".to_string(),
        counted: "Checks".to_string(),
        columns: ["Vendor ID", "Check No.", "Period", "Date", "Amount"]
            .iter()
            .map(|c| (*c).to_string())
            .collect(),
        rows,
        date_range: Some(date_range.to_string()),
        search_field: "Vendor ID".to_string(),
        search: String::new(),
        sidebar_centre: "Vendors & Purchases".to_string(),
        tasks: PURCHASES_TASKS.iter().map(|t| (*t).to_string()).collect(),
        reports: PURCHASES_REPORTS.iter().map(|t| (*t).to_string()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_customer_list_has_no_date_range_and_six_columns() {
        let list = customer_list(vec![vec![
            "SYN-C1".into(),
            "Synthetic Customer One".into(),
            String::new(),
            String::new(),
            String::new(),
            "1,000.00".into(),
        ]]);
        assert_eq!(
            list.columns,
            [
                "Customer ID",
                "Customer Name",
                "Contact",
                "Telephone 1",
                "Type",
                "Balance"
            ]
        );
        assert!(
            list.date_range.is_none(),
            "capture p-01 shows no date range"
        );
        assert_eq!(list.counted_line(), "Customers Listed: 1");
        assert_eq!(list.search_field, "Customer ID");
        assert_eq!(list.sidebar_centre, "Customers & Sales");
    }

    #[test]
    fn the_vendor_list_matches_capture_p_09() {
        let list = vendor_list(Vec::new());
        assert_eq!(list.title, "Vendor List");
        assert_eq!(list.search_field, "Vendor ID");
        assert_eq!(list.sidebar_centre, "Vendors & Purchases");
        assert_eq!(list.columns[0], "Vendor ID");
        assert_eq!(list.columns.len(), 6);
        assert!(list.date_range.is_none());
        assert_eq!(list.counted_line(), "Vendors Listed: 0");
        assert_eq!(list.reports[1], "Check Register");
    }

    #[test]
    fn a_transaction_list_still_shows_its_date_range() {
        let list = invoice_list(Vec::new(), "12/01/2026 to 12/31/2026");
        assert_eq!(list.range_line(), "12/01/2026 to 12/31/2026");
    }

    #[test]
    fn the_foot_line_names_what_is_listed() {
        let list = invoice_list(
            vec![vec![
                "SYN-C1".into(),
                "INV-1".into(),
                "12".into(),
                "12/6/2026".into(),
                "Unpaid".into(),
                "1,000.00".into(),
                "1,000.00".into(),
            ]],
            "12/01/2026 to 12/31/2026",
        );
        assert_eq!(list.counted_line(), "Invoices Listed: 1");
        assert_eq!(list.columns[5], "Invoice Total");
        let payments = payment_list(Vec::new(), "12/01/2026 to 12/31/2026");
        assert_eq!(payments.counted_line(), "Payments Listed: 0");
    }
}
