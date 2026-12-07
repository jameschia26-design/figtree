//! File > Open Company lists the company files in the working folder.
use figtree_app::Shell;

#[test]
fn the_open_company_window_opens() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Company...");
    assert_eq!(shell.window_titles(), vec!["Open Company".to_string()]);
}
