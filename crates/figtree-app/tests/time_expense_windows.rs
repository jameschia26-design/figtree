//! Tasks > Time/Expense opens the three captured windows.
use figtree_app::Shell;

#[test]
fn the_three_windows_open_with_their_captured_titles() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Time/Expense/Time Tickets...");
    shell.open_screen_with_menu("Tasks", "Time/Expense/Expense Tickets...");
    shell.open_screen_with_menu("Tasks", "Time/Expense/Weekly Timesheet...");
    assert_eq!(
        shell.window_titles(),
        vec![
            "Time Tickets".to_string(),
            "Expense Tickets".to_string(),
            "Time Ticket Weekly Timesheet".to_string()
        ]
    );
}
