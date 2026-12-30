//! The Customer List prints the contact and telephone the customer holds
//! (capture p-01).
use figtree_app::Shell;

#[test]
fn the_list_prints_the_contact_and_telephone_the_customer_holds() {
    let mut shell = Shell::synthetic();
    let name = shell
        .customer_list_rows_for_test()
        .first()
        .map(|row| row[1].clone())
        .expect("the fixture has a customer");
    shell.set_party_field_for_test(&name, "Bill to contact:", "Synthetic Contact");
    shell.set_party_field_for_test(&name, "Telephone 1:", "6123 4567");
    let row = shell
        .customer_list_rows_for_test()
        .into_iter()
        .find(|row| row[1] == name)
        .expect("row");
    assert_eq!(row[0], "SYN-C1", "customer ID");
    assert_eq!(row[2], "Synthetic Contact");
    assert_eq!(row[3], "6123 4567");
    // The reference prints Customer or Prospect in the type column; that flag
    // is not stored, so the cell stays blank rather than guessed.
    assert_eq!(row[4], "");
}

#[test]
fn a_customer_without_stored_fields_leaves_those_cells_blank() {
    let shell = Shell::synthetic();
    let row = shell.customer_list_rows_for_test().remove(0);
    assert_eq!(row[2], "");
    assert_eq!(row[3], "");
}
