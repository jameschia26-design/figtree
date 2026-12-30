//! A build moves stock and posts its journal; the Assemblies Adjustment
//! Journal prints it (capture p-478).
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    }
}

fn fixture() -> Shell {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Inventory Items...")));
    shell.save_item_for_test("WIDGET", "Synthetic widget", "4050");
    shell.set_item_inventory_account_for_test("WIDGET", "1200");
    shell.set_item_last_cost_for_test("WIDGET", "5.00");
    shell.set_item_on_hand_for_test("WIDGET", 10);
    assert!(shell.open_menu_item(&item("Inventory Items...")));
    shell.save_item_for_test("KIT", "Synthetic assembly", "4050");
    shell.set_item_inventory_account_for_test("KIT", "1200");
    shell.save_bom_for_test("KIT", &[("WIDGET", "Synthetic widget", "2.00")]);
    shell
}

#[test]
fn a_build_moves_stock_and_prints_its_journal() {
    let mut shell = fixture();
    shell.open_screen_with_menu("Tasks", "Assemblies...");
    assert_eq!(shell.build_assembly_for_test("KIT", "3"), "");
    assert_eq!(shell.item_on_hand_for_test("WIDGET"), 4);
    assert_eq!(shell.item_on_hand_for_test("KIT"), 3);
    assert!(shell.open_menu_item(&item("<Standard> Assemblies Adjustment Journal")));
    let text = shell.report_text_for_test("Assemblies Adjustment Journal");
    assert!(text.contains("Build"), "{text}");
    assert!(text.contains("30.00"), "{text}");
    assert!(text.contains("1200"), "{text}");
}

#[test]
fn an_unbuild_puts_the_stock_back() {
    let mut shell = fixture();
    shell.open_screen_with_menu("Tasks", "Assemblies...");
    assert_eq!(shell.build_assembly_for_test("KIT", "3"), "");
    shell.open_screen_with_menu("Tasks", "Assemblies...");
    assert_eq!(shell.unbuild_assembly_for_test("KIT", "2"), "");
    assert_eq!(shell.item_on_hand_for_test("WIDGET"), 8);
    assert_eq!(shell.item_on_hand_for_test("KIT"), 1);
}

#[test]
fn a_build_with_no_inventory_account_posts_nothing() {
    let mut shell = fixture();
    shell.set_item_inventory_account_for_test("WIDGET", "");
    shell.open_screen_with_menu("Tasks", "Assemblies...");
    assert_eq!(
        shell.build_assembly_for_test("KIT", "1"),
        "There is no GL Inventory account for WIDGET."
    );
    assert_eq!(shell.item_on_hand_for_test("WIDGET"), 10);
}
