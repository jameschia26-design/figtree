//! The Ship To editor copies its fields back to the invoice on OK only.

use figtree_app::{ship_to::ShipTo, Shell};

fn run(shell: &mut Shell) {
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
}

fn open_ship_editor() -> Shell {
    let mut shell = Shell::synthetic();
    shell.open_ship_to_for_test();
    shell
}

#[test]
fn ok_copies_the_editor_into_the_invoice() {
    let mut shell = open_ship_editor();
    assert!(shell.has_window_for_test("Ship To Address"));
    shell.set_ship_to_name_for_test("Warehouse 4");
    shell.press_ship_to_ok_for_test();
    run(&mut shell);
    assert!(!shell.has_window_for_test("Ship To Address"));
    assert_eq!(shell.invoice_ship_to_name_for_test(), "Warehouse 4");
}

#[test]
fn cancel_leaves_the_invoice_alone() {
    let mut shell = open_ship_editor();
    shell.set_ship_to_name_for_test("Nowhere");
    shell.set_ship_to_cancel_for_test();
    run(&mut shell);
    assert!(!shell.has_window_for_test("Ship To Address"));
    assert_eq!(shell.invoice_ship_to_name_for_test(), "");
}

#[test]
fn a_fresh_editor_starts_blank() {
    let ship = ShipTo::default();
    assert!(ship.name.is_empty() && !ship.drop_ship);
}
