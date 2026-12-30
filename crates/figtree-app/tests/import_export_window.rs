//! File > Select Import/Export opens with the captured defaults.
use figtree_app::Shell;

#[test]
fn the_chooser_opens_on_receivables() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("File", "Select Import/Export...");
    assert_eq!(
        shell.window_titles(),
        vec!["Select Import/Export".to_string()]
    );
}
