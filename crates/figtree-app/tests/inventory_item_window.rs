//! Maintain Inventory Items: the window saves an item and its accounts.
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
fn the_window_opens_from_the_maintain_menu() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Inventory Items...")));
    assert_eq!(
        shell.window_titles(),
        vec!["Maintain Inventory Items".to_string()]
    );
}

#[test]
fn a_saved_item_keeps_its_description_and_sales_account() {
    let mut shell = Shell::synthetic();
    assert!(shell.open_menu_item(&item("Inventory Items...")));
    assert_eq!(
        shell.save_item_for_test("SYN-1", "Synthetic Widget", "4000"),
        ""
    );
    assert_eq!(
        shell.item_for_test("SYN-1"),
        ("Synthetic Widget".to_string(), "4000".to_string())
    );
}

#[test]
fn minimum_stock_and_reorder_quantity_survive_a_save_and_reload() {
    use figtree_app::inventory_item::ItemForm;
    use figtree_store::CompanyDb;

    let mut db = CompanyDb::open_memory().expect("db");
    let mut form = ItemForm::new();
    form.id = "SYN-9".into();
    form.description = "Synthetic part".into();
    form.minimum_stock = "5.00".into();
    form.reorder_quantity = "8.00".into();
    form.store(&mut db).expect("save");

    let reloaded = ItemForm::load(&db, "SYN-9");
    assert_eq!(reloaded.minimum_stock, "5.00");
    assert_eq!(reloaded.reorder_quantity, "8.00");
}
