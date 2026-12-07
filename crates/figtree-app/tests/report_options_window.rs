//! The report selector's Options button opens the report's own options window.
use figtree_app::Shell;

#[test]
fn options_opens_on_the_chosen_report() {
    let mut shell = Shell::default();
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
    let mut shell = Shell::default();
    shell.open_report_selector(Some("Accounts Receivable"));
    shell.select_report_for_test("Accounts Receivable", "Aged Receivables");
    shell.press_selector_options_for_test();
    assert!(shell
        .window_titles()
        .contains(&"Modify Report - Aged Receivables".to_string()));
}
