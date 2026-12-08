//! Renders shell windows to PNGs for side-by-side checks against VM captures.
//!
//!   cargo test -p figtree-app --test render_screens -- --ignored --nocapture
//!
//! Every screen named here has a capture; the images land in out/screens/.
use figtree_app::Shell;

const SCREENS: [(&str, &str); 84] = [
    ("Select a Report or Form", "reports"),
    ("Select Import/Export", "import-export"),
    ("Automatic Backup", "auto-backup"),
    ("Back Up", "backup"),
    ("Data Verification", "data-verification"),
    ("Define Internet Connection", "internet-setup"),
    ("About Figtree Accounting", "about"),
    ("Restore", "restore"),
    ("Open Company", "open-company"),
    ("Open Company As", "open-company-as"),
    ("New Company", "new-company"),
    ("Action Items", "action-items"),
    ("Employees/Sales Reps", "maintain-employees"),
    ("Payroll Setup", "payroll-setup"),
    ("Payroll Entry", "payroll-entry"),
    ("Daily Register", "daily-register"),
    ("Payroll Journal", "payroll-journal"),
    ("Customers...", "customer-list"),
    ("", "vendor-list"),
    ("", "account-list"),
    ("", "general-journal-list"),
    ("Employees", "employee-list"),
    ("Sales Orders", "sales-orders"),
    ("Credit Memos", "credit-memos"),
    ("Select for Deposit", "select-for-deposit"),
    ("Inventory Adjustments", "inventory-adjustments"),
    ("Assemblies", "assemblies"),
    ("Account Reconciliation", "account-reconciliation"),
    ("Account Register", "account-register"),
    ("Maintain Budgets", "maintain-budgets"),
    ("Write Checks", "write-checks"),
    ("Maintain Chart of Accounts", "maintain-chart"),
    ("Jobs", "jobs"),
    ("Sales/Invoicing", "sales-invoice"),
    ("Purchases/Receive Inventory", "purchase-invoice"),
    ("Inventory Items", "inventory-item"),
    ("Company Information", "company-information"),
    ("Terms Information", "terms-information"),
    ("Maintain Purchase Templates", "purchase-templates"),
    ("Void Checks", "void-checks"),
    ("Job Defaults", "job-defaults"),
    ("General Ledger Defaults", "gl-defaults"),
    ("Expense Tickets", "expense-tickets"),
    ("Weekly Timesheet", "weekly-timesheet"),
    ("Find Transactions", "find-transactions"),
    ("Select for Purchase Orders", "select-for-purchase-orders"),
    ("Change Accounting Period", "change-accounting-period"),
    ("Statement/Invoices Defaults", "statement-defaults"),
    ("Internal Accounting Review", "internal-accounting-review"),
    ("Purge Wizard", "purge-wizard"),
    ("Year-End Wizard", "year-end-wizard"),
    ("Create Event", "create-event"),
    ("Sales Taxes", "sales-tax-wizard"),
    ("Customers/Prospects", "maintain-customers"),
    ("Customers/Prospects", "maintain-customers-contacts"),
    ("Customers/Prospects", "maintain-customers-addresses"),
    ("Customers/Prospects", "maintain-customers-history"),
    ("Customers/Prospects", "maintain-customers-sales-info"),
    ("Customers/Prospects", "maintain-customers-payment-credit"),
    ("Vendors", "maintain-vendors-addresses"),
    ("Vendors", "maintain-vendors-history"),
    ("Vendors", "maintain-vendors-purchase-info"),
    ("Quotes", "quotes"),
    ("Proposals", "proposals"),
    ("Purchase Orders", "purchase-orders"),
    ("Vendor Credit Memos", "vendor-credit-memos"),
    ("Receipts", "receipts"),
    ("Payments", "payments"),
    ("Shipments", "shipments"),
    ("Finance Charge", "finance-charge"),
    ("Item Prices", "item-prices"),
    ("Sales Taxes", "sales-taxes"),
    ("Select for Payment", "select-for-payment"),
    ("Account Reconciliation", "account-reconciliation"),
    ("Vendors", "maintain-vendors"),
    ("Time Tickets", "time-tickets"),
    ("Sales Invoices", "memorized-invoices"),
    ("Phases", "job-phases"),
    ("Cost Codes", "job-cost-codes"),
    ("Void Invoice", "void-invoice"),
    ("Customize Toolbar", "customize-toolbars"),
    ("Ship To Address", "ship-to"),
    ("Report Groups", "report-groups"),
    ("Set Up Accounting Periods", "period-setup"),
];

#[test]
#[ignore]
fn render_every_screen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/screens");
    std::fs::create_dir_all(&root).unwrap();
    for (label, name) in SCREENS {
        let mut shell = Shell::default();
        if name == "payroll-entry" {
            shell.save_payroll_defaults_for_test();
            let _ = shell.save_employee_for_test("E010", "Synthetic", "Worker", "3,000.00");
            shell.open_payroll_entry_past_prompt_for_test();
        }
        if name == "open-company" {
            // The picker only appears with no company open (capture p-360).
            shell.close_company_for_test();
        }
        if name == "general-journal-list" {
            shell.open_general_journal_list();
        } else if name == "account-list" {
            shell.open_account_list();
        } else if name == "vendor-list" {
            // "Vendor List" is also the name of a report, so the vendor list is
            // opened through its own entry (capture p-09).
            shell.open_vendor_list();
        } else if label == "Terms Information" {
            shell.open_terms_info();
        } else if label == "Maintain Purchase Templates" {
            shell.open_templates(true);
        } else if label == "Invoice Templates" {
            shell.open_templates(false);
        } else if label == "Create Event" {
            shell.open_event("12/6/2026", false);
        } else if label == "Ship To Address" {
            shell.open_ship_to_for_test();
        } else if label == "Report Groups" {
            shell.open_report_groups_for_test();
        } else if label == "Set Up Accounting Periods" {
            shell.open_period_setup_for_test();
        } else {
            shell.open_screen_for_test(label);
        }
        if let Some(tab) = name.strip_prefix("maintain-customers-").and_then(|rest| {
            [
                "contacts",
                "addresses",
                "history",
                "sales-info",
                "payment-credit",
            ]
            .iter()
            .position(|label| *label == rest)
            .map(|index| index + 1)
        }) {
            shell.set_customer_tab_for_test(tab);
        }
        if let Some(tab) = name.strip_prefix("maintain-vendors-").and_then(|rest| {
            ["addresses", "history", "purchase-info"]
                .iter()
                .position(|label| *label == rest)
                .map(|index| index + 1)
        }) {
            shell.set_customer_tab_for_test(tab);
        }
        if name == "receipts" || name == "payments" {
            // Both ask which cash account first; the capture is the window that
            // opens after the answer (capture p-205).
            shell.choose_cash_account_for_test("1010");
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(1024.0, 768.0))
                .build_ui(|ui| shell.ui(ui.ctx()));
            harness.run();
        }
        if name == "payroll-entry" {
            // The capture shows the Labor Distribution to Jobs window the Jobs
            // button opens (p-406) beside the payroll window.
            shell.press_pay_run_jobs_for_test();
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(1024.0, 768.0))
                .build_ui(|ui| shell.ui(ui.ctx()));
            harness.run();
        }
        if name == "reports" {
            let mut columns = Shell::default();
            columns.open_report_selector(Some("Payroll"));
            columns.request_columns_for_test();
            {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(1024.0, 768.0))
                    .build_ui(|ui| columns.ui(ui.ctx()));
                harness.run();
            }
            columns.close_report_selector_for_test();
            {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(1024.0, 768.0))
                    .build_ui(|ui| columns.ui(ui.ctx()));
                harness.run();
                let image = harness.render().expect("render");
                image
                    .save(root.join("reports-columns.png"))
                    .expect("save png");
            }
            let mut modify = Shell::default();
            modify.open_report_selector(Some("Payroll"));
            modify.select_report_for_test("Payroll", "Payroll Journal");
            modify.request_columns_for_test();
            {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(1024.0, 768.0))
                    .build_ui(|ui| modify.ui(ui.ctx()));
                harness.run();
            }
            modify.close_report_selector_for_test();
            {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(1024.0, 768.0))
                    .build_ui(|ui| modify.ui(ui.ctx()));
                harness.run();
                let image = harness.render().expect("render");
                image
                    .save(root.join("report-modify.png"))
                    .expect("save png");
            }
            modify.request_modify_report_link_for_test(true);
            {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(1024.0, 768.0))
                    .build_ui(|ui| modify.ui(ui.ctx()));
                harness.run();
                let image = harness.render().expect("render");
                image.save(root.join("report-fonts.png")).expect("save png");
            }
            let mut groups = Shell::default();
            groups.open_screen_for_test(label);
            assert!(groups.open_report_category_for_test("Report Groups"));
            {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(1024.0, 768.0))
                    .build_ui(|ui| groups.ui(ui.ctx()));
                harness.run();
                let image = harness.render().expect("render");
                image
                    .save(root.join("reports-groups.png"))
                    .expect("save png");
            }
            // The Forms tab has its own list and toolbar (capture p-49).
            let mut forms = Shell::default();
            forms.open_screen_for_test(label);
            forms.show_forms_tab_for_test();
            {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(1024.0, 768.0))
                    .build_ui(|ui| forms.ui(ui.ctx()));
                harness.run();
                let image = harness.render().expect("render");
                image
                    .save(root.join("reports-forms.png"))
                    .expect("save png");
            }
        }
        {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(1024.0, 768.0))
                .build_ui(|ui| shell.ui(ui.ctx()));
            harness.run();
            let image = harness.render().expect("render");
            image
                .save(root.join(format!("{name}.png")))
                .expect("save png");
        }
        println!("{name}: {:?}", shell.window_titles());
    }
}

/// The startup screen the shell shows with no company open (capture p-361).
#[test]
#[ignore]
fn render_startup_screen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/screens");
    std::fs::create_dir_all(&root).unwrap();
    let mut shell = Shell::default();
    shell.close_company_for_test();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1024.0, 768.0))
        .build_ui(|ui| shell.ui(ui.ctx()));
    harness.run();
    let image = harness.render().expect("render");
    image.save(root.join("startup.png")).expect("save png");
}

/// Business Status, the page the shell opens on (capture p-115).
#[test]
#[ignore]
fn render_business_status() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/screens");
    std::fs::create_dir_all(&root).unwrap();
    let mut shell = Shell::default();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1024.0, 768.0))
        .build_ui(|ui| shell.ui(ui.ctx()));
    harness.run();
    let image = harness.render().expect("render");
    image
        .save(root.join("business-status.png"))
        .expect("save png");
}

/// The seven navigation centres, one image each (captures p-115 .. p-122).
#[test]
#[ignore]
fn render_every_navigation_centre() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/screens");
    std::fs::create_dir_all(&root).unwrap();
    let centres = [
        (0, "business-status"),
        (1, "customers-sales"),
        (2, "vendors-purchases"),
        (3, "inventory-services"),
        (4, "employees-payroll"),
        (5, "banking"),
        (6, "company"),
    ];
    for (centre, name) in centres {
        let mut shell = Shell::default();
        shell.centre_for_test(centre);
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1024.0, 768.0))
            .build_ui(|ui| shell.ui(ui.ctx()));
        harness.run();
        let image = harness.render().expect("render");
        image
            .save(root.join(format!("hub-{name}.png")))
            .expect("save png");
    }
}
