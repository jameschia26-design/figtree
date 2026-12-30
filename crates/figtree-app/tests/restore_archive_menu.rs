//! File > Restore Archive is the reference's backup picker (capture p-366).
use figtree_app::Shell;

#[test]
fn restore_archive_opens_the_backup_picker() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("File", "Restore Archive");
    assert!(
        shell.window_titles().iter().any(|title| title == "Restore"),
        "{:?}",
        shell.window_titles()
    );
}
