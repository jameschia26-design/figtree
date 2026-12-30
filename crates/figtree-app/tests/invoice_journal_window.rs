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
    let mut shell = Shell::synthetic();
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
fn a_purchase_journal_previews_the_bill_that_save_posts() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
    shell.fill_invoice_for_test("Synthetic Vendor One", "12/18/26", "4", "125.00");
    shell.set_invoice_account_for_test("5000");
    shell.set_invoice_tax_for_test("25.00");
    shell.set_invoice_number_for_test("BILL-9");
    let before = shell.general_journal_rows().len();
    shell.press_invoice_journal_for_test();
    let text = shell.journal_behind_text_for_test();
    assert!(
        text.contains("Purchases Journal|Cash Disbursements Journal"),
        "{text}"
    );
    assert!(text.contains("BILL-9"), "{text}");
    assert!(text.contains("5000|Cost of Sales|500.00|"), "{text}");
    assert!(text.contains("2000|Accounts Payable||525.00"), "{text}");
    assert!(text.contains("2310|Sales Tax Payable|25.00|"), "{text}");
    assert!(!text.contains("1100|Accounts Receivable"), "{text}");
    assert!(!text.contains("4000|Professional Fees"), "{text}");
    assert!(text.contains("totals 525.00 525.00"), "{text}");
    assert_eq!(
        shell.general_journal_rows().len(),
        before,
        "preview wrote a journal"
    );
    let preview: Vec<String> = text
        .lines()
        .filter(|line| line.split('|').count() == 4)
        .map(str::to_string)
        .collect();

    let _ = shell.save_open_invoice_for_test();
    let shown = |cents: figtree_core::money::Cents| {
        if cents.is_zero() {
            String::new()
        } else {
            cents.display()
        }
    };
    let posted = shell.general_journal_rows();
    let saved: Vec<String> = posted[before..]
        .iter()
        .map(|row| {
            let (debit, credit) = (shown(row.debit), shown(row.credit));
            format!(
                "{}|{}|{debit}|{credit}",
                row.account_id, row.account_description
            )
        })
        .collect();
    assert_eq!(saved.len(), 3, "the bill posts once");
    assert_eq!(preview, saved);
}

#[test]
fn a_blank_purchase_journal_shows_the_blank_payable_line() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
    let before = shell.general_journal_rows().len();
    shell.press_invoice_journal_for_test();
    let text = shell.journal_behind_text_for_test();
    assert!(
        text.contains("Purchases Journal|Cash Disbursements Journal"),
        "{text}"
    );
    assert!(
        text.ends_with("\n2000|Accounts Payable||\ntotals 0.00 0.00"),
        "{text}"
    );
    assert!(!text.contains("4000|"), "{text}");
    assert!(!text.contains("1100|"), "{text}");
    assert_eq!(shell.general_journal_rows().len(), before);
}

#[test]
fn an_invalid_purchase_draft_clears_the_preview_and_says_why() {
    for (date, account, reason) in [
        ("99/99/26", "5000", "is not a valid M/D/YY date"),
        ("12/18/26", "9999", "GL Account ID [9999] does not exist"),
    ] {
        let mut shell = Shell::synthetic();
        assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
        shell.fill_invoice_for_test("Synthetic Vendor One", "12/18/26", "4", "125.00");
        shell.press_invoice_journal_for_test();
        let text = shell.journal_behind_text_for_test();
        assert!(text.contains("totals 500.00 500.00"), "{text}");
        // The journal window is still open: it must not keep the old figures.
        shell.fill_invoice_for_test("Synthetic Vendor One", date, "4", "125.00");
        shell.set_invoice_account_for_test(account);
        shell.press_invoice_journal_for_test();
        let text = shell.journal_behind_text_for_test();
        assert!(
            text.ends_with("Cash Disbursements Journal\ntotals 0.00 0.00"),
            "{text}"
        );
        assert!(
            shell.status_message().contains(reason),
            "{}",
            shell.status_message()
        );
    }
}

#[test]
fn a_purchase_draft_save_refuses_previews_no_postings_and_the_same_reason() {
    for (vendor, date, reason) in [
        ("", "12/18/26", "Vendor ID field"),
        ("Synthetic Vendor Nowhere", "12/18/26", "Vendor ID field"),
        ("Synthetic Vendor One", "", "Date field"),
    ] {
        let mut shell = Shell::synthetic();
        assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
        shell.fill_invoice_for_test("Synthetic Vendor One", "12/18/26", "4", "125.00");
        shell.press_invoice_journal_for_test();
        let text = shell.journal_behind_text_for_test();
        assert!(text.contains("totals 500.00 500.00"), "{text}");

        let before = shell.general_journal_rows().len();
        shell.fill_invoice_for_test(vendor, date, "4", "125.00");
        shell.press_invoice_journal_for_test();
        let text = shell.journal_behind_text_for_test();
        assert!(
            text.ends_with("Cash Disbursements Journal\ntotals 0.00 0.00"),
            "{text}"
        );
        let previewed = shell.status_message().to_string();
        assert!(previewed.contains(reason), "{previewed}");

        let _ = shell.save_open_invoice_for_test();
        assert_eq!(shell.invoice_error_for_test(), Some(previewed));
        assert_eq!(shell.general_journal_rows().len(), before);
    }
}

#[test]
fn the_note_button_opens_the_note_window_as_captured() {
    let mut shell = Shell::synthetic();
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
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_event_for_test();
    let (kind, _date) = shell.event_window_for_test().expect("event window");
    assert_eq!(kind, "Customer/Prospect");

    let mut purchase = Shell::synthetic();
    assert!(purchase.open_menu_item(&item("Purchases/Receive Inventory...")));
    purchase.press_invoice_event_for_test();
    let (kind, _date) = purchase.event_window_for_test().expect("event window");
    assert_eq!(kind, "Vendor");
}

#[test]
fn the_note_button_carries_the_window_s_own_tabs() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_note_for_test();
    assert!(shell.note_window_text_for_test().contains("Customer Note"));

    let mut purchase = Shell::synthetic();
    assert!(purchase.open_menu_item(&item("Purchases/Receive Inventory...")));
    purchase.press_invoice_note_for_test();
    let text = purchase.note_window_text_for_test();
    assert!(text.contains("Vendor Note"));
    assert!(!text.contains("Statement Note"));
}

#[test]
fn a_purchase_recur_with_no_vendor_refuses_in_the_captured_words() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
    shell.press_invoice_recur_for_test();
    let text = shell.notice_text_for_test("Invalid ID");
    assert!(text.contains("The Vendor ID [] does not exist."), "{text}");
    assert!(
        text.contains("Select Set Up to create this vendor record."),
        "{text}"
    );
    assert_eq!(
        shell.notice_buttons_for_test(),
        ["Set Up", "Cancel", "Help"]
    );
}

#[test]
fn a_sales_recur_opens_the_payments_window() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_recur_for_test();
    assert!(shell
        .recurring_sentence_for_test()
        .starts_with("This transaction will recur on the "));
}

#[test]
fn the_serial_button_refuses_without_a_serialized_line() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
    shell.press_invoice_serial_for_test();
    let text = shell.notice_text_for_test("Figtree Accounting");
    assert_eq!(
        text,
        "Please select a line that contains a Serialized Stock or Serialized Assembly item before selecting the Serial Number button."
    );
    assert_eq!(shell.notice_buttons_for_test(), ["OK", "Help"]);
}

#[test]
fn the_row_menu_adds_and_removes_lines() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    let before = shell.invoice_row_count_for_test();
    shell.press_invoice_row_add_for_test();
    assert_eq!(shell.invoice_row_count_for_test(), before + 1);
    shell.press_invoice_row_remove_for_test();
    assert_eq!(shell.invoice_row_count_for_test(), before);
}

#[test]
fn customize_purchase_layout_opens_the_templates_and_saves_its_columns() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
    shell.press_invoice_customize_layout_for_test();
    shell.press_purchase_template_save_for_test();
    let saved = shell.purchase_layout_for_test();
    assert!(saved.contains("GL Account*"), "{saved}");
    assert!(saved.contains("Unit Price"), "{saved}");
}

#[test]
fn the_purchase_reports_menu_names_the_captured_reports() {
    assert_eq!(
        figtree_app::invoice::PURCHASE_REPORTS,
        [
            "Buyer Report",
            "Inventory Stock Status Report",
            "Items Purchased from Vendors",
            "Job Ledger",
            "Vendor Ledgers",
            "Vendor Transaction History"
        ]
    );
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Purchases/Receive Inventory...")));
    shell.press_invoice_report_for_test("Vendor Ledgers");
    assert!(!shell.report_text_for_test("Vendor Ledgers").is_empty());
}

#[test]
fn customize_invoice_layout_saves_the_entry_screen_columns() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_customize_layout_for_test();
    shell.press_purchase_template_save_for_test();
    let saved = shell.invoice_layout_for_test();
    assert!(saved.contains("Description*"), "{saved}");
    assert!(saved.contains("Unit Price"), "{saved}");
}

#[test]
fn the_sales_reports_menu_names_the_captured_reports() {
    assert_eq!(
        figtree_app::invoice::SALES_REPORTS,
        [
            "Customer Transaction History",
            "Customer Ledgers",
            "Items Sold to Customers",
            "Job Ledger",
            "Serial Number History Report",
            "Unbilled Job Expense"
        ]
    );
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_report_for_test("Customer Ledgers");
    assert!(!shell.report_text_for_test("Customer Ledgers").is_empty());
}

#[test]
fn print_and_email_refuse_an_unknown_customer_in_the_captured_words() {
    for via_email in [false, true] {
        let mut shell = Shell::synthetic();
        assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
        shell.press_invoice_print_for_test(via_email);
        let text = shell.notice_text_for_test("Invalid ID");
        assert_eq!(
            text,
            "The Customer ID [] does not exist.\n\nSelect Set Up to create this customer record."
        );
        assert_eq!(
            shell.notice_buttons_for_test(),
            ["Set Up", "Cancel", "Help"]
        );
    }
}

#[test]
fn broadcast_refuses_an_invoice_with_no_lines() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_invoice_broadcast_for_test();
    assert_eq!(
        shell.notice_text_for_test("Figtree Accounting"),
        "You must first enter line item information in order to broadcast an invoice."
    );
    assert_eq!(shell.notice_buttons_for_test(), ["OK"]);
}

#[test]
fn the_terms_lookup_opens_terms_information() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.press_terms_lookup_for_test();
    assert_eq!(shell.terms_info_text_for_test(), "|0.00||");
}

#[test]
fn printing_for_a_known_customer_opens_the_invoice_forms() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales/Invoicing...")));
    shell.fill_invoice_for_test("Synthetic Customer One", "12/6/26", "1", "1,000.00");
    shell.press_invoice_print_for_test(false);
    let text = shell.print_form_text_for_test();
    assert!(text.contains("Print Forms: Invoices"), "{text}");
    assert!(text.contains("101"), "{text}");
    assert!(text.contains("Invoice"), "{text}");
}
