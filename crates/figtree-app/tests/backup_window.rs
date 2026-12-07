//! File > Back Up opens the reference's backup window.
use figtree_app::Shell;

#[test]
fn the_backup_window_opens_with_the_captured_defaults() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Back Up...");
    assert_eq!(shell.window_titles(), vec!["Back Up Company".to_string()]);
}
