//! Shell contract: menu tree, disabled entries, VIEW columns and list status.
use figtree_app::{centre_entries, list_status, load_menus, view_columns, MenuItem, Shell};

fn tasks_menu(menus: &[MenuItem]) -> &MenuItem {
    menus
        .iter()
        .find(|m| m.text == "Tasks")
        .expect("Tasks menu")
}

#[test]
fn the_menu_tree_matches_app_json() {
    let menus = load_menus();
    let top: Vec<&str> = menus.iter().map(|m| m.text.as_str()).collect();
    assert_eq!(
        top,
        [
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
        ]
    );

    let tasks = tasks_menu(&menus);
    assert_eq!(tasks.items.len(), 35);
    assert_eq!(
        tasks.items.iter().filter(|i| i.kind == "separator").count(),
        7
    );
    // A captured submenu carries its transcribed items.
    let quotes = &tasks.items[0];
    assert_eq!(quotes.text, "Quotes/Sales Orders/Proposals");
    assert!(quotes.captured || !quotes.items.is_empty());
    let all = load_menus();
    let captured: Vec<&str> = all
        .iter()
        .filter(|m| m.captured)
        .map(|m| m.text.as_str())
        .collect();
    assert!(captured.contains(&"Tasks"));
    assert!(captured.contains(&"Maintain"));
    assert_eq!(quotes.kind, "submenu");
    assert!(quotes.items.iter().any(|i| i.text == "Quotes..."));
    let bills = tasks
        .items
        .iter()
        .find(|i| i.text == "Bills")
        .expect("Bills submenu");
    assert_eq!(bills.kind, "submenu");

    let disabled: Vec<&str> = tasks
        .items
        .iter()
        .filter(|i| i.greyed)
        .map(|i| i.text.as_str())
        .collect();
    assert_eq!(
        disabled,
        ["Select for Deposit...", "Transmit Electronic Payments..."]
    );
}

#[test]
fn disabled_entries_do_not_open_windows() {
    let menus = load_menus();
    let tasks = tasks_menu(&menus);
    let disabled = tasks
        .items
        .iter()
        .find(|i| i.text == "Transmit Electronic Payments...")
        .expect("disabled item");
    assert!(disabled.greyed);

    let mut shell = Shell::synthetic();
    assert!(!shell.open_menu_item(disabled));
    assert_eq!(shell.window_count(), 0);
}

#[test]
fn view_columns_are_looked_up_by_name() {
    let customers = view_columns("ARVIEW1");
    let accounts = view_columns("GLVIEW1");
    assert!(customers.len() > 5, "{customers:?}");
    assert!(accounts.len() > 5, "{accounts:?}");
    assert_eq!(customers[0].title, "Customer ID");
    assert_eq!(customers[1].title, "Customer Name");
    assert_eq!(accounts[0].title, "General Ledger Account ID");
    assert_eq!(accounts[1].title, "Account Description");
    assert_ne!(customers[0].title, accounts[0].title);
}

#[test]
fn the_list_status_line_shows_the_row_count() {
    assert_eq!(list_status(0), "0 rows");
    assert_eq!(list_status(1), "1 row");
    assert_eq!(list_status(3), "3 rows");
}

#[test]
fn every_centre_has_task_entries() {
    let menus = load_menus();
    for (centre, name) in figtree_app::NAV.iter().enumerate() {
        let entries = centre_entries(&menus, centre);
        assert!(!entries.is_empty(), "{name} has no entries");
    }
    let payroll = centre_entries(&menus, 4);
    assert!(payroll.iter().any(|e| e.label == "Employees"));
    assert!(payroll.iter().any(|e| e.label == "Payroll Setup"));
    let company = centre_entries(&menus, 6);
    assert!(company.iter().any(|e| e.label == "Chart of Accounts"));
    let sales = centre_entries(&menus, 1);
    assert!(sales.iter().any(|e| e.label == "Sales/Invoicing..."));
}

#[test]
fn no_vendor_name_survives() {
    let menus = load_menus();
    let mut all = String::new();
    // Labels reach the screen through the rebrand table, so check what the
    // user sees, not the reference wording the spec keeps.
    fn walk(items: &[MenuItem], out: &mut String) {
        for i in items {
            out.push_str(&figtree_app::clean(&i.text));
            walk(&i.items, out);
        }
    }
    walk(&menus, &mut all);
    assert!(!all.contains("Peachtree"), "{all}");
    assert!(!all.contains("Sage"));
}

#[test]
fn report_labels_map_to_the_stock_reports() {
    use figtree_app::ReportKind;
    assert_eq!(
        ReportKind::from_label("Trial Balance"),
        Some(ReportKind::TrialBalance)
    );
    assert_eq!(
        ReportKind::from_label("Balance Sheet"),
        Some(ReportKind::BalanceSheet)
    );
    assert_eq!(
        ReportKind::from_label("Income Statement"),
        Some(ReportKind::IncomeStatement)
    );
    assert_eq!(
        ReportKind::from_label("General Ledger"),
        Some(ReportKind::GeneralLedger)
    );
    assert_eq!(ReportKind::from_label("General Journal Entry"), None);
}

#[test]
fn opening_a_report_creates_its_window_from_the_posted_journal() {
    let mut shell = Shell::synthetic();
    let before = shell.window_count();
    let item = MenuItem {
        text: "Trial Balance".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: false,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    assert_eq!(shell.window_count(), before + 1);
    assert!(shell.status_message().contains("Trial Balance"));
}

#[test]
fn a_label_with_no_window_does_not_open_one() {
    let mut shell = Shell::synthetic();
    let before = shell.window_count();
    let item = MenuItem {
        text: "Nonexistent Thing...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: false,
        source: String::new(),
    };
    shell.open_menu_item(&item);
    assert_eq!(shell.window_count(), before);
}

#[test]
fn list_windows_have_columns_for_every_registered_list() {
    for (label, view) in figtree_app::LISTS {
        let cols = view_columns(view);
        assert!(!cols.is_empty(), "{label} has no columns for VIEW {view}");
    }
}

#[test]
fn the_demo_company_fills_the_subledger_lists() {
    let mut shell = Shell::synthetic();
    for label in ["Customers", "Vendors", "Employees", "Chart of Accounts"] {
        let item = MenuItem {
            text: label.into(),
            greyed: false,
            popup: false,
            kind: "item".into(),
            items: Vec::new(),
            captured: true,
            source: String::new(),
        };
        let before = shell.window_count();
        assert!(shell.open_menu_item(&item), "{label} should open");
        assert!(shell.window_count() > before, "{label} opened no window");
    }
}

#[test]
fn menu_labels_pass_through_the_rebrand_table() {
    assert_eq!(
        figtree_app::clean("What's New in Peachtree"),
        "What's New in Figtree"
    );
    assert_eq!(
        figtree_app::clean("Peachtree Accounting Help\tF1"),
        "Figtree Help    F1"
    );
    assert_eq!(
        figtree_app::clean("&General Journal Entry"),
        "General Journal Entry"
    );
}

#[test]
fn every_navigation_centre_has_its_tiles_in_the_reference_order() {
    let expected = [
        "Business Status",
        "Customers & Sales",
        "Vendors & Purchases",
        "Inventory & Services",
        "Employees & Payroll",
        "Banking",
        "Company",
    ];
    for (index, name) in expected.iter().enumerate() {
        assert_eq!(figtree_app::NAV[index], *name);
        assert!(figtree_app::HUB_SCREENS[index].starts_with("hub-"));
    }
    let customers = figtree_app::hub_tiles(1);
    assert_eq!(customers.first().map(String::as_str), Some("Customers"));
    assert!(customers.contains(&"Sales Invoices".to_string()));
    let banking = figtree_app::hub_tiles(5);
    assert!(banking.contains(&"Reconcile Accounts".to_string()));
    // Business Status has panels rather than tiles.
    assert!(figtree_app::hub_tiles(0).is_empty());
}

#[test]
fn a_tile_opens_the_window_with_the_same_name() {
    let mut shell = Shell::synthetic();
    let before = shell.window_count();
    let item = MenuItem {
        text: "Customers".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    assert!(shell.window_count() > before);
}

#[test]
fn maintain_customers_opens_the_reference_window() {
    let mut shell = Shell::synthetic();
    let item = MenuItem {
        text: "Customers/Prospects...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    assert_eq!(shell.window_count(), 1);
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Customers/Prospects".to_string()]
    );
}

#[test]
fn a_customer_needs_an_id_before_it_is_saved() {
    let mut form = figtree_app::customer::CustomerForm::empty();
    form.name = "Synthetic Buyer".into();
    form.save_requested = true;
    // Saving through the shell keeps the window open with a message.
    let shell = Shell::synthetic();
    assert!(shell.status_message().is_empty() || !shell.status_message().contains("Saved"));
    assert_eq!(
        figtree_app::customer::TABS[0],
        "General",
        "tab order starts at General"
    );
    assert!(form.validate().is_err());
}

#[test]
fn the_vendor_window_carries_four_tabs_where_the_customer_has_six() {
    use figtree_app::customer::{CustomerForm, VENDOR_TABS};
    let customer = CustomerForm::empty();
    assert_eq!(customer.tabs().len(), 6);
    assert_eq!(customer.tabs()[5], "Payment & Credit");
    let vendor = CustomerForm {
        vendor: true,
        ..CustomerForm::empty()
    };
    assert_eq!(vendor.tabs(), VENDOR_TABS.to_vec());
    assert_eq!(vendor.tabs()[1], "Addresses");
    assert_eq!(vendor.fields()[0], "Contact:");
    assert!(!vendor.fields().contains(&"Bill to contact:"));

    let mut shell = Shell::synthetic();
    let item = MenuItem {
        text: "Vendors...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    assert_eq!(shell.window_titles(), vec!["Maintain Vendors".to_string()]);
}

#[test]
fn reopening_a_saved_customer_fills_the_form_from_the_file() {
    let mut shell = Shell::synthetic();
    // The demo company seeds synthetic customers; open the first one.
    shell.open_party_form(false, 0);
    let fields = shell.open_party_form_fields().expect("customer window");
    let name = fields
        .get("Bill to contact:")
        .expect("bill to contact")
        .clone();
    assert!(!name.is_empty(), "the saved name comes back");
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Customers/Prospects".to_string()]
    );
}

#[test]
fn the_vendor_form_is_filled_from_the_vendor_record() {
    let mut shell = Shell::synthetic();
    shell.open_party_form(true, 0);
    assert_eq!(shell.window_titles(), vec!["Maintain Vendors".to_string()]);
    let fields = shell.open_party_form_fields().expect("vendor window");
    assert!(fields.contains_key("Contact:"), "vendors use Contact:");
}

#[test]
fn the_two_entry_windows_open_from_the_tasks_menu() {
    let mut shell = Shell::synthetic();
    for (label, title) in [
        ("Sales/Invoicing...", "Sales/Invoicing"),
        (
            "Purchases/Receive Inventory...",
            "Purchases/Receive Inventory",
        ),
    ] {
        let item = MenuItem {
            text: label.into(),
            greyed: false,
            popup: false,
            kind: "item".into(),
            items: Vec::new(),
            captured: true,
            source: String::new(),
        };
        assert!(shell.open_menu_item(&item), "{label}");
        assert!(
            shell.window_titles().iter().any(|t| t == title),
            "{title} not opened"
        );
    }
}

#[test]
fn the_purchase_window_keeps_a_gl_account_column_and_the_invoice_a_tax_column() {
    use figtree_app::invoice::{InvoiceForm, Kind};
    assert_eq!(InvoiceForm::new(Kind::Sales).kind.columns()[4], "Tax");
    assert_eq!(
        InvoiceForm::new(Kind::Purchase).kind.columns()[3],
        "GL Account"
    );
}

#[test]
fn the_payroll_wizard_opens_and_saves_through_the_company_file() {
    let mut shell = Shell::synthetic();
    let item = MenuItem {
        text: "Payroll...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    assert_eq!(
        shell.window_titles(),
        vec!["Payroll Setup Wizard".to_string()]
    );
    shell.set_payroll_uen_for_test("202612345A");
    shell.save_payroll_for_test();
    assert_eq!(shell.status_message(), "Payroll settings saved");
    assert_eq!(
        shell.payroll_setting_for_test("payroll.uen").as_deref(),
        Some("202612345A")
    );
}

#[test]
fn every_extracted_shortcut_is_advertised_on_its_menu_entry() {
    // spec/menus/shortcuts.json: the accelerator the reference prints at the
    // right of each menu entry.
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/menus/shortcuts.json");
    let raw = std::fs::read_to_string(path).expect("shortcuts");
    let doc: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let wanted = doc["shortcuts"].as_object().expect("shortcuts map");
    let menus = load_menus();
    let mut found: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    fn walk(
        items: &[MenuItem],
        path: &str,
        found: &mut std::collections::BTreeMap<String, String>,
    ) {
        for item in items {
            let (label, keys) = match item.text.split_once('\t') {
                Some((label, keys)) => (figtree_app::clean(label), Some(keys.to_string())),
                None => (figtree_app::clean(&item.text), None),
            };
            let here = format!("{path}/{label}");
            if let Some(keys) = keys {
                found.insert(here.clone(), keys);
            }
            walk(&item.items, &here, found);
        }
    }
    for top in &menus {
        let (label, keys) = match top.text.split_once('\t') {
            Some((label, keys)) => (figtree_app::clean(label), Some(keys.to_string())),
            None => (figtree_app::clean(&top.text), None),
        };
        if let Some(keys) = keys {
            found.insert(label.clone(), keys);
        }
        walk(&top.items, &label, &mut found);
    }
    let mut missing = Vec::new();
    for (path, keys) in wanted {
        let keys = keys.as_str().unwrap_or_default();
        match found.get(path) {
            Some(advertised) if advertised == keys => {}
            other => missing.push(format!("{path}: want {keys}, got {other:?}")),
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
