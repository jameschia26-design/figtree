//! Select a Report or Form: the Forms tab lists the forms from the install CD.
use figtree_app::Shell;

#[test]
fn the_forms_tab_lists_the_extracted_forms_by_type() {
    let shell = Shell::default();
    let (types, forms) = shell.forms_for_test();
    assert!(types > 0, "no form types were read");
    assert!(forms > 0, "no forms were read");
}
