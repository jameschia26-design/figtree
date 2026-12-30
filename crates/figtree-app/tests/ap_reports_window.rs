//! The payroll tax report answers with the reference's own notice.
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
fn the_payroll_tax_report_refuses_until_a_tax_is_selected() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Payroll Tax Report")));
    let text = shell.notice_text_for_test("Payroll Tax Report");
    assert!(
        text.contains("No tax was selected for the report."),
        "{text}"
    );
}
