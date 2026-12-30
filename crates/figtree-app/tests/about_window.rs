//! Help > About opens the rebranded About window.
use figtree_app::Shell;

#[test]
fn about_opens_rebranded() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Help", "About Peachtree Accounting");
    assert_eq!(
        shell.window_titles(),
        vec!["About Figtree Accounting".to_string()]
    );
}
