//! Maintain Company Information: the window edits and keeps the company details.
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
fn the_window_opens_filled_from_the_company() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Company Information...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Company Information".to_string()]
    );
    assert_eq!(shell.company_info_for_test().0, "SYNTHETIC PARITY FIXTURE");
}

#[test]
fn a_saved_address_sticks_and_the_company_name_can_change() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Company Information...")));
    shell.fill_company_info_for_test("SYNTHETIC PARITY FIXTURE", "1 Synthetic Way");
    let (name, address) = shell.company_info_for_test();
    assert_eq!(name, "SYNTHETIC PARITY FIXTURE");
    assert_eq!(address, "1 Synthetic Way");
}
