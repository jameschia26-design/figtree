//! Closing a typed payment asks first, in the reference's words (p-570).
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
fn closing_a_typed_payment_asks_before_it_is_dropped() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-V1");
    shell.set_settlement_amount_for_test("500.00");
    shell.press_settlement_close_for_test();
    assert_eq!(
        shell.notice_text_for_test("Figtree Accounting"),
        "The transaction edited has been changed. Do you want to save it?"
    );
    shell.answer_notice_no_for_test();
    assert!(!shell.settlement_open_for_test());
    assert_eq!(shell.outstanding_for_test("B-1"), "500.00");
}

#[test]
fn answering_yes_on_the_prompt_posts_the_payment() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-V1");
    shell.set_settlement_amount_for_test("500.00");
    shell.press_settlement_close_for_test();
    shell.answer_notice_yes_for_test();
    assert_eq!(shell.outstanding_for_test("B-1"), "0.00");
}

#[test]
fn closing_an_untouched_payment_asks_nothing() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.press_settlement_close_for_test();
    assert!(!shell.settlement_open_for_test());
    assert_eq!(shell.notice_for_test(), None);
}

#[test]
fn cancel_on_the_prompt_returns_to_the_payment() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-V1");
    shell.set_settlement_amount_for_test("500.00");
    shell.press_settlement_close_for_test();
    shell.answer_notice_cancel_for_test();
    assert!(shell.settlement_open_for_test());
    assert_eq!(shell.outstanding_for_test("B-1"), "500.00");
}

#[test]
fn the_prompt_carries_yes_no_and_cancel_with_no_tick() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-V1");
    shell.press_settlement_close_for_test();
    assert_eq!(shell.notice_buttons_for_test(), ["Yes", "No", "Cancel"]);
    assert!(!shell.notice_has_tick_for_test());
}
