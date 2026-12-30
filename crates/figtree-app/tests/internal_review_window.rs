//! Reports & Forms > Internal Accounting Review.
use figtree_app::Shell;

#[test]
fn the_review_opens_and_counts_its_checks() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Reports & Forms", "Internal Accounting Review");
    assert_eq!(
        shell.window_titles(),
        vec!["Internal Accounting Review".to_string()]
    );
    let (clean, flagged) = shell.review_summary_for_test();
    assert!(clean + flagged >= 7, "{clean} clean, {flagged} flagged");
}
