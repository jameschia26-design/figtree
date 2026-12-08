//! Sales/Invoicing's Journal opens Accounting Behind the Screens (p-589).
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
fn the_invoice_journal_shows_the_postings_with_account_names() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.fill_invoice_for_test("Synthetic Customer One", "12/6/26", "1", "1,000.00");
    shell.set_invoice_number_for_test("INV-9");
    shell.press_invoice_journal_for_test();
    let text = shell.journal_behind_text_for_test();
    assert!(text.contains("Accounting Behind the Screens"), "{text}");
    assert!(text.contains("INV-9"), "{text}");
    assert!(
        text.contains("1100|Accounts Receivable|1,000.00|"),
        "{text}"
    );
    assert!(text.contains("totals 1,000.00 1,000.00"), "{text}");
}

#[test]
fn the_note_button_opens_the_note_window_as_captured() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_note_for_test();
    let text = shell.note_window_text_for_test();
    assert!(text.contains("Note"), "{text}");
    assert!(
        text.contains("Use Ctrl+Enter to move to the next line of the note."),
        "{text}"
    );
    assert!(text.contains("Customer Note"), "{text}");
    assert!(text.contains("Before Line Items"), "{text}");
}

#[test]
fn the_event_button_opens_create_event_on_the_right_type() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_event_for_test();
    let (kind, _date) = shell.event_window_for_test().expect("event window");
    assert_eq!(kind, "Customer/Prospect");

    let mut purchase = Shell::default();
    assert!(purchase.open_menu_item(&item("Purchases/Receive Inventory...")));
    purchase.press_invoice_event_for_test();
    let (kind, _date) = purchase.event_window_for_test().expect("event window");
    assert_eq!(kind, "Vendor");
}

#[test]
fn the_note_button_carries_the_window_s_own_tabs() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_note_for_test();
    assert!(shell.note_window_text_for_test().contains("Customer Note"));

    let mut purchase = Shell::default();
    assert!(purchase.open_menu_item(&item("Purchases/Receive Inventory...")));
    purchase.press_invoice_note_for_test();
    let text = purchase.note_window_text_for_test();
    assert!(text.contains("Vendor Note"));
    assert!(!text.contains("Statement Note"));
}
