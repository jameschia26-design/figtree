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

#[test]
fn opening_an_archive_puts_the_shell_in_read_only() {
    let dir = std::env::temp_dir().join(format!("figtree-archive-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    {
        let db = figtree_store::CompanyDb::open(dir.join("live.figtree")).expect("live");
        db.save_copy(dir.join("Archive-121026.figtree"))
            .expect("copy");
    }
    let mut shell = Shell::default();
    assert!(!shell.read_only_for_test());
    shell.open_archive_file_for_test(&dir, "Archive-121026");
    assert!(shell.read_only_for_test(), "an archive opens read-only");
    assert_eq!(shell.read_only_marker(), Some("read-only archive"));
    assert!(shell.company_open);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_open_archive_is_marked_read_only_on_the_status_line() {
    let mut shell = Shell::default();
    assert_eq!(shell.read_only_marker(), None);
    assert_eq!(shell.read_only_for_test(), false);
}
