//! Write Checks' Print opens the reference's Print Forms window (p-575), and a
//! print with no printer answers in its words (p-578).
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
fn the_print_button_opens_print_forms_with_the_captured_defaults() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_write_check_for_test("SYN-V1", "500.00", "5000");
    shell.press_write_check_print_for_test();
    let text = shell.print_form_text_for_test();
    assert!(text.contains("Print Forms: Disbursement Checks"), "{text}");
    assert!(text.contains("OCR Multi-PurP AP Continuous"), "{text}");
    assert!(text.contains("<Do Not Replace>"), "{text}");
    assert!(text.contains("Figtree E-mail Writer v2"), "{text}");
}

#[test]
fn printing_with_no_printer_answers_in_the_captured_words() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    shell.choose_cash_account_for_test("1020");
    shell.press_write_check_print_for_test();
    shell.set_print_first_check_number_for_test("1021");
    shell.press_print_form_print_for_test();
    assert!(shell.print_job_open_for_test());
    shell.cancel_print_job_for_test();
    assert!(!shell.print_job_open_for_test());
    let text = shell.print_form_text_for_test();
    assert!(
        text.contains("Form printing canceled because of printer error."),
        "{text}"
    );
}

#[test]
fn the_payments_print_button_opens_the_same_window() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Payments...")));
    shell.choose_cash_account_for_test("1020");
    shell.set_settlement_party_for_test("SYN-V1");
    shell.set_settlement_amount_for_test("500.00");
    shell.set_settlement_check_number_for_test("1042");
    shell.press_payment_print_for_test();
    let text = shell.print_form_text_for_test();
    assert!(text.contains("Print Forms: Disbursement Checks"), "{text}");
    assert!(text.contains("1042"), "{text}");
}
