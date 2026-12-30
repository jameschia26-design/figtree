//! Daily Register (capture p-371).
//!
//! The system date is one setting for the whole process, so these tests take
//! turns.
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;
use std::sync::{Mutex, MutexGuard};

static SYSTEM_DATE: Mutex<()> = Mutex::new(());

fn take_turn() -> MutexGuard<'static, ()> {
    SYSTEM_DATE
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

fn set_date(shell: &mut Shell, date: &str) {
    shell.open_screen_with_menu("Options", "Change System Date...");
    assert_eq!(shell.set_system_date_for_test(date), "");
}

/// Opens a fresh Daily Register and reads its foot row: the day's count and
/// cents, then the period's.
fn totals(shell: &mut Shell) -> (usize, i64, usize, i64) {
    for index in 0..shell.window_count() {
        shell.close_window_for_test(index);
    }
    shell.open_screen_with_menu("Reports & Forms", "Daily Register...");
    let total = &shell.daily_register_for_test().expect("open window").total;
    (
        total.day_count,
        total.day_amount.cents(),
        total.period_count,
        total.period_amount.cents(),
    )
}

#[test]
fn the_daily_register_opens_with_the_captured_rows() {
    let _turn = take_turn();
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Reports & Forms", "Daily Register...");
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title == "Daily Register"),
        "{:?}",
        shell.window_titles()
    );
    let register = shell.daily_register_for_test().expect("open window");
    let kinds: Vec<&str> = register.rows.iter().map(|row| row.kind).collect();
    assert_eq!(kinds, figtree_reports::daily::TYPES);
}

#[test]
fn both_labels_open_the_same_one_window() {
    let _turn = take_turn();
    let mut shell = Shell::synthetic();
    shell.open_screen_for_test("Daily Register");
    shell.open_screen_for_test("Daily Register...");
    shell.open_screen_with_menu("Reports & Forms", "Daily Register...");
    assert_eq!(shell.window_count(), 1);
    assert!(shell.daily_register_for_test().is_some());
}

#[test]
fn the_day_follows_the_system_date_and_the_period_follows_the_company() {
    let _turn = take_turn();
    let mut shell = Shell::synthetic();

    // The fixture posts five December transactions, one of them on the 10th.
    set_date(&mut shell, "12/10/2026");
    assert_eq!(totals(&mut shell), (1, 125_000, 5, 975_000));
    let register = shell.daily_register_for_test().expect("open window");
    // Only GJ2 falls on the 10th. The period's split by row is not checked: the
    // invoice and the bill post under random references, which pick their row.
    let journals = register.row("Journal Entries").expect("row");
    assert_eq!(journals.day_count, 1);
    assert_eq!(journals.day_amount.cents(), 125_000);

    // A date in another month moves the day and leaves the open period alone.
    set_date(&mut shell, "2/15/2027");
    assert_eq!(totals(&mut shell), (0, 0, 5, 975_000));

    // Another open period moves the period and leaves the day alone.
    set_date(&mut shell, "12/10/2026");
    shell.open_screen_for_test("Change Accounting Period");
    assert_eq!(shell.change_period_for_test(2026, 11), "");
    assert_eq!(totals(&mut shell), (1, 125_000, 0, 0));

    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    assert!(harness
        .query_by_label("Thursday, December 10, 2026")
        .is_some());
}
