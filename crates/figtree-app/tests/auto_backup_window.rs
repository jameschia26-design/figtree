//! File > Automatic Backup opens the reference's settings window.
use figtree_app::Shell;

#[test]
fn the_window_opens_with_the_captured_defaults() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("File", "Automatic Backup...");
    assert_eq!(
        shell.window_titles(),
        vec!["Figtree Automatic Backup".to_string()]
    );
}
