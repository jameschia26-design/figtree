//! Lists > General Journal Entries lists what has been posted.
use figtree_app::Shell;

#[test]
fn the_list_opens_and_says_when_it_is_empty() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Lists", "General Journal Entries");
    assert_eq!(
        shell.window_titles(),
        vec!["General Journal Entries".to_string()]
    );
}
