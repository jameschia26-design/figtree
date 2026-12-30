//! Physical Inventory List (p-494), Serial Number History (p-495) and the
//! Shipment Register (p-496) open from the report selector and print.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    }
}

#[test]
fn the_physical_inventory_list_prints_the_captured_headers_and_empty_notice() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Physical Inventory List")));
    let text = shell.report_text_for_test("Physical Inventory List");
    assert!(text.contains("Stocking UM"), "{text}");
    assert!(text.contains("This report contains no data."), "{text}");
}

#[test]
fn the_serial_number_history_prints_its_stacked_item_column() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Serial Number History Report")));
    let text = shell.report_text_for_test("Serial Number History Report");
    assert!(text.contains("Serial Number Status"), "{text}");
    assert!(text.contains("Transaction Reference Number"), "{text}");
}

#[test]
fn the_shipment_register_prints_no_empty_notice() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Shipment Register")));
    let text = shell.report_text_for_test("Shipment Register");
    assert!(text.contains("Shipment Status"), "{text}");
    assert!(!text.contains("This report contains no data."), "{text}");
}

#[test]
fn the_job_estimate_reports_print_the_captured_columns_and_their_empty_notice() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Job Estimates")));
    let text = shell.report_text_for_test("Job Estimates");
    assert!(text.contains("Est. Expenses"), "{text}");
    assert!(text.contains("For Customer"), "{text}");
    assert!(text.contains("This report contains no data."), "{text}");

    assert!(shell.open_menu_item(&item("<Standard> Estimated Job Expenses")));
    let expenses = shell.report_text_for_test("Estimated Job Expenses");
    assert!(expenses.contains("Diff. Expenses"), "{expenses}");
    assert!(expenses.contains("Act. Exp. Units"), "{expenses}");

    assert!(shell.open_menu_item(&item("<Standard> Estimated Job Revenue")));
    let revenue = shell.report_text_for_test("Estimated Job Revenue");
    assert!(revenue.contains("Diff. Revenue"), "{revenue}");
}

#[test]
fn the_electronic_payment_register_prints_its_captured_columns() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Electronic Payment Register")));
    let text = shell.report_text_for_test("Electronic Payment Register");
    assert!(text.contains("Check Status"), "{text}");
    assert!(text.contains("This report contains no data."), "{text}");
}
