//! Options > Define Internet Connection opens the reference's setup window.
use figtree_app::Shell;

#[test]
fn the_setup_window_opens_on_not_connected() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Options", "Define Internet Connection...");
    assert_eq!(
        shell.window_titles(),
        vec!["Internet Connection Setup".to_string()]
    );
}
