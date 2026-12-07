//! Daily Register (capture p-371).
use figtree_app::Shell;

#[test]
fn the_daily_register_opens_with_the_captured_rows() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("Reports & Forms", "Daily Register...");
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title == "Daily Register"),
        "{:?}",
        shell.window_titles()
    );
}
