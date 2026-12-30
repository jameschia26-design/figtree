//! Tasks > Assemblies opens Build/Unbuild Assemblies and refuses an empty build.
use figtree_app::Shell;

#[test]
fn the_window_opens_and_refuses_a_build_with_no_components() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Tasks", "Assemblies...");
    assert_eq!(
        shell.window_titles(),
        vec!["Build/Unbuild Assemblies".to_string()]
    );
    assert_eq!(
        shell.build_assembly_for_test("ASM-1", "1"),
        "This item has no components to build."
    );
    assert_eq!(
        shell.build_assembly_for_test("ASM-1", "0"),
        "The quantity must be more than zero."
    );
}
