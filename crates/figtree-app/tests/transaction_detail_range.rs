//! Transaction Detail Report (capture p-431): the heading and the rows cover
//! the same range, chosen in the report's options.
//!
//! The system date is one setting for the whole process, so these tests take
//! turns and clear it when they finish.
use figtree_app::Shell;
use std::sync::{Mutex, MutexGuard};

const REPORT: &str = "Transaction Detail Report";
const OPTIONS: &str = "Modify Report - Transaction Detail Report";
const EMPTY: &str = "This report contains no data.";

static SYSTEM_DATE: Mutex<()> = Mutex::new(());

struct Turn(#[allow(dead_code)] MutexGuard<'static, ()>);

impl Drop for Turn {
    fn drop(&mut self) {
        figtree_core::arap::set_system_date(None);
    }
}

fn take_turn() -> Turn {
    Turn(
        SYSTEM_DATE
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
    )
}

fn set_date(shell: &mut Shell, date: &str) {
    shell.open_screen_with_menu("Options", "Change System Date...");
    assert_eq!(shell.set_system_date_for_test(date), "");
}

fn select(shell: &mut Shell) {
    shell.open_report_selector(Some("General Ledger"));
    shell.select_report_for_test("General Ledger", REPORT);
}

fn display(shell: &mut Shell) -> String {
    select(shell);
    assert_eq!(
        shell.display_selected_report_for_test(),
        format!("Displaying {REPORT}")
    );
    shell.report_text_for_test(REPORT)
}

fn options_open(shell: &Shell) -> bool {
    shell.window_titles().iter().any(|title| title == OPTIONS)
}

/// The date of every transaction the report lists.
fn dates(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.contains("General Journal"))
        .filter_map(|line| line.split_whitespace().next())
        .collect()
}

fn chosen(from: &str, to: &str) -> (String, String, String) {
    ("Specific Period".into(), from.into(), to.into())
}

#[test]
fn the_report_covers_the_system_date_until_a_range_is_saved() {
    let _turn = take_turn();
    let mut shell = Shell::synthetic();
    set_date(&mut shell, "12/7/2026");
    let text = display(&mut shell);
    assert!(
        text.contains("For the Period From Dec 7, 2026 to Dec 7, 2026"),
        "{text}"
    );
    assert!(text.contains(EMPTY), "{text}");
    assert!(dates(&text).is_empty(), "{text}");

    set_date(&mut shell, "12/10/2026");
    let text = display(&mut shell);
    assert!(
        text.contains("For the Period From Dec 10, 2026 to Dec 10, 2026"),
        "{text}"
    );
    assert_eq!(dates(&text), ["12/10/26"], "{text}");
    assert!(text.contains("GJ2"), "{text}");
}

#[test]
fn a_saved_range_drives_the_heading_the_rows_and_the_export() {
    let _turn = take_turn();
    let mut shell = Shell::synthetic();
    set_date(&mut shell, "12/7/2026");
    display(&mut shell);

    select(&mut shell);
    shell.press_selector_options_for_test();
    assert!(options_open(&shell), "{:?}", shell.window_titles());
    assert_eq!(
        shell.modify_dates_for_test(),
        chosen("Dec 7, 2026", "Dec 7, 2026")
    );
    // Both ends hold a transaction; the 5th and the 15th lie outside.
    shell.set_modify_range_for_test("12/6/26", "Dec 12, 2026");
    shell.press_modify_options_ok_for_test();
    assert!(!options_open(&shell));

    // The report already on screen follows, without a new Display.
    let text = shell.report_text_for_test(REPORT);
    assert!(
        text.contains("For the Period From Dec 6, 2026 to Dec 12, 2026"),
        "{text}"
    );
    assert_eq!(dates(&text), ["12/6/26", "12/10/26", "12/12/26"], "{text}");

    let csv = shell.export_report(REPORT, "Excel").expect("CSV export");
    let exported = std::fs::read_to_string(&csv).expect("read CSV");
    std::fs::remove_file(csv).expect("remove CSV");
    assert_eq!(exported, figtree_reports::output::to_csv(&lines(&text)));

    // The saved range outranks a later system date.
    set_date(&mut shell, "12/15/2026");
    assert_eq!(display(&mut shell), text);
}

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

#[test]
fn refused_dates_and_cancel_keep_the_last_saved_range() {
    let _turn = take_turn();
    let mut shell = Shell::synthetic();
    set_date(&mut shell, "12/7/2026");
    display(&mut shell);
    shell.press_report_options_for_test(REPORT);
    shell.set_modify_range_for_test("Dec 10, 2026", "Dec 15, 2026");
    shell.press_modify_options_ok_for_test();
    let saved = shell.report_text_for_test(REPORT);
    assert_eq!(
        dates(&saved),
        ["12/10/26", "12/12/26", "12/15/26"],
        "{saved}"
    );

    shell.press_report_options_for_test(REPORT);
    for (from, to, refusal) in [
        ("not a date", "12/15/26", "Invalid date"),
        ("12/1/26", "2/30/27", "Invalid date"),
        ("", "", "Invalid date"),
        (
            "12/15/26",
            "12/10/26",
            "The From date must not be after the To date.",
        ),
    ] {
        shell.set_modify_range_for_test(from, to);
        shell.press_modify_options_ok_for_test();
        assert_eq!(shell.modify_message_for_test(), refusal, "{from} to {to}");
        assert!(options_open(&shell));
        assert_eq!(shell.report_text_for_test(REPORT), saved);
    }

    // Dates that could be used are still dropped by Cancel.
    shell.set_modify_range_for_test("12/1/26", "12/31/26");
    shell.press_modify_options_cancel_for_test();
    assert!(!options_open(&shell));
    assert_eq!(shell.report_text_for_test(REPORT), saved);
    assert_eq!(display(&mut shell), saved);
    shell.press_report_options_for_test(REPORT);
    assert_eq!(
        shell.modify_dates_for_test(),
        chosen("Dec 10, 2026", "Dec 15, 2026")
    );

    // A named choice fills in the range it stands for.
    shell.choose_modify_dates_for_test("This Period");
    shell.press_modify_options_ok_for_test();
    let text = shell.report_text_for_test(REPORT);
    assert!(
        text.contains("For the Period From Dec 1, 2026 to Dec 31, 2026"),
        "{text}"
    );
    assert_eq!(
        dates(&text),
        ["12/5/26", "12/6/26", "12/10/26", "12/12/26", "12/15/26"],
        "{text}"
    );
}
