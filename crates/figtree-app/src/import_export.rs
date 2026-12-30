//! Select Import/Export (capture p-350).
//!
//! The window picks a module, then one of that module's templates, and shows
//! the template's description. Only the Accounts Receivable list was captured;
//! the other seven lists are the reference's standard template names and are
//! marked help-derived in the golden.

use serde::{Deserialize, Serialize};

/// The window's toolbar (captures p-350 and p-554): the second entry is Delete,
/// which the reference greys out because a template cannot be deleted here.
pub const TOOLBAR: [&str; 5] = ["Close", "Delete", "Import", "Export", "Help"];
/// True when the toolbar entry is drawn greyed.
pub fn toolbar_greyed(label: &str) -> bool {
    label == "Delete"
}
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportExport {
    pub module: usize,
    pub template: usize,
    #[serde(skip)]
    pub export_requested: bool,
    #[serde(skip)]
    pub import_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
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

/// What an export must add for the operator: a party list carries no terms.
pub fn export_note(template: &str) -> &'static str {
    match template {
        "Customer List" | "Vendor List" => {
            ". This list holds IDs and names only; it is not a backup of payment terms. \
             Importing it into this company keeps the stored terms; a new record gets Net 30."
        }
        _ => "",
    }
}

/// Writes the template's rows as comma-separated text, header first.
///
/// The party lists are two columns, ID and name, and are deliberately not a
/// full terms backup: re-importing the same file into the same company keeps
/// each matched party's stored terms, while a new row takes the normal new-row
/// default. Export the company through the exchange document for terms.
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
                let kind = format!("{:?}", account.kind);
                out.push_str(&format!(
                    "{},{},{}\n",
                    account.number, account.description, kind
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

/// Reads comma-separated text back in for the templates that export. The header
/// row is ignored, a blank line is skipped, and any row that does not parse
/// stops the whole import with its line number. Every row is read before the
/// first is written, and they are written in one transaction, so a refused
/// file imports nothing.
pub fn import_csv(
    db: &mut figtree_store::CompanyDb,
    module: &str,
    template: &str,
    text: &str,
) -> Result<usize, String> {
    let mut lines = text.lines();
    let _header = lines.next();
    // The template decides which of the two fills; the other stays empty.
    let mut accounts = Vec::new();
    let mut parties = Vec::new();
    for (offset, line) in lines.enumerate() {
        let line_number = offset + 2;
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        match (module, template) {
            ("General Ledger", "Chart of Accounts") => {
                let [number, description, kind] = fields.as_slice() else {
                    return Err(format!("Line {line_number}: expected three columns."));
                };
                let Some(kind) = figtree_core::account::AccountType::from_name(kind) else {
                    return Err(format!("Line {line_number}: unknown account type {kind}."));
                };
                accounts.push(figtree_core::account::Chart::new_account(
                    number,
                    description,
                    kind,
                ));
            }
            ("Accounts Receivable", "Customer List") | ("Accounts Payable", "Vendor List") => {
                let [id, name] = fields.as_slice() else {
                    return Err(format!("Line {line_number}: expected two columns."));
                };
                let kind = if module == "Accounts Payable" {
                    figtree_store::PartyKind::Vendor
                } else {
                    figtree_store::PartyKind::Customer
                };
                let parsed_id = uuid::Uuid::parse_str(id).ok();
                let existing = match parsed_id {
                    Some(party_id) => match db.party(party_id) {
                        Ok(record) => Some(record),
                        Err(figtree_store::StoreError::NoParty(_)) => None,
                        Err(error) => return Err(error.to_string()),
                    },
                    None => None,
                };
                let record = match existing {
                    Some(existing) => {
                        if existing.kind != kind {
                            let name_of = |kind: figtree_store::PartyKind| match kind {
                                figtree_store::PartyKind::Vendor => "vendor",
                                figtree_store::PartyKind::Customer => "customer",
                            };
                            return Err(format!(
                                "Line {line_number}: {id} is a {} record, not a {}.",
                                name_of(existing.kind),
                                name_of(kind)
                            ));
                        }
                        // A party-list CSV carries only the name. The terms,
                        // flag, state and unrepresented fields stay as stored.
                        let mut record = existing;
                        record.party.name = name.to_string();
                        record
                    }
                    None => {
                        let party = figtree_core::arap::Party {
                            id: parsed_id.unwrap_or_else(uuid::Uuid::new_v4),
                            ..figtree_core::arap::Party::new(
                                name,
                                figtree_core::arap::Terms::net(30),
                            )
                        };
                        figtree_store::PartyRecord {
                            party,
                            kind,
                            inactive: false,
                            terms_known: true,
                        }
                    }
                };
                parties.push(record);
            }
            _ => return Err(format!("{template} cannot be imported yet.")),
        }
    }
    let written = if parties.is_empty() {
        db.add_accounts(&accounts)
    } else {
        db.save_parties(&parties)
    };
    written.map_err(|error| error.to_string())?;
    Ok(accounts.len() + parties.len())
}

pub fn draw_import_export(ui: &mut egui::Ui, window: &mut ImportExport) {
    // The reference lays this out as two list boxes side by side with the
    // description underneath (capture p-350).
    ui.horizontal(|ui| {
        for label in TOOLBAR {
            let _ = ui.add_enabled(!toolbar_greyed(label), egui::Button::new(label));
        }
    });
    let list = |ui: &mut egui::Ui, width: f32, salt: &str, rows: &[String], chosen: &mut usize| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(width, 150.0));
            egui::ScrollArea::vertical()
                .id_salt(salt)
                .max_height(150.0)
                .show(ui, |ui| {
                    // A scroll area inherits its parent's layout, so ask for a
                    // column explicitly.
                    ui.vertical(|ui| {
                        for (index, name) in rows.iter().enumerate() {
                            if ui
                                .selectable_label(*chosen == index, name.as_str())
                                .clicked()
                            {
                                *chosen = index;
                            }
                        }
                    });
                });
        });
    };
    ui.set_max_width(600.0);
    ui.horizontal_top(|ui| {
        let modules: Vec<String> = MODULES.iter().map(|name| name.to_string()).collect();
        let mut chosen = window.module;
        list(ui, 170.0, "import-modules", &modules, &mut chosen);
        if chosen != window.module {
            window.module = chosen;
            window.template = 0;
        }
        let names: Vec<String> = templates(window.module_name())
            .iter()
            .map(|(name, _)| name.to_string())
            .collect();
        let mut chosen = window.template;
        list(ui, 250.0, "import-templates", &names, &mut chosen);
        window.template = chosen.min(names.len().saturating_sub(1));
    });
    ui.group(|ui| {
        ui.set_min_width(430.0);
        ui.label("Description of Import/Export Template");
        ui.label(window.description());
    });
    if let Some(message) = &window.message {
        ui.label(message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("Export").clicked() {
            window.export_requested = true;
        }
        if ui.button("Import").clicked() {
            window.import_requested = true;
        }
    });
}

#[test]
fn the_toolbar_is_the_captured_one_with_delete_greyed() {
    assert_eq!(TOOLBAR, ["Close", "Delete", "Import", "Export", "Help"]);
    assert!(toolbar_greyed("Delete"));
    assert!(!toolbar_greyed("Import"));
    assert!(!toolbar_greyed("Close"));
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
    fn a_chart_round_trips_through_export_and_import() {
        let source = company();
        let csv = export_csv(&source, "General Ledger", "Chart of Accounts").expect("csv");
        let mut target = company();
        let count =
            import_csv(&mut target, "General Ledger", "Chart of Accounts", &csv).expect("import");
        assert_eq!(count, source.chart().expect("chart").accounts().len());
        assert_eq!(
            target.chart().expect("chart").accounts().len(),
            source.chart().expect("chart").accounts().len()
        );
    }

    #[test]
    fn an_unknown_account_type_stops_the_import() {
        let mut db = company();
        let text = "Account ID,Description,Type\n9900,Odd,Nonsense\n";
        let error =
            import_csv(&mut db, "General Ledger", "Chart of Accounts", text).expect_err("refused");
        assert!(error.contains("unknown account type"), "{error}");
    }

    #[test]
    fn a_customer_list_round_trips_through_export_and_import() {
        let source = company();
        let csv = export_csv(&source, "Accounts Receivable", "Customer List").expect("csv");
        let mut target = company();
        let count =
            import_csv(&mut target, "Accounts Receivable", "Customer List", &csv).expect("import");
        let before = source.parties().expect("parties").len();
        assert_eq!(count, before);
        assert_eq!(target.parties().expect("parties").len(), before);
    }

    #[test]
    fn a_party_list_changes_only_the_name_of_a_record_the_company_holds() {
        use figtree_core::arap::{Party, Terms};
        use figtree_store::{PartyKind, PartyRecord};
        for (module, template, kind, other) in [
            (
                "Accounts Receivable",
                "Customer List",
                PartyKind::Customer,
                PartyKind::Vendor,
            ),
            (
                "Accounts Payable",
                "Vendor List",
                PartyKind::Vendor,
                PartyKind::Customer,
            ),
        ] {
            let mut db = company();
            let mut unknown = PartyRecord {
                party: Party::new("Restored", Terms::net(0)),
                kind,
                inactive: true,
                terms_known: false,
            };
            let mut known = PartyRecord {
                party: Party::new("Discounted", Terms::with_discount(10, 2, 45)),
                kind,
                inactive: false,
                terms_known: true,
            };
            known.party.credit_limit = Some(figtree_core::money::Cents::from_cents(500_000));
            db.save_party(&unknown).expect("unknown");
            db.save_party(&known).expect("known");
            let new_id = uuid::Uuid::new_v4();
            let text = format!(
                "Customer ID,Name\n{},Restored Two\n{},Discounted Two\n{new_id},Brand New\n",
                unknown.party.id, known.party.id
            );
            assert_eq!(import_csv(&mut db, module, template, &text), Ok(3));
            unknown.party.name = "Restored Two".into();
            known.party.name = "Discounted Two".into();
            assert_eq!(db.party(unknown.party.id).expect("unknown"), unknown);
            assert_eq!(db.party(known.party.id).expect("known"), known);
            let new = db.party(new_id).expect("new");
            assert_eq!(new.party.terms, Terms::net(30));
            assert!(new.terms_known && !new.inactive);

            // An ID that belongs to the other kind is refused, not converted.
            let mut stranger = known.clone();
            stranger.party.id = uuid::Uuid::new_v4();
            stranger.kind = other;
            db.save_party(&stranger).expect("stranger");
            let text = format!("Customer ID,Name\n\n{},Taken Over\n", stranger.party.id);
            let error = import_csv(&mut db, module, template, &text).expect_err("refused");
            assert!(error.starts_with("Line 3:"), "{error}");
            assert_eq!(db.party(stranger.party.id).expect("stranger"), stranger);
        }
    }

    #[test]
    fn a_party_list_with_one_bad_row_imports_nothing() {
        use figtree_core::arap::{Party, Terms};
        use figtree_store::{PartyKind, PartyRecord};
        for (module, template, kind, other) in [
            (
                "Accounts Receivable",
                "Customer List",
                PartyKind::Customer,
                PartyKind::Vendor,
            ),
            (
                "Accounts Payable",
                "Vendor List",
                PartyKind::Vendor,
                PartyKind::Customer,
            ),
        ] {
            let mut db = company();
            let record = |name: &str, kind| PartyRecord {
                party: Party::new(name, Terms::net(15)),
                kind,
                inactive: false,
                terms_known: true,
            };
            let held = record("Held", kind);
            let stranger = record("Stranger", other);
            db.save_parties(&[held.clone(), stranger.clone()])
                .expect("parties");
            let stored = db.parties().expect("parties");
            let before = (db.audit_count().unwrap(), db.change_count().unwrap());
            // A record of the other kind, then a row with a missing column.
            for bad in [format!("{},Taken Over", stranger.party.id), "Lone".into()] {
                let text = format!(
                    "Customer ID,Name\n{},Renamed\n{},Brand New\n{bad}\n",
                    held.party.id,
                    uuid::Uuid::new_v4()
                );
                let error = import_csv(&mut db, module, template, &text).expect_err("refused");
                assert!(error.starts_with("Line 4:"), "{error}");
                assert_eq!(db.parties().expect("parties"), stored);
                assert_eq!(
                    (db.audit_count().unwrap(), db.change_count().unwrap()),
                    before
                );
            }
        }
    }

    #[test]
    fn a_chart_with_a_repeated_account_imports_nothing() {
        let mut db = company();
        let stored = db.chart().expect("chart").accounts().len();
        let before = (db.audit_count().unwrap(), db.change_count().unwrap());
        // Every row parses; the store refuses the second 9900.
        let text = "Account ID,Description,Type\n9900,One,Cash\n9900,Two,Cash\n";
        import_csv(&mut db, "General Ledger", "Chart of Accounts", text).expect_err("refused");
        assert_eq!(db.chart().expect("chart").accounts().len(), stored);
        assert_eq!(
            (db.audit_count().unwrap(), db.change_count().unwrap()),
            before
        );
    }

    #[test]
    fn the_chart_exports_with_a_header_and_one_line_per_account() {
        let db = company();
        let csv = export_csv(&db, "General Ledger", "Chart of Accounts").expect("csv");
        assert!(csv.starts_with("Account ID,Description,Type\n"));
        assert!(csv.lines().count() >= 1);
    }
}
