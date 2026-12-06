//! Credit Memos: the window opens and a saved credit reduces what the customer owes.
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
fn the_window_opens_from_the_tasks_menu() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Credit Memos")));
    assert_eq!(shell.window_titles(), vec!["Credit Memos".to_string()]);
}

fn amount(text: &str) -> figtree_core::money::Cents {
    figtree_core::money::Cents::from_str_amount(text).expect("amount")
}

#[test]
fn a_saved_credit_memo_credits_the_customer_and_closes_the_window() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Credit Memos")));
    let before = amount(&shell.account_balance_for_test("1100"));
    let message = shell.save_credit_memo_for_test("SYN-C1", "CM-1", "1", "250.00");
    assert_eq!(message, "", "the window reported {message}");
    assert!(shell.window_titles().is_empty(), "the window stays open");
    let after = amount(&shell.account_balance_for_test("1100"));
    assert_eq!(
        before - after,
        amount("250.00"),
        "the customer was not credited {before} {after}"
    );
}

#[test]
fn an_unknown_customer_is_refused_in_the_reference_wording() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Credit Memos")));
    assert_eq!(
        shell.save_credit_memo_for_test("NOBODY", "CM-2", "1", "10.00"),
        "You must enter a value in the Customer ID field before continuing."
    );
}

#[test]
fn a_vendor_credit_memo_reduces_what_we_owe_that_vendor() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Vendor Credit Memos")));
    assert_eq!(
        shell.window_titles(),
        vec!["Vendor Credit Memos".to_string()]
    );
    let before = amount(&shell.account_balance_for_test("2000"));
    let message = shell.save_credit_memo_for_test("SYN-V1", "VCM-1", "1", "100.00");
    assert_eq!(message, "", "the window reported {message}");
    let after = amount(&shell.account_balance_for_test("2000"));
    // Payable sits on the credit side, so a credit memo moves it up.
    assert_eq!(
        after - before,
        amount("100.00"),
        "the vendor was not credited {before} {after}"
    );
}
