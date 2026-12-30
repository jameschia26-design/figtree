//! The reconciliation reports print the reconciliation that was kept.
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
fn a_kept_check_shows_on_the_outstanding_checks_report() {
    let mut shell = Shell::synthetic();
    shell.save_reconciliation_for_test("Check 1001", "12/7/2026", -50_000);
    assert!(shell.open_menu_item(&item("<Standard> Outstanding Checks")));
    let text = shell.report_text_for_test("Outstanding Checks");
    assert!(text.contains("Check 1001"), "{text}");
    assert!(text.contains("500.00"), "{text}");
    assert!(text.contains("1010 - Cash on Hand"), "{text}");
}

#[test]
fn the_other_outstanding_items_report_does_not_print_a_check() {
    let mut shell = Shell::synthetic();
    shell.save_reconciliation_for_test("Check 1001", "12/7/2026", -50_000);
    assert!(shell.open_menu_item(&item("<Standard> Other Outstanding Items")));
    let text = shell.report_text_for_test("Other Outstanding Items");
    assert!(!text.contains("Check 1001"), "{text}");
    assert!(text.contains("Total"), "{text}");
}
