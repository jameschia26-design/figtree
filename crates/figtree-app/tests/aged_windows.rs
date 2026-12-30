//! The aged payables and vendor ledger windows answer from the company's own
//! bills, matching the reference's captured figures (p-221, p-226).
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: "capture".into(),
    }
}

#[test]
fn aged_payables_prints_the_bill_the_fixture_holds() {
    let mut shell = Shell::synthetic();
    // the demo company already holds bill B-1 for 500.00 from SYN-V1
    assert!(shell.open_menu_item(&item("<Standard> Aged Payables")));
    let text = shell.report_text_for_test("Aged Payables");
    assert!(text.contains("Aged Payables"), "{text}");
    assert!(text.contains("B-1"), "{text}");
    assert!(text.contains("500.00"), "{text}");
    assert!(text.contains("Report Total"), "{text}");
}

#[test]
fn the_vendor_ledger_shows_the_bill_as_a_purchase_journal_credit() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Vendor Ledgers")));
    let text = shell.report_text_for_test("Vendor Ledgers");
    assert!(text.contains("Synthetic Vendor One"), "{text}");
    assert!(text.contains("PJ"), "{text}");
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn the_audit_trail_report_prints_the_reference_columns() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Audit Trail Report")));
    let text = shell.report_text_for_test("Audit Trail Report");
    assert!(text.contains("Audit Trail Report"), "{text}");
    assert!(text.contains("For the Period From"), "{text}");
    assert!(
        text.contains("Filter Criteria includes: 1) All Actions."),
        "{text}"
    );
    assert!(text.contains("User Name"), "{text}");
    assert!(text.contains("Transaction Reference"), "{text}");
    assert!(text.contains("Not Available"), "{text}");
}

#[test]
fn the_payroll_journal_prints_the_pay_run_lines() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payroll Journal")));
    let text = shell.report_text_for_test("Payroll Journal");
    assert!(text.contains("Payroll Journal"), "{text}");
    // The payroll journal's own four columns (capture p-408).
    assert!(text.contains("GL Acct ID"), "{text}");
    assert!(text.contains("Amount as DR/CR"), "{text}");
    assert!(
        text.contains("Filter Criteria includes: Report order is by Check Date."),
        "{text}"
    );
    // No pay run has been posted in the fixture, so the report says so.
    assert!(
        text.contains("This report contains no data."),
        "an empty payroll journal should say so: {text}"
    );
}

#[test]
fn a_posted_pay_run_shows_up_in_the_payroll_journal() {
    let mut shell = Shell::synthetic();
    // Save the payroll wizard's settings, then run a pay run for the fixture employee.
    shell.save_payroll_defaults_for_test();
    assert!(shell.open_menu_item(&item("Employees/Sales Reps...")));
    assert_eq!(
        shell.save_employee_for_test("E010", "Synthetic", "Worker", "3,000.00"),
        ""
    );
    assert!(shell.open_menu_item(&item("Payroll Entry...")));
    // The reference asks for a tax registration number first (capture p-402).
    if shell.notice_for_test().is_some() {
        shell.press_notice_ok_for_test();
    }
    // Then the cash account question (capture p-403).
    if shell
        .window_titles()
        .iter()
        .any(|t| t == "Select a Cash Account")
    {
        shell.choose_cash_account_for_test("1010");
    }
    let message = shell.run_payroll_for_test();
    assert!(
        message.starts_with("Paid "),
        "the pay run reported {message}"
    );
    assert!(shell.open_menu_item(&item("Payroll Journal")));
    let text = shell.report_text_for_test("Payroll Journal");
    assert!(!text.contains("This report contains no data."), "{text}");
    assert!(text.contains("Wages") || text.contains("6000"), "{text}");
}
