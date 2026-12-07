//! Open Archived Company (capture p-365).
use figtree_app::{open_archive, Shell};

#[test]
fn the_archive_picker_asks_before_it_closes_the_company() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Archived Company...");
    let titles = shell.window_titles();
    assert!(
        titles.iter().any(|title| title == "Figtree Accounting"),
        "{titles:?}"
    );
    assert!(
        shell.company_open,
        "the company stays open until OK is pressed"
    );
    shell.press_notice_ok_for_test();
    assert!(
        !shell.company_open,
        "OK closes the company; windows now {:?}",
        shell.window_titles()
    );
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title == open_archive::TITLE),
        "{:?}",
        shell.window_titles()
    );
}

#[test]
fn an_empty_archive_list_says_so() {
    let window = open_archive::OpenArchive::default();
    assert_eq!(window.empty_message(), Some(open_archive::EMPTY));
    assert_eq!(open_archive::COLUMNS.len(), 3);
}
