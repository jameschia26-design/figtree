//! The Reports & Forms menu opens the reference's selector and routes reports
//! with a builder to their own window.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: "p-124-reports-forms-menu-company.png".into(),
    }
}

#[test]
fn the_selector_opens_from_the_reports_menu() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    assert_eq!(shell.window_titles(), vec!["Select a Report or Form"]);
}

#[test]
fn selecting_a_report_with_a_builder_opens_that_report() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Aged Payables");
    let message = shell.display_selected_report_for_test();
    assert!(message.contains("Displaying Aged Payables"), "{message}");
    assert!(shell.window_titles().contains(&"Aged Payables".into()));
}

#[test]
fn a_report_with_an_empty_result_opens_with_the_reference_empty_message() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Check Register");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Check Register"
    );
    assert!(shell
        .report_text_for_test("Check Register")
        .contains("This report contains no data."));
}

#[test]
fn the_vendor_list_lists_the_vendors_in_the_demo_file() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Vendor List");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Vendor List"
    );
    let text = shell.report_text_for_test("Vendor List");
    assert!(text.contains("Synthetic Vendor One"), "{text}");
    assert!(
        text.contains("Filter Criteria includes: Report order is by ID."),
        "{text}"
    );
}

#[test]
fn cash_requirements_shows_the_outstanding_bill_with_its_due_date() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Cash Requirements");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Cash Requirements"
    );
    let text = shell.report_text_for_test("Cash Requirements");
    assert!(text.contains("B-1"), "{text}");
    assert!(text.contains("500.00"), "{text}");
    assert!(text.contains("As of "), "{text}");
}

#[test]
fn the_customer_list_and_ledgers_open_with_the_reference_empty_sentence() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Receivable", "Customer List");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Customer List"
    );
    let text = shell.report_text_for_test("Customer List");
    assert!(
        text.contains("1) Customers only. Report order is by ID."),
        "{text}"
    );
    assert!(text.contains("Customer ID"), "{text}");

    shell.select_report_for_test("Accounts Receivable", "Customer Ledgers");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Customer Ledgers"
    );
    let text = shell.report_text_for_test("Customer Ledgers");
    assert!(!text.contains("Paid"), "{text}");
    assert!(text.contains("Customer ID"), "{text}");
}

#[test]
fn the_invoice_register_matches_the_reference_fixture_invoice() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Receivable", "Invoice Register");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Invoice Register"
    );
    let text = shell.report_text_for_test("Invoice Register");
    assert!(text.contains("INV-1"), "{text}");
    assert!(text.contains("12/6/26"), "{text}");
    assert!(text.contains("1,000.00"), "{text}");
}

#[test]
fn aged_receivables_shows_the_fixture_invoice_in_the_first_bucket() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Receivable", "Aged Receivables");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Aged Receivables"
    );
    let text = shell.report_text_for_test("Aged Receivables");
    assert!(text.contains("SYN-C1"), "{text}");
    assert!(text.contains("INV-1"), "{text}");
    assert!(text.contains("1,000.00"), "{text}");
    assert!(text.contains("Customer ID"), "{text}");
    assert!(text.contains("Bill To Contact"), "{text}");
}

#[test]
fn the_chart_of_accounts_report_prints_the_reference_chart() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("General Ledger", "Chart of Accounts");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Chart of Accounts"
    );
    let text = shell.report_text_for_test("Chart of Accounts");
    assert!(text.contains("Cash on Hand"), "{text}");
    assert!(text.contains("Equity-doesn't close"), "{text}");
    assert!(text.contains("Accounts Receivable"), "{text}");
}

#[test]
fn the_cash_account_register_runs_a_balance_from_the_general_journal() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("General Ledger", "Cash Account Register");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Cash Account Register"
    );
    let text = shell.report_text_for_test("Cash Account Register");
    assert!(text.contains("1010 - Cash on Hand"), "{text}");
    assert!(text.contains("5,000.00"), "{text}");
    assert!(text.contains("3,000.00"), "{text}");
}

#[test]
fn the_trial_balance_reproduces_the_reference_figures_to_the_cent() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying General Ledger Trial Balance"
    );
    let text = shell.report_text_for_test("General Ledger Trial Balance");
    for expected in [
        "3,000.00", "2,250.00", "2,000.00", "500.00", "5,000.00", "7,750.00",
    ] {
        assert!(text.contains(expected), "missing {expected} in\n{text}");
    }
    assert!(text.contains("Total:"), "{text}");
}
