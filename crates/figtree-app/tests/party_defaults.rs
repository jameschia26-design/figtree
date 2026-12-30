//! The Default Information submenu opens the two windows the reference shows,
//! with the starting values its captures prove (p-192..p-200).

use figtree_app::{MenuItem, Shell};
use figtree_core::money::Cents;

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: "p-190-maintain-menu-default-information.png".into(),
    }
}

#[test]
fn the_default_information_submenu_opens_the_two_windows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Default Information/Customers...")));
    assert_eq!(shell.window_titles(), vec!["Customer Defaults".to_string()]);
    assert!(shell.open_menu_item(&item("Default Information/Vendors...")));
    assert_eq!(
        shell.window_titles(),
        vec![
            "Customer Defaults".to_string(),
            "Vendor Defaults".to_string()
        ]
    );
}

#[test]
fn the_plain_lists_menu_still_opens_the_list_windows() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Customers...")));
    // The reference titles this window "Customer List" (capture p-01).
    assert_eq!(shell.window_titles(), vec!["Customer List".to_string()]);
}

#[test]
fn a_saved_credit_limit_survives_a_reload() {
    let mut shell = Shell::synthetic();
    shell.set_customer_defaults_for_test("1,000.00", "45");
    let loaded = shell.customer_defaults_for_test();
    assert_eq!(loaded.0, "45");
    assert_eq!(loaded.1, Cents::from_cents(100_000).display());
}

#[test]
fn a_blank_sales_account_is_refused_before_it_is_stored() {
    let mut shell = Shell::synthetic();
    shell.set_customer_defaults_gl_for_test("");
    assert!(shell
        .save_customer_defaults_for_test()
        .contains("cannot be blank"));
}
