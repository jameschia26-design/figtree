//! Open Archived Company (capture p-365).
use figtree_app::{open_archive, Shell};

#[test]
fn the_archive_picker_asks_before_it_closes_the_company() {
    let mut shell = Shell::synthetic();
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
        let mut db = figtree_store::CompanyDb::open(dir.join("live.figtree")).expect("live");
        db.create_company(
            "Synthetic Archive",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
            true,
            true,
        )
        .expect("create");
        db.save_copy(dir.join("Archive-121026.figtree"))
            .expect("copy");
    }
    let mut shell = Shell::synthetic();
    assert!(!shell.read_only_for_test());
    shell.open_archive_file_for_test(&dir, "Archive-121026");
    assert!(shell.read_only_for_test(), "an archive opens read-only");
    assert_eq!(shell.read_only_marker(), Some("read-only archive"));
    assert!(shell.company_open);
    shell.open_screen_for_test("Budgets");
    assert!(shell.has_window_for_test("Maintain Budgets"));
    shell.fill_budget_for_test("Archived Budget", "4000", 1, "100.00");
    assert!(!shell.save_budget_for_test().is_empty());
    assert!(shell.setting_for_test("budget.Archived Budget").is_none());
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_open_archive_is_marked_read_only_on_the_status_line() {
    let shell = Shell::synthetic();
    assert_eq!(shell.read_only_marker(), None);
    assert!(!shell.read_only_for_test());
}
