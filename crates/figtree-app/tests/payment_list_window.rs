//! Payments > Save stores the payment row, Payments > List shows it (p-559).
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
fn a_saved_payment_appears_on_the_payment_list() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-V1");
    shell.set_settlement_amount_for_test("500.00");
    shell.set_settlement_check_number_for_test("1042");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    shell.press_payment_list_for_test();
    let text = shell.list_window_text_for_test("Payment List");
    assert!(text.contains("Payments Listed: 1"), "{text}");
    assert!(text.contains("SYN-V1"), "{text}");
    assert!(text.contains("1042"), "{text}");
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn equal_same_day_payments_and_a_written_check_each_keep_their_details() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(
        shell.save_check_for_test("1001", "Synthetic Vendor One", "5000", "100.00"),
        ""
    );
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    for (number, memo) in [("1042", "First"), ("1043", "Second")] {
        shell.set_settlement_party_for_test("SYN-V1");
        shell.set_settlement_amount_for_test("100.00");
        shell.set_settlement_check_number_for_test(number);
        shell.set_settlement_memo_for_test(memo);
        assert_eq!(shell.save_settlement_for_test(), "Posted");
    }
    let mut rows: Vec<(String, String, String)> = shell
        .payments_for_test()
        .into_iter()
        .map(|row| (row.kind, row.number, row.memo))
        .collect();
    rows.sort();
    let row = |kind: &str, number: &str, memo: &str| {
        (kind.to_string(), number.to_string(), memo.to_string())
    };
    assert_eq!(
        rows,
        [
            row("check", "1001", ""),
            row("payment", "1042", "First"),
            row("payment", "1043", "Second"),
        ]
    );
    assert_eq!(shell.outstanding_for_test("B-1"), "300.00");

    shell.press_payment_list_for_test();
    let text = shell.list_window_text_for_test("Payment List");
    assert!(text.contains("Payments Listed: 2"), "{text}");
    assert!(text.contains("1042") && text.contains("1043"), "{text}");
    shell.press_write_check_list_for_test();
    let text = shell.list_window_text_for_test("Write Checks List");
    assert!(text.contains("Checks Listed: 1"), "{text}");
    assert!(text.contains("1001"), "{text}");
}

#[test]
fn a_receipt_is_not_a_payment_on_this_list() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Receipts...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-C1");
    shell.set_settlement_amount_for_test("250.00");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    shell.press_payment_list_for_test();
    let text = shell.list_window_text_for_test("Payment List");
    assert!(text.contains("Payments Listed: 0"), "{text}");
}
