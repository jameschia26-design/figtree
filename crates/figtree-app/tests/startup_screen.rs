//! File > Close Company puts the shell back on its startup screen.
use figtree_app::Shell;

#[test]
fn closing_the_company_returns_to_the_startup_words() {
    let mut shell = Shell::default();
    assert!(shell.company_open);
    shell.open_screen_with_menu("File", "Close Company");
    assert!(!shell.company_open);
    assert!(shell.window_titles().is_empty());
}

#[test]
fn open_previous_company_says_when_there_is_none() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Previous Company");
    assert_eq!(
        shell.status_message(),
        "There is no previous company to open."
    );
}
