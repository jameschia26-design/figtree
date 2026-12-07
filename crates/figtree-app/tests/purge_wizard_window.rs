//! Tasks > System > Purge Wizard: welcome, back up, then purge.
use figtree_app::Shell;

#[test]
fn the_wizard_opens_on_welcome_and_refuses_to_purge_without_a_backup() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("Tasks", "System/Purge Wizard");
    assert_eq!(
        shell.window_titles(),
        vec!["Purge Wizard - Welcome".to_string()]
    );
    assert_eq!(shell.purge_for_test(), "0 old journals purged.");
}
