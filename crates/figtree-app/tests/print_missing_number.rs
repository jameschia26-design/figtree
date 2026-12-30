//! Print Forms refuses to print without a first check number (p-631).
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
fn printing_without_a_check_number_asks_for_one_and_opens_no_job() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    shell.set_write_check_for_test("SYN-V1", "100.00", "5000");
    shell.press_write_check_print_for_test();
    shell.press_print_form_print_for_test();
    assert_eq!(
        shell.notice_text_for_test("Missing Information"),
        "First check number is required."
    );
    assert_eq!(shell.notice_buttons_for_test(), ["OK"]);
    assert!(!shell.print_job_open_for_test());
}
