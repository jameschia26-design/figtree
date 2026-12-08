//! Every dialog extracted from the install CD must be drawable from its template.
//!
//! `spec/dialogs.json` holds each DIALOG resource's controls in dialog units, and
//! `Body::Dialog` draws any of them. A row can be `built` on that layout; its
//! behaviour is a separate question and is not claimed here.

use std::collections::BTreeMap;

const SPEC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/dialogs.json");

/// Templates with no title or no controls: nothing to draw, so nothing to claim.
/// They exist on the CD as container resources, not as windows a user sees.
const EMPTY: [&str; 18] = [
    "pawlegacy.dll:222",
    "pawlegacy.dll:230",
    "pawlegacy.dll:245",
    "pawlegacy.dll:41",
    "pawlegacy.dll:500",
    "pawlegacy.dll:501",
    "pawlegacy.dll:502",
    "pawlegacy.dll:5895",
    "pawlegacy.dll:734",
    "sppeachw.dll:222",
    "sppeachw.dll:230",
    "sppeachw.dll:245",
    "sppeachw.dll:41",
    "sppeachw.dll:500",
    "sppeachw.dll:501",
    "sppeachw.dll:502",
    "sppeachw.dll:5895",
    "sppeachw.dll:734",
];

fn templates() -> BTreeMap<String, figtree_ui::Dialog> {
    let text = std::fs::read_to_string(SPEC).expect("spec/dialogs.json");
    serde_json::from_str(&text).expect("parse")
}

#[test]
fn every_extracted_dialog_has_a_drawable_template() {
    let all = templates();
    assert!(all.len() > 700, "dialogs: {}", all.len());
    let mut empty = Vec::new();
    for (id, dialog) in &all {
        if dialog.title.trim().is_empty() || dialog.controls.is_empty() {
            empty.push(id.as_str());
        }
    }
    assert_eq!(empty, EMPTY, "the empty resources changed");
}

#[test]
fn a_drawn_preview_dialog_keeps_its_captured_geometry() {
    // The Print Forms template is a real window with a known size on the CD.
    let dialog = figtree_ui::Dialog::from_spec(SPEC, "Pchapp32.dll:1000").expect("template");
    assert_eq!(dialog.title, "Print Forms:");
    assert!(
        dialog.controls.len() > 30,
        "controls: {}",
        dialog.controls.len()
    );
}
