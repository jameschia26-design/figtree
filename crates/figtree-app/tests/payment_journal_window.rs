//! A Payments window's Journal opens Accounting Behind the Screens (p-624).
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
fn the_payment_journal_has_one_tab_and_the_check_number_label() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.press_settlement_journal_for_test();
    let text = shell.journal_behind_text_for_test();
    assert!(text.contains("Accounting Behind the Screens"), "{text}");
    assert!(text.contains("Check Number:"), "{text}");
    assert!(text.contains("Cash Disbursements Journal"), "{text}");
    // Nothing typed: the cash account row stands alone with no amounts, as the
    // capture shows.
    assert!(text.contains("Check Amount"), "{text}");
    assert!(text.contains("totals 0.00 0.00"), "{text}");
}

#[test]
fn the_payments_recur_opens_create_recurring_payments() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.press_settlement_recur_for_test();
    assert!(shell
        .recurring_sentence_for_test()
        .starts_with("This transaction will recur on the "));
}
