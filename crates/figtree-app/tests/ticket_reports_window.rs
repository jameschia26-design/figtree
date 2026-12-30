//! The Time/Expense reports print the tickets that were saved.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: "capture".into(),
    }
}

#[test]
fn a_saved_time_ticket_shows_on_the_time_ticket_register() {
    let mut shell = Shell::synthetic();
    assert_eq!(
        shell.save_ticket_for_test(
            true, "SYN-E1", "SYN-C1", "SYN-ACT", "12/7/26", "2:00", "250.00", 0
        ),
        "000001"
    );
    assert_eq!(shell.ticket_count_for_test(), 1);
    assert!(shell.open_menu_item(&item("<Standard> Time Ticket Register")));
    let text = shell.report_text_for_test("Time Ticket Register");
    assert!(text.contains("000001"), "{text}");
    assert!(text.contains("250.00"), "{text}");
}

#[test]
fn an_expense_ticket_does_not_show_on_the_time_ticket_register() {
    let mut shell = Shell::synthetic();
    shell.save_ticket_for_test(
        false, "SYN-E1", "SYN-C1", "SYN-EXP", "12/7/26", "0:00", "99.00", 0,
    );
    assert!(shell.open_menu_item(&item("<Standard> Time Ticket Register")));
    let text = shell.report_text_for_test("Time Ticket Register");
    assert!(text.contains("This report contains no data."), "{text}");
}
