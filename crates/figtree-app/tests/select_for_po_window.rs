//! Tasks > Select for Purchase Orders opens its filter window.
use figtree_app::select_for_po::{PoFilter, STOCK_STATUS};
use figtree_app::Shell;

#[test]
fn the_filter_window_opens_on_its_captured_defaults() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Select for Purchase Orders...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select for Purchase Orders - Filter Selection".to_string()]
    );
    let filter = PoFilter::new();
    assert!(filter.classes[0]);
    assert_eq!(STOCK_STATUS[filter.stock_status], "Out of stock");
}

#[test]
fn an_empty_company_says_no_items_meet_the_filter() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Select for Purchase Orders...");
    assert_eq!(
        shell.po_filter_ok_for_test(),
        "There are no items that meet the filter criteria."
    );
}
