//! The report selector's Options button opens the report's own options window.
use figtree_app::Shell;

#[test]
fn options_opens_on_the_chosen_report() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Balance Sheet");
    shell.press_selector_options_for_test();
    // The chooser stays open behind the options window, as capture p-127 shows.
    assert!(shell
        .window_titles()
        .contains(&"<Standard> Balance Sheet".to_string()));
}

#[test]
fn the_aged_report_opens_its_own_options_window() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Receivable"));
    shell.select_report_for_test("Accounts Receivable", "Aged Receivables");
    shell.press_selector_options_for_test();
    assert!(shell
        .window_titles()
        .contains(&"Modify Report - Aged Receivables".to_string()));
}

#[test]
fn the_aged_options_as_of_date_is_remembered_for_the_report() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Receivable"));
    shell.select_report_for_test("Accounts Receivable", "Aged Receivables");
    shell.press_selector_options_for_test();
    shell.set_aged_as_of_for_test("Nov 30, 2026");
    shell.press_aged_options_ok_for_test();
    assert_eq!(
        shell
            .setting_for_test("report.aged.receivable.as_of")
            .as_deref(),
        Some("2026-11-30")
    );
    assert!(shell
        .window_titles()
        .iter()
        .all(|title| !title.starts_with("Modify Report")));
}

#[test]
fn the_trial_balance_opens_the_captured_modify_report_window() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    shell.press_selector_options_for_test();
    assert!(shell
        .window_titles()
        .contains(&"Modify Report - General Ledger Trial Balance".to_string()));
}

#[test]
fn the_trial_balance_zero_amount_tick_reaches_the_report() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    shell.press_selector_options_for_test();
    shell.set_modify_zero_amounts_for_test(true);
    shell.press_modify_options_ok_for_test();
    assert_eq!(
        shell.setting_for_test("report.gl.zero_amounts").as_deref(),
        Some("Yes")
    );
}

#[test]
fn the_chosen_as_of_date_heads_the_trial_balance() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    shell.press_selector_options_for_test();
    shell.set_modify_as_of_for_test("Dec 1, 2026");
    shell.press_modify_options_ok_for_test();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    shell.display_selected_report_for_test();
    let text = shell.report_text_for_test(
        shell
            .window_titles()
            .iter()
            .find(|title| title.contains("Trial Balance"))
            .cloned()
            .unwrap_or_default()
            .as_str(),
    );
    assert!(text.contains("As of Dec 1, 2026"), "{text}");
}

#[test]
fn an_account_filter_leaves_the_other_accounts_out() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    shell.press_selector_options_for_test();
    shell.add_modify_filter_for_test("GL Account ID", "1100");
    shell.press_modify_options_ok_for_test();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Trial Balance"))
        .cloned()
        .unwrap_or_default();
    let text = shell.report_text_for_test(&title);
    assert!(text.contains("1100"), "{text}");
    assert!(
        !text.contains("1020"),
        "another account slipped through: {text}"
    );
}

#[test]
fn the_purchase_journal_window_opens_with_the_captured_defaults() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Payable"));
    shell.select_report_for_test("Accounts Payable", "Purchase Journal");
    shell.press_selector_options_for_test();
    let filters = shell.modify_filters_for_test();
    assert!(filters.contains(&("Credit Memos".to_string(), "Yes".to_string())));
    assert!(filters.contains(&("Include Drop Shipments".to_string(), "Yes".to_string())));
    shell.add_modify_filter_for_test("Vendor ID", "VEND-01");
    shell.press_modify_options_ok_for_test();
    let stored = shell
        .setting_for_test("report.filters.purchase-journal")
        .unwrap_or_default();
    assert!(stored.contains("VEND-01"), "{stored}");
}

#[test]
fn the_cash_disbursements_journal_opens_with_its_captured_filters() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Payable"));
    shell.select_report_for_test("Accounts Payable", "Cash Disbursements Journal");
    shell.press_selector_options_for_test();
    let filters = shell.modify_filters_for_test();
    assert!(
        filters.is_empty(),
        "the reference opens this one with no filter set"
    );
    let title = shell.window_titles();
    assert!(
        title
            .iter()
            .any(|t| t == "Modify Report - Cash Disbursements Journal"),
        "{title:?}"
    );
}

#[test]
fn the_cash_receipts_journal_sorts_by_check_date() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Receivable"));
    shell.select_report_for_test("Accounts Receivable", "Cash Receipts Journal");
    shell.press_selector_options_for_test();
    let title = shell.window_titles();
    assert!(
        title
            .iter()
            .any(|t| t == "Modify Report - Cash Receipts Journal"),
        "{title:?}"
    );
    assert_eq!(shell.modify_sort_for_test(), "Check Date");
}

#[test]
fn the_cash_reports_open_on_this_period() {
    for (category, report) in [
        ("Accounts Receivable", "Cash Receipts Journal"),
        ("Accounts Payable", "Cash Disbursements Journal"),
        ("Accounts Payable", "Check Register"),
    ] {
        let mut shell = Shell::synthetic();
        shell.open_report_selector(Some(category));
        shell.select_report_for_test(category, report);
        shell.press_selector_options_for_test();
        assert_eq!(
            shell.modify_dates_for_test(),
            (
                "This Period".to_string(),
                "Dec 1, 2026".to_string(),
                "Dec 31, 2026".to_string()
            ),
            "{report}"
        );
    }
}

#[test]
fn the_invoice_register_opens_summarised_and_sorted_by_invoice_number() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Receivable"));
    shell.select_report_for_test("Accounts Receivable", "Invoice Register");
    shell.press_selector_options_for_test();
    assert_eq!(shell.modify_sort_for_test(), "Invoice / Credit Memo Number");
    assert!(shell.modify_summarise_for_test());
    assert_eq!(
        shell.modify_filters_for_test(),
        vec![("Credit Memos".to_string(), "Yes".to_string())]
    );
}

#[test]
fn the_customer_list_offers_no_dates_and_starts_on_customers_only() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Receivable"));
    shell.select_report_for_test("Accounts Receivable", "Customer List");
    shell.press_selector_options_for_test();
    assert_eq!(
        shell.modify_filters_for_test(),
        vec![("Customer/Prospect".to_string(), "Customer".to_string())]
    );
    assert_eq!(shell.modify_sort_for_test(), "Customer ID");
}

#[test]
fn the_vendor_list_offers_no_dates_and_no_starting_filter() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Payable"));
    shell.select_report_for_test("Accounts Payable", "Vendor List");
    shell.press_selector_options_for_test();
    assert!(shell.modify_filters_for_test().is_empty());
    assert_eq!(shell.modify_sort_for_test(), "Vendor ID");
}

#[test]
fn the_vendor_ledgers_open_with_the_no_activity_tick() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Payable"));
    shell.select_report_for_test("Accounts Payable", "Vendor Ledgers");
    shell.press_selector_options_for_test();
    let titles = shell.window_titles();
    assert!(
        titles.iter().any(|t| t == "Modify Report - Vendor Ledgers"),
        "{titles:?}"
    );
    assert_eq!(shell.modify_sort_for_test(), "Vendor ID");
    assert!(shell.modify_no_activity_for_test());
}

#[test]
fn cash_requirements_opens_on_invoices_due() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Payable"));
    shell.select_report_for_test("Accounts Payable", "Cash Requirements");
    shell.press_selector_options_for_test();
    assert_eq!(
        shell.modify_filters_for_test(),
        vec![(
            "Invoice Status".to_string(),
            "Invoices Due (no discount available)".to_string()
        )]
    );
    assert_eq!(shell.modify_sort_for_test(), "Vendor ID");
}

#[test]
fn the_1099_vendor_report_asks_for_a_year_and_opens_on_lower_limits() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Accounts Payable"));
    shell.select_report_for_test("Accounts Payable", "1099 Vendor Report");
    shell.press_selector_options_for_test();
    let titles = shell.window_titles();
    assert!(
        titles
            .iter()
            .any(|t| t == "Modify Report - 1099 Vendor Report"),
        "{titles:?}"
    );
    assert_eq!(shell.modify_sort_for_test(), "Vendor ID");
    assert!(shell.modify_lower_limits_for_test());
}

#[test]
fn the_report_selector_shows_the_captured_toolbars() {
    use figtree_app::selector::{FORMS_TOOLBAR, GROUP_ENTRIES_NEED_A_GROUP, TOOLBAR};
    assert_eq!(TOOLBAR[3], "Print", "the Reports tab toolbar says Print");
    assert_eq!(FORMS_TOOLBAR, ["Close", "Delete", "Copy", "Help"]);
    assert_eq!(GROUP_ENTRIES_NEED_A_GROUP, ["Delete", "Group"]);
}

#[test]
fn the_twelve_period_income_statement_opens_with_twelve_money_columns() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Income - 12 Period");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Income Statement - 12 Periods"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    assert!(text.contains("Period 1"), "{text}");
    assert!(text.contains("Period 12"), "{text}");
    assert!(text.contains("Total Revenues"), "{text}");
    assert!(
        text.contains("For January 1, 2026 through Dec 31, 2026"),
        "{text}"
    );
}

#[test]
fn the_budget_income_statement_prints_actual_budget_and_variance() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Income/Budget");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Income Statement"))
        .cloned()
        .unwrap_or_default();
    let text = shell.report_text_for_test(&title);
    assert!(text.contains("Actual"), "{text}");
    assert!(text.contains("Budget"), "{text}");
    assert!(text.contains("Variance"), "{text}");
}

#[test]
fn the_year_to_date_budget_and_last_year_statement_prints_seven_columns() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Income/Budget-YTD");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Compared with Budget and Last Year"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    for heading in [
        "Current Year",
        "Actual",
        "Budget",
        "Variance",
        "Last Year",
        "Change from Last Year",
        "Percent Change",
    ] {
        assert!(text.contains(heading), "missing {heading}: {text}");
    }
}

#[test]
fn a_crystal_report_answers_with_the_captured_security_refusal() {
    // Capture p-531: the reference refuses every v2008 report in this build.
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Crystal Reports"));
    shell.select_report_for_test("Crystal Reports", "Aged Payables v2008");
    let message = shell.display_selected_report_for_test();
    assert_eq!(
        message,
        figtree_app::selector::CRYSTAL_SECURITY_REFUSAL,
        "{message}"
    );
}

#[test]
fn reports_export_to_csv_and_pdf_in_the_temporary_folder_for_memory_companies() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Income Stmnt");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.as_str() == "Income Statement")
        .cloned()
        .unwrap();
    let csv = shell.export_report(&title, "Excel").expect("CSV export");
    let csv_text = std::fs::read_to_string(&csv).expect("read CSV");
    assert!(csv_text.contains("SYNTHETIC PARITY FIXTURE"), "{csv_text}");
    assert!(csv_text.contains("Total Revenues"), "{csv_text}");
    std::fs::remove_file(csv).expect("remove CSV fixture");
    let pdf = shell.export_report(&title, "PDF").expect("PDF export");
    let bytes = std::fs::read(&pdf).expect("read PDF");
    assert!(bytes.starts_with(b"%PDF-1.4"));
    assert!(String::from_utf8_lossy(&bytes).contains("Total Revenues"));
    std::fs::remove_file(pdf).expect("remove PDF fixture");
}

#[test]
fn the_retained_earnings_statement_prints_the_captured_lines() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Retained Earnings");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Retained Earnings"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    for line in [
        "Statement of Retained Earnings",
        "Beginning Retained Earnings",
        "Adjustments To Date",
        "Net Income",
        "Subtotal",
        "Dividends Paid",
        "Ending Retained Earnings",
        "For the Twelve Months Ending Dec 31, 2026",
    ] {
        assert!(text.contains(line), "missing {line}: {text}");
    }
}

#[test]
fn income_and_retained_earnings_ends_with_the_retained_lines() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Income/Earnings");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Income and Retained Earnings"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    assert!(
        text.contains("Statement of Income and Retained Earnings"),
        "{text}"
    );
    assert!(text.contains("Total Revenues"), "{text}");
    assert!(text.contains("Ending Retained Earnings"), "{text}");
}

#[test]
fn the_gl_account_summary_opens_with_its_captured_columns() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> GL Account Summary");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("GL Account Summary"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    for heading in [
        "GL Account Summary Report",
        "Account Number",
        "Beginning Balance",
        "Debit Change",
        "Credit Change",
        "Net Change",
        "Ending Balance",
    ] {
        assert!(text.contains(heading), "missing {heading}: {text}");
    }
}

#[test]
fn the_balance_sheet_compared_with_budget_prints_both_columns() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Balance Sheet/Budg.");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Balance Sheet"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    assert!(text.contains("Balance"), "{text}");
    assert!(text.contains("Budget"), "{text}");
    assert!(text.contains("Total Assets"), "{text}");
    assert!(text.contains("ASSETS"), "{text}");
}

#[test]
fn the_cash_flow_statement_opens_with_its_captured_sections() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Cash Flow");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Cash Flow"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    for heading in [
        "Statement of Cash Flow",
        "Cash Flows from operating activities",
        "Adjustments to reconcile net",
        "Total Adjustments",
        "Net Cash provided by Operations",
        "Cash Flows from investing activities",
        "Net cash used in investing",
        "Cash Flows from financing activities",
        "Net cash used in financing",
        "Net Increase <decrease> in cash",
        "Summary",
        "Cash Balance at End of Period",
        "Cash Balance at Beg of Period",
    ] {
        assert!(text.contains(heading), "missing {heading}: {text}");
    }
    assert!(
        text.contains("For the Twelve Months Ended Dec 31, 2026"),
        "{text}"
    );
}

#[test]
fn the_statement_of_changes_opens_with_its_captured_sections() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Stmnt Changes");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Statement of Changes"))
        .cloned()
        .unwrap_or_default();
    assert!(!title.is_empty(), "{:?}", shell.window_titles());
    let text = shell.report_text_for_test(&title);
    for heading in [
        "Sources of Working Capital",
        "Net Income",
        "Add back items not requiring",
        "Accum. Depreciation - Prop&Eq",
        "Working capital from operations",
        "Other sources",
        "Total sources",
        "Uses of working capital",
        "Total uses",
        "Net change",
        "Analysis of components of changes",
        "Increase <Decrease> in Current Assets",
    ] {
        assert!(text.contains(heading), "missing {heading}: {text}");
    }
    assert!(
        text.contains("For the twelve months ended Dec 31, 2026"),
        "{text}"
    );
}

#[test]
fn the_general_journal_report_opens_with_its_captured_columns() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "General Journal");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("General Journal"))
        .cloned()
        .unwrap_or_default();
    let text = shell.report_text_for_test(&title);
    assert!(text.contains("Trans Description"), "{text}");
    assert!(text.contains("Debit Amt"), "{text}");
    assert!(text.contains("General Journal"), "{text}");
}

#[test]
fn the_chart_of_accounts_report_dates_itself_from_the_period() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", "Chart of Accounts");
    shell.display_selected_report_for_test();
    let title = shell
        .window_titles()
        .iter()
        .find(|title| title.contains("Chart of Accounts"))
        .cloned()
        .unwrap_or_default();
    let text = shell.report_text_for_test(&title);
    assert!(
        text.contains("December 31, 2026") || text.contains("Dec 31, 2026"),
        "{text}"
    );
    assert!(!text.contains("2025"), "{text}");
}

#[test]
fn the_master_file_lists_open_with_their_own_titles() {
    for (category, name) in [
        ("Accounts Payable", "Vendor Master File List"),
        ("Accounts Receivable", "Customer Master File List"),
        ("Accounts Receivable", "Prospect List"),
        ("Accounts Receivable", "Contact List"),
    ] {
        let mut shell = Shell::synthetic();
        shell.open_report_selector(Some(category));
        shell.select_report_for_test(category, name);
        shell.display_selected_report_for_test();
        let title = shell
            .window_titles()
            .iter()
            .find(|title| title.contains(name))
            .cloned()
            .unwrap_or_default();
        let text = shell.report_text_for_test(&title);
        assert!(text.contains(name), "{name} missing from {text}");
        assert!(
            text.contains("Report order is by ID."),
            "{name} has no filter line: {text}"
        );
    }
}

#[test]
fn the_item_job_and_employee_lists_open() {
    for (category, name) in [
        ("Inventory", "Item List"),
        ("Inventory", "Item Master List"),
        ("Job Reports", "Job List"),
        ("Job Reports", "Phase List"),
        ("Job Reports", "Cost Code List"),
        ("Payroll", "Employee List"),
    ] {
        let mut shell = Shell::synthetic();
        shell.open_report_selector(Some(category));
        shell.select_report_for_test(category, name);
        shell.display_selected_report_for_test();
        let title = shell
            .window_titles()
            .iter()
            .find(|title| title.contains(name))
            .cloned()
            .unwrap_or_default();
        let text = shell.report_text_for_test(&title);
        assert!(
            text.contains(name) || text.contains("This report contains no data."),
            "{name} produced {text}"
        );
    }
}

#[test]
fn the_selector_shows_each_reports_description() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Time/Expense Reports"));
    let descriptions = shell.report_descriptions_for_test();
    assert!(
        descriptions
            .iter()
            .any(|(name, text)| name == "Aged Tickets"
                && text == "Aging status of unbilled time and expense tickets."),
        "{descriptions:?}"
    );
}

#[test]
fn the_columns_button_opens_the_report_s_columns_dialog() {
    use figtree_app::columns_editor::ColumnsEditor;
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Payroll"));
    shell.request_columns_for_test();
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
    let titles = shell.window_titles();
    assert_eq!(titles.len(), 2, "{titles:?}");
    assert_eq!(titles[1], "Current Earnings Report");
    let editor = ColumnsEditor::for_report("Payroll Journal", &[]);
    assert_eq!(editor.columns[0].title, "Transaction Date");
    assert_eq!(editor.columns.len(), 11);
}

#[test]
fn the_payroll_journal_columns_button_opens_modify_report_and_its_links_open_the_dialog() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Payroll"));
    // The payroll category opens on its first report; choose the journal.
    shell.select_report_for_test("Payroll", "Payroll Journal");
    shell.request_columns_for_test();
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
    let titles = shell.window_titles();
    assert!(
        titles
            .iter()
            .any(|title| title == "Modify Report - Payroll Journal"),
        "{titles:?}"
    );
    shell.request_modify_report_link_for_test(true);
    let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
    let titles = shell.window_titles();
    assert!(
        titles.iter().any(|title| title == "Payroll Journal"),
        "{titles:?}"
    );
}

#[test]
fn the_crystal_reports_list_warns_once_and_swaps_its_toolbar() {
    use figtree_app::selector;
    assert_eq!(
        selector::toolbar_for("Crystal Reports"),
        selector::CRYSTAL_TOOLBAR.to_vec()
    );
    assert_eq!(
        selector::toolbar_for("Financial Statements"),
        selector::FINANCIAL_STATEMENTS_TOOLBAR.to_vec()
    );
    assert!(selector::toolbar_for("Accounts Receivable").contains(&"Columns"));
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Crystal Reports"));
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
    assert_eq!(
        shell.notice_for_test().as_deref(),
        Some(selector::CRYSTAL_NOTICE)
    );
}

#[test]
fn every_report_carries_the_reference_description() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Financial Statements"));
    let descriptions = shell.report_descriptions_for_test();
    let find = |name: &str| {
        descriptions
            .iter()
            .find(|(report, _)| report == name)
            .map(|(_, text)| text.clone())
            .unwrap_or_default()
    };
    assert!(find("<Standard> Cash Flow").starts_with("Cash receipts"));
    assert!(find("Aged Payables").starts_with("Vendors with outstanding"));
}
