//! File > Open Company lists the company files in the working folder.
use figtree_app::Shell;

#[test]
fn the_open_company_window_opens() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Company...");
    assert_eq!(shell.window_titles(), vec!["Open Company".to_string()]);
}

#[test]
fn opening_another_company_asks_whether_to_keep_this_one() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Company...");
    let text = shell.notice_for_test().unwrap_or_default();
    assert!(
        text.starts_with("Do you want to keep ") && text.ends_with(" open?"),
        "{text}"
    );
    shell.answer_notice_no_for_test();
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title == "Open Company"),
        "{:?}",
        shell.window_titles()
    );
}
