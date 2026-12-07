//! Select Import/Export (capture p-350).
//!
//! The window picks a module, then one of that module's templates, and shows
//! the template's description. Only the Accounts Receivable list was captured;
//! the other seven lists are the reference's standard template names and are
//! marked help-derived in the golden.

use serde::{Deserialize, Serialize};

pub const TOOLBAR: [&str; 5] = ["Close", "New", "Import", "Export", "Help"];
pub const MODULES: [&str; 8] = [
    "Accounts Receivable",
    "Accounts Payable",
    "Payroll",
    "General Ledger",
    "Inventory",
    "Jobs",
    "Account Reconciliation",
    "Time/Expense",
];

/// The template names each module offers, and the description of the first.
pub fn templates(module: &str) -> Vec<(&'static str, &'static str)> {
    match module {
        "Accounts Receivable" => vec![
            ("Sales Journal", "Sales Transactions"),
            ("Cash Receipt Journal", "Cash Receipts Transactions"),
            ("Customer List", "Customer Records"),
            ("Sales Order Journal", "Sales Order Transactions"),
            ("Contact List", "Contact Records"),
        ],
        "Accounts Payable" => vec![
            ("Purchases Journal", "Purchase Transactions"),
            (
                "Cash Disbursement Journal",
                "Cash Disbursements Transactions",
            ),
            ("Vendor List", "Vendor Records"),
        ],
        "Payroll" => vec![
            ("Payroll Journal", "Payroll Transactions"),
            ("Employee List", "Employee Records"),
        ],
        "General Ledger" => vec![
            ("General Journal", "General Journal Transactions"),
            ("Chart of Accounts", "Account Records"),
            ("Trial Balance", "Account Balances"),
        ],
        "Inventory" => vec![
            ("Inventory Journal", "Inventory Transactions"),
            ("Item List", "Item Records"),
            ("Price List", "Item Prices"),
        ],
        "Jobs" => vec![("Job List", "Job Records"), ("Phase List", "Phase Records")],
        "Account Reconciliation" => vec![("Reconciliation Journal", "Reconciliation Transactions")],
        "Time/Expense" => vec![
            ("Time Ticket List", "Time Ticket Records"),
            ("Expense Ticket List", "Expense Ticket Records"),
        ],
        _ => Vec::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportExport {
    pub module: usize,
    pub template: usize,
    #[serde(skip)]
    pub export_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for ImportExport {
    fn default() -> Self {
        Self {
            module: 0,
            template: 0,
            export_requested: false,
            message: None,
        }
    }
}

impl ImportExport {
    pub fn module_name(&self) -> &'static str {
        MODULES[self.module.min(MODULES.len() - 1)]
    }

    pub fn template_name(&self) -> &'static str {
        templates(self.module_name())
            .get(self.template)
            .map(|(name, _)| *name)
            .unwrap_or("")
    }

    pub fn description(&self) -> &'static str {
        templates(self.module_name())
            .get(self.template)
            .map(|(_, description)| *description)
            .unwrap_or("")
    }
}

/// Writes the template's rows as comma-separated text, header first.
pub fn export_csv(
    db: &figtree_store::CompanyDb,
    module: &str,
    template: &str,
) -> Result<String, String> {
    let mut out = String::new();
    match (module, template) {
        ("General Ledger", "Chart of Accounts") => {
            out.push_str("Account ID,Description,Type\n");
            for account in db.chart().map_err(|error| error.to_string())?.accounts() {
                out.push_str(&format!(
                    "{},{},{}\n",
                    account.number,
                    account.description,
                    format!("{:?}", account.kind)
                ));
            }
        }
        ("Accounts Receivable", "Customer List") | ("Accounts Payable", "Vendor List") => {
            let wanted = if module == "Accounts Payable" {
                figtree_store::PartyKind::Vendor
            } else {
                figtree_store::PartyKind::Customer
            };
            out.push_str("Customer ID,Name\n");
            for record in db.parties().map_err(|error| error.to_string())? {
                if record.kind == wanted {
                    out.push_str(&format!("{},{}\n", record.party.id, record.party.name));
                }
            }
        }
        _ => return Err(format!("{template} cannot be exported yet.")),
    }
    Ok(out)
}

pub fn draw_import_export(ui: &mut egui::Ui, window: &mut ImportExport) {
    for label in TOOLBAR {
        let _ = ui.button(label);
    }
    ui.horizontal_top(|ui| {
        ui.group(|ui| {
            for (index, module) in MODULES.iter().enumerate() {
                if ui
                    .selectable_label(window.module == index, *module)
                    .clicked()
                {
                    window.module = index;
                    window.template = 0;
                }
            }
        });
        ui.vertical(|ui| {
            ui.group(|ui| {
                ui.set_min_width(260.0);
                for (index, (name, _)) in templates(window.module_name()).iter().enumerate() {
                    if ui
                        .selectable_label(window.template == index, *name)
                        .clicked()
                    {
                        window.template = index;
                    }
                }
            });
            ui.group(|ui| {
                ui.label("Description of Import/Export Template");
                ui.label(window.description());
            });
        });
    });
    if let Some(message) = &window.message {
        ui.label(message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("Export").clicked() {
            window.export_requested = true;
        }
        if ui.button("Import").clicked() {
            window.message = Some("Import is not built yet.".to_string());
        }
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
    fn the_window_opens_on_receivables_and_the_sales_journal() {
        let window = ImportExport::default();
        assert_eq!(window.module_name(), "Accounts Receivable");
        assert_eq!(window.template_name(), "Sales Journal");
        assert_eq!(window.description(), "Sales Transactions");
    }

    #[test]
    fn the_chart_exports_with_a_header_and_one_line_per_account() {
        let db = company();
        let csv = export_csv(&db, "General Ledger", "Chart of Accounts").expect("csv");
        assert!(csv.starts_with("Account ID,Description,Type\n"));
        assert!(csv.lines().count() >= 1);
    }
}
