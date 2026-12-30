//! Write Checks' List opens the Write Checks List (capture p-582).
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
fn a_written_check_appears_on_its_list() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(
        shell.save_check_for_test("1001", "Synthetic Vendor One", "5000", "500.00"),
        ""
    );
    shell.press_write_check_list_for_test();
    let text = shell.list_window_text_for_test("Write Checks List");
    assert!(text.contains("Checks Listed: 1"), "{text}");
    assert!(text.contains("1001"), "{text}");
    assert!(text.contains("$500.00"), "{text}");
    assert!(text.contains("12/"), "{text}");
}

#[test]
fn the_journal_button_shows_the_posted_lines() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(
        shell.save_check_for_test("1001", "Synthetic Vendor One", "5000", "500.00"),
        ""
    );
    assert!(shell.open_menu_item(&item("Write Checks...")));
    shell.set_write_check_for_test("Synthetic Vendor One", "500.00", "5000");
    shell.press_write_check_journal_for_test();
    let text = shell.journal_behind_text_for_test();
    assert!(text.contains("Accounting Behind the Screens"), "{text}");
    assert!(text.contains("5000|Cost of Sales|500.00|"), "{text}");
    assert!(
        text.contains("|Cash on Hand||500.00") || text.contains("|Checking Account||500.00"),
        "{text}"
    );
    assert!(text.contains("totals 500.00 500.00"), "{text}");
}

#[test]
fn the_recur_button_asks_how_often_in_the_captured_words() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    shell.press_write_check_recur_for_test();
    assert!(shell
        .window_titles()
        .iter()
        .any(|t| t == "Create Recurring Payments"));
    let day = figtree_core::arap::Date::today().day;
    let suffix = match day {
        1 | 21 | 31 => "st",
        2 | 22 => "nd",
        3 | 23 => "rd",
        _ => "th",
    };
    assert_eq!(
        shell.recurring_sentence_for_test(),
        format!("This transaction will recur on the {day}{suffix} every month.")
    );
}
