//! Select a Report or Form: the Forms tab lists the forms from the install CD.
use figtree_app::Shell;

#[test]
fn the_forms_tab_lists_the_extracted_forms_by_type() {
    let shell = Shell::synthetic();
    let (types, forms) = shell.forms_for_test();
    assert!(types > 0, "no form types were read");
    assert!(forms > 0, "no forms were read");
}

#[test]
fn report_groups_opens_the_selector_on_its_own_category() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Reports & Forms", "Report Groups...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Report or Form".to_string()]
    );
    assert_eq!(shell.selector_category_for_test(), "Report Groups");
}

#[test]
fn each_reports_and_forms_entry_opens_its_own_category() {
    for (label, category) in [
        ("Accounts Receivable...", "Accounts Receivable"),
        ("Accounts Payable...", "Accounts Payable"),
        ("Payroll...", "Payroll"),
        ("General Ledger...", "General Ledger"),
        ("Financial Statements...", "Financial Statements"),
        ("Inventory...", "Inventory"),
        ("Jobs...", "Job Reports"),
        ("Account Reconciliation...", "Account Reconciliation"),
        ("Company...", "Company Reports"),
    ] {
        let mut shell = Shell::synthetic();
        shell.open_screen_with_menu("Reports & Forms", label);
        assert_eq!(shell.selector_category_for_test(), category, "{label}");
    }
}
