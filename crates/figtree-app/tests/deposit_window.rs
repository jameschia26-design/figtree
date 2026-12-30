//! Select for Deposit: the window collects the receipts not yet taken to the bank.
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
fn the_window_opens_on_the_first_cash_account_and_no_rows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Select for Deposit")));
    assert_eq!(
        shell.window_titles(),
        vec!["Select for Deposit".to_string()]
    );
    assert_eq!(shell.deposit_text_for_test(), "1010|0.00");
}

#[test]
fn a_receipt_taken_through_receipts_shows_on_the_ticket() {
    let mut shell = Shell::synthetic();
    // Post a receipt against the fixture customer, then open the deposit window.
    assert!(shell.open_menu_item(&item("Receipts")));
    shell.choose_cash_account_for_test("1020");
    shell.fill_settlement_for_test("SYN-C1", "RCPT-9", "12/20/26", "100.00");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    assert!(shell.open_menu_item(&item("Select for Deposit")));
    let (account, total) = shell
        .deposit_text_for_test()
        .split_once('|')
        .map(|(a, t)| (a.to_string(), t.to_string()))
        .expect("ticket");
    assert_eq!(account, "1010");
    assert_eq!(total, "0.00", "nothing is ticked until it is chosen");
    assert!(shell.deposit_rows_for_test() >= 1, "the receipt is missing");
}

#[test]
fn ticking_and_saving_records_the_ticket_and_clears_the_rows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Receipts")));
    shell.choose_cash_account_for_test("1020");
    shell.fill_settlement_for_test("SYN-C1", "RCPT-9", "12/20/26", "100.00");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    assert!(shell.open_menu_item(&item("Select for Deposit")));
    assert_eq!(shell.deposit_all_for_test(), "");
    assert_eq!(shell.deposit_rows_for_test(), 0);
    assert_eq!(shell.deposit_tickets_for_test(), 1);
}
