//! The three assembly listings print the bill of materials kept on file
//! (captures p-479, p-480, p-482).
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
    shell.set_item_last_cost_for_test("WIDGET", "5.00");
    assert!(shell.open_menu_item(&item("Inventory Items...")));
    shell.save_item_for_test("KIT", "Synthetic assembly", "4050");
    shell.save_bom_for_test("KIT", &[("WIDGET", "Synthetic widget", "2.00")]);
    shell
}

#[test]
fn the_assembly_list_prints_each_component_with_its_quantity() {
    let mut shell = fixture();
    assert!(shell.open_menu_item(&item("<Standard> Assembly List")));
    let text = shell.report_text_for_test("Assembly List");
    assert!(text.contains("KIT"), "{text}");
    assert!(text.contains("Synthetic assembly"), "{text}");
    assert!(text.contains("WIDGET"), "{text}");
    assert!(text.contains("2.00"), "{text}");
}

#[test]
fn the_bill_of_materials_report_prints_quantities_and_the_estimate() {
    let mut shell = fixture();
    assert!(shell.open_menu_item(&item("<Standard> Bill of Materials Report")));
    let text = shell.report_text_for_test("Bill of Materials Report");
    assert!(text.contains("Qty Needed"), "{text}");
    assert!(text.contains("Est Cost"), "{text}");
    assert!(text.contains("WIDGET"), "{text}");
}

#[test]
fn the_component_use_list_prints_the_component_over_its_assembly() {
    let mut shell = fixture();
    assert!(shell.open_menu_item(&item("<Standard> Component Use List")));
    let text = shell.report_text_for_test("Component Use List");
    assert!(text.contains("WIDGET"), "{text}");
    assert!(text.contains("KIT"), "{text}");
}

#[test]
fn an_assembly_with_no_bill_of_materials_prints_the_empty_notice() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("<Standard> Assembly List")));
    let text = shell.report_text_for_test("Assembly List");
    assert!(text.contains("This report contains no data."), "{text}");
}
