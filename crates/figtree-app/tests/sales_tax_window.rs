//! Set Up Sales Taxes: the wizard opens and stores a tax it builds.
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

#[test]
fn the_wizard_opens_from_the_maintain_menu() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales Taxes...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Set Up Sales Taxes".to_string()]
    );
}

#[test]
fn a_built_tax_is_saved_under_its_name() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Sales Taxes...")));
    assert_eq!(
        shell.save_sales_tax_for_test("Synthetic Sales Tax", "7.25"),
        ""
    );
    assert_eq!(shell.sales_tax_rate_for_test("Synthetic Sales Tax"), "7.25");
}
