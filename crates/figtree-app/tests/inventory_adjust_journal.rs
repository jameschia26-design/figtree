//! A posted adjustment shows on the Inventory Adjustment Journal.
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
fn a_posted_adjustment_prints_on_its_journal() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Inventory Adjustments")));
    assert_eq!(
        shell.adjust_for_test("WIDGET", "5900", "12.50", "10.00", "-2.00"),
        ""
    );
    assert!(shell.open_menu_item(&item("<Standard> Inventory Adjustment Journal")));
    let text = shell.report_text_for_test("Inventory Adjustment Journal");
    assert!(text.contains("WIDGET") || text.contains("ADJ-1"), "{text}");
    assert!(text.contains("25.00"), "{text}");
    assert!(text.contains("GL Acct ID"), "{text}");
}

#[test]
fn the_journal_prints_the_no_data_message_before_any_adjustment() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Inventory Adjustment Journal")));
    let text = shell.report_text_for_test("Inventory Adjustment Journal");
    assert!(text.contains("This report contains no data."), "{text}");
}
