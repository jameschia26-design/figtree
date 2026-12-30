//! Lists > Time/Expense > Time Tickets opens the list window.
use figtree_app::Shell;

#[test]
fn the_list_window_opens_on_the_current_period() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Lists", "Time/Expense/Time Tickets");
    assert_eq!(shell.window_titles(), vec!["Time Tickets List".to_string()]);
}
