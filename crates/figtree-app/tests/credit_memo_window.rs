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
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Credit Memos")));
    assert_eq!(shell.window_titles(), vec!["Credit Memos".to_string()]);
}

fn amount(text: &str) -> figtree_core::money::Cents {
    figtree_core::money::Cents::from_str_amount(text).expect("amount")
}

#[test]
fn a_saved_credit_memo_credits_the_customer_and_closes_the_window() {
    let mut shell = Shell::synthetic();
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
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Credit Memos")));
    assert_eq!(
        shell.save_credit_memo_for_test("NOBODY", "CM-2", "1", "10.00"),
        "You must enter a value in the Customer ID field before continuing."
    );
}

#[test]
fn unknown_terms_block_both_credits_until_they_are_typed_on_the_record() {
    for (vendor, menu) in [(false, "Credit Memos"), (true, "Vendor Credit Memos")] {
        let mut shell = Shell::synthetic();
        shell.set_item_last_cost_for_test("WIDGET", "40.00");
        shell.add_party_for_test("Restored Party", vendor, false, 0, 0, 0);
        assert!(shell.open_menu_item(&item(menu)));
        let before = shell.record_counts_for_test();
        let message = shell.save_credit_memo_for_test("Restored Party", "CM-9", "2", "250.00");
        assert!(message.contains("payment terms"), "{message}");
        assert_eq!(shell.record_counts_for_test(), before);

        assert!(shell.open_party_form_by_name_for_test("Restored Party", vendor));
        shell.set_party_form_field_for_test("Net days:", "0");
        shell.save_party_form_for_test();
        let message = shell.save_credit_memo_for_test("Restored Party", "CM-9", "2", "250.00");
        assert_eq!(message, "");
        let posted = shell.document_for_test("CM-9").expect("posted credit");
        assert_eq!(posted.document.amount, amount("-500.00"));
        assert_eq!(posted.document.due_date, posted.document.date);
        let lines = shell.document_lines_for_test(posted.document.id);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].amount, amount("-500.00"));
        assert_eq!(lines[0].cost, amount("-80.00"));
    }
}

#[test]
fn a_vendor_credit_memo_reduces_what_we_owe_that_vendor() {
    let mut shell = Shell::synthetic();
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
