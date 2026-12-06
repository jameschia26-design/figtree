//! Spec and geometry checks. These run without a GUI.
use figtree_ui::{dlu_x, dlu_y, Dialog, BASE_X, BASE_Y};

fn spec_path() -> String {
    format!("{}/../../spec/dialogs.json", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn dialog_units_match_win32_base_units() {
    // 4 x-units and 8 y-units make one dialog unit of the classic 6x13 base.
    assert_eq!(dlu_x(4, 1.0), BASE_X);
    assert_eq!(dlu_y(8, 1.0), BASE_Y);
    assert_eq!(dlu_x(559, 1.0), 559.0 * 1.5);
    assert_eq!(dlu_y(291, 1.0), 291.0 * 1.625);
}

#[test]
fn general_journal_entry_template_is_complete() {
    let dlg = Dialog::from_spec(&spec_path(), "sppeachw.dll:138").expect("template");
    assert_eq!(dlg.title, "General Journal Entry");
    assert_eq!((dlg.cx, dlg.cy), (559, 291));
    assert_eq!(dlg.controls.len(), 31);
    let grid = dlg
        .controls
        .iter()
        .find(|c| c.class == "EListEdit")
        .expect("grid");
    assert_eq!((grid.x, grid.y, grid.w, grid.h), (10, 78, 520, 150));
    assert_eq!(
        grid.text,
        "GL Account\tDescription\tDebit\tCredit\tJob\tAccount Description\tAccount Increased/Decreased"
    );
    let date = dlg.controls.iter().find(|c| c.id == 11).expect("date");
    assert_eq!((date.x, date.y, date.w, date.h), (80, 46, 80, 12));
}

#[test]
fn every_spec_title_is_text() {
    let raw = std::fs::read_to_string(spec_path()).unwrap();
    let all: std::collections::BTreeMap<String, Dialog> = serde_json::from_str(&raw).unwrap();
    assert!(all.len() > 700, "dialogs extracted: {}", all.len());
    assert!(all.values().all(|d| !d.title.contains("Peachtree")));
}
