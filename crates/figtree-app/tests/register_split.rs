//! The Split Transaction window spreads one register entry over several
//! accounts (capture p-545).
use figtree_app::Shell;

#[test]
fn a_split_posts_one_entry_with_a_line_for_each_account() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Account Register...");
    let message = shell.split_register_for_test(
        "SPL-1",
        "300.00",
        true,
        &[("6100", "Rent", "200.00"), ("6300", "Utilities", "100.00")],
    );
    assert_eq!(message, "");
    let text = shell.register_text_for_test();
    assert!(text.contains("SPL-1"), "{text}");
    assert!(text.contains("Split"), "{text}");
    assert!(text.contains("300.00"), "{text}");
    assert_eq!(shell.journal_line_count_for_test("SPL-1"), 3);
}

#[test]
fn a_split_that_does_not_add_up_leaves_the_register_unchanged() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Account Register...");
    let message =
        shell.split_register_for_test("SPL-2", "300.00", true, &[("6100", "Rent", "200.00")]);
    assert_eq!(
        message,
        "The split amounts must add up to the transaction amount."
    );
    assert_eq!(shell.journal_line_count_for_test("SPL-2"), 0);
}

#[test]
fn a_split_line_with_no_account_asks_for_one() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Account Register...");
    let message = shell.split_register_for_test("SPL-3", "10.00", true, &[("", "Rent", "10.00")]);
    assert_eq!(message, "You must enter a GL account.");
}
