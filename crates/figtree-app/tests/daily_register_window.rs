//! Reports & Forms > Daily Register.
use figtree_app::Shell;

#[test]
fn the_register_opens_with_all_fifteen_rows() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("Reports & Forms", "Daily Register...");
    assert_eq!(shell.window_titles(), vec!["Daily Register".to_string()]);
    let rows = shell.daily_rows_for_test();
    assert_eq!(rows.len(), 15);
    assert_eq!(rows[0], "Quotes");
    assert_eq!(rows[14], "Job Register");
    // The fixture company posts today, so the day total stays at zero.
    let (day, period) = shell.daily_register_for_test();
    assert_eq!(day, 0);
    assert!(period > 0, "period total {period}");
}
