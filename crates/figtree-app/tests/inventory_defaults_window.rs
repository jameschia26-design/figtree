//! Maintain > Default Information > Inventory Items: six tabs of defaults.
use figtree_app::Shell;

#[test]
fn the_window_opens_with_the_captured_defaults_and_saves_them() {
    let mut shell = Shell::synthetic();
    shell.open_screen_with_menu("Maintain", "Default Information/Inventory Items...");
    assert_eq!(
        shell.window_titles(),
        vec!["Inventory Item Defaults".to_string()]
    );
    let defaults = shell.inventory_defaults_for_test();
    assert_eq!(defaults.freight_account, "6800");
    assert_eq!(defaults.classes.len(), 9);

    shell.set_inventory_default_class_for_test("Service");
    let saved = shell.inventory_defaults_for_test();
    assert_eq!(saved.default_item_class, "Service");
    assert_eq!(
        saved.starting_class().map(|class| class.name.as_str()),
        Some("Service")
    );
}
