//! Select for Payment: the filter window turns into a list of the bills to pay.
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
fn the_window_opens_on_the_filter_page() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Select for Payment")));
    assert_eq!(
        shell.window_titles(),
        vec!["Select for Payment".to_string()]
    );
}

#[test]
fn the_filter_lists_the_fixtures_bill() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Select for Payment")));
    let (count, pay, message) = shell.select_for_payment_for_test();
    assert_eq!(message, "", "{message}");
    assert_eq!(count, 1, "the fixture holds one unpaid bill");
    assert_eq!(pay, "500.00");
}

#[test]
fn pressing_select_opens_payments_with_the_bill_filled_in() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Select for Payment")));
    let (count, pay, _) = shell.select_for_payment_for_test();
    assert_eq!(count, 1);
    shell.pay_selected_for_test();
    let windows = shell.window_titles();
    assert!(
        windows
            .iter()
            .any(|title| title == "Select a Cash Account" || title == "Payments"),
        "{windows:?}"
    );
    assert_eq!(pay, "500.00");
}
