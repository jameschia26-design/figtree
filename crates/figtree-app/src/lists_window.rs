//! The List window every transaction window opens from its List button
//! (captures p-559 Payment List, p-573 Sales Invoice List): the reference's own
//! chrome, a date range, the search row, the Tasks and Reports sidebar, the
//! grid, and the "<thing> Listed: <n>" line under it.

pub const TOOLBAR: [&str; 7] = [
    "Close", "New", "Open", "Print", "Settings", "Refresh", "Send To",
];

pub const TASKS: [&str; 4] = [
    "View all sales orders",
    "View all customers",
    "View all payments received",
    "View item sales by customer",
];

pub const REPORTS: [&str; 6] = [
    "Customer Transaction History",
    "Customer Ledgers",
    "Items Sold to Customers",
    "Job Ledger",
    "Serial Number History",
    "Unbilled Job Expense",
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
    pub date_range: String,
    pub search_field: String,
    pub search: String,
    pub sidebar_centre: String,
}

impl ListWindow {
    /// The line under the grid: "Invoices Listed: 1".
    pub fn counted_line(&self) -> String {
        format!("{} Listed: {}", self.counted, self.rows.len())
    }

    /// The range the reference prints beside the Date Range box.
    pub fn range_line(&self) -> String {
        self.date_range.clone()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for label in TOOLBAR {
                let _ = ui.button(label);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Date Range:");
            ui.label("This Period");
            ui.label(self.range_line());
        });
        ui.horizontal(|ui| {
            ui.label("Search for:");
            ui.text_edit_singleline(&mut self.search);
            ui.label("in");
            ui.label(self.search_field.clone());
            let _ = ui.button("Search");
            let _ = ui.button("Clear Search");
        });
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label("Tasks");
                for task in TASKS {
                    ui.label(task);
                }
                ui.separator();
                ui.label("Reports");
                for report in REPORTS {
                    ui.label(report);
                }
                ui.separator();
                ui.label(self.sidebar_centre.clone());
            });
            ui.vertical(|ui| {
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
        date_range: date_range.to_string(),
        search_field: "Customer ID".to_string(),
        search: String::new(),
        sidebar_centre: "Customers & Sales".to_string(),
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
        date_range: date_range.to_string(),
        search_field: "Customer/Vendor ID".to_string(),
        search: String::new(),
        sidebar_centre: "Vendors & Purchases".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
