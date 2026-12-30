//! Receipts and Payments: the windows settle a real fixture document.
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::{MenuItem, Shell};
use figtree_core::money::Cents;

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
fn receipts_asks_which_cash_account_first_when_the_company_keeps_two() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Receipts...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Cash Account".to_string()],
        "the reference asks before the entry window opens"
    );
    shell.choose_cash_account_for_test("1020");
    assert!(shell.window_titles().contains(&"Receipts".to_string()));
}

#[test]
fn a_receipt_clears_the_fixture_invoice() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Receipts...")));
    shell.choose_cash_account_for_test("1020");
    shell.fill_settlement_for_test("SYN-C1", "RCPT-1", "12/20/26", "1,000.00");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    assert_eq!(
        shell.outstanding_for_test("INV-1"),
        "0.00",
        "the invoice should be settled"
    );
}

#[test]
fn a_payment_clears_the_fixture_bill() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.fill_settlement_for_test("SYN-V1", "CHK-1", "12/20/26", "500.00");
    assert_eq!(shell.save_settlement_for_test(), "Posted");
    assert_eq!(shell.outstanding_for_test("B-1"), "0.00");
}

#[test]
fn payment_save_button_settles_the_bill_once() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.fill_settlement_for_test("SYN-V1", "PAY-BUTTON", "12/20/26", "500.00");
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 900.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    assert_eq!(harness.state().outstanding_for_test("B-1"), "500.00");
    let before = harness.state().account_balance_for_test("1020");
    harness.get_all_by_label("Save").next().unwrap().click();
    harness.run();
    harness.step();
    harness.step();
    assert_eq!(harness.state().outstanding_for_test("B-1"), "0.00");
    assert_eq!(harness.state().journal_line_count_for_test("PAY-BUTTON"), 2);
    let before = Cents::from_str_amount(&before).unwrap();
    let after = Cents::from_str_amount(&harness.state().account_balance_for_test("1020")).unwrap();
    assert_eq!(before - after, Cents::from_cents(50_000));
}

#[test]
fn an_unknown_customer_is_refused_in_the_window() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Receipts...")));
    shell.choose_cash_account_for_test("1020");
    shell.fill_settlement_for_test("NOPE", "RCPT-9", "12/20/26", "10.00");
    let message = shell.save_settlement_for_test();
    assert!(message.contains("is not in the customer file"), "{message}");
}
