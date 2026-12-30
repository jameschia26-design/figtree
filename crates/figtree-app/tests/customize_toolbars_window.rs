//! Options > Customize Toolbar opens the window, and the list order is the
//! order the buttons move it into.

use figtree_app::Shell;

#[test]
fn the_leaf_opens_the_window() {
    let mut shell = Shell::synthetic();
    shell.open_screen_for_test("Customize Toolbar");
    assert!(
        shell.has_window_for_test("Customize Toolbars"),
        "titles: {:?}",
        shell.window_titles()
    );
}

#[test]
fn move_up_reorders_and_stops_at_the_front() {
    use figtree_app::customize_toolbars::CustomizeToolbars;
    let mut form = CustomizeToolbars::new(&["W"], &["Close", "New", "Save"], &[]);
    form.command_index = 2;
    assert!(form.move_up());
    assert_eq!(form.commands, vec!["Close", "Save", "New"]);
    form.move_up();
    assert!(!form.move_up(), "the first command cannot move up");
    assert_eq!(form.commands, vec!["Save", "Close", "New"]);
}
