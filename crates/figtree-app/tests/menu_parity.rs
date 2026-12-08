//! The menu bar the shell builds must be the one the extraction holds: same
//! menus in the same order, same items in the same order, and every shortcut
//! the extraction records attached to the item it belongs to.
//!
//! This is Phase 4's "menu tree and shortcuts match extracted menus" check.
//! Text is compared up to the tab that carries a shortcut, because the rebrand
//! happens at draw time and never changes the menu's own name.
use figtree_app::{load_menus, MenuItem};
use std::path::PathBuf;

fn spec(name: &str) -> serde_json::Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../spec/menus")
        .join(name);
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_json::from_str(&raw).expect("spec json")
}

/// The menu's own words: everything before the tab that carries a shortcut.
fn label(text: &str) -> &str {
    text.split('\t').next().unwrap_or(text)
}

/// The extraction's menu bar keeps the reference's wording while the shortcut
/// map has already been rebranded, so labels are compared through the same
/// rewrite table the shell draws with.
fn rebranded(text: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/rebrand.json");
    let raw = std::fs::read_to_string(path).unwrap_or_default();
    match figtree_forms::rebrand::Rebrand::from_json(&raw) {
        Ok(table) => table.apply(text),
        Err(_) => text.to_string(),
    }
}

fn walk_mismatches(
    spec_items: &[serde_json::Value],
    ours: &[MenuItem],
    path: &str,
    out: &mut Vec<String>,
) {
    let spec_items: Vec<&serde_json::Value> = spec_items
        .iter()
        .filter(|item| {
            item.get("text")
                .and_then(|t| t.as_str())
                .is_some_and(|t| !t.is_empty())
        })
        .collect();
    let ours: Vec<&MenuItem> = ours
        .iter()
        .filter(|item| !label(&item.text).is_empty())
        .collect();
    if spec_items.len() != ours.len() {
        out.push(format!(
            "{path}: {} items in the extraction, {} drawn",
            spec_items.len(),
            ours.len()
        ));
        return;
    }
    for (spec_item, mine) in spec_items.iter().zip(ours) {
        let want = spec_item
            .get("text")
            .and_then(|t| t.as_str())
            .unwrap_or_default();
        if label(&mine.text) != want {
            out.push(format!("{path}: expected {want:?}, drawn {:?}", mine.text));
            continue;
        }
        let here = format!("{path}/{}", label(&mine.text));
        if let Some(children) = spec_item.get("items").and_then(|i| i.as_array()) {
            walk_mismatches(children, &mine.items, &here, out);
        } else if !mine.items.is_empty() {
            out.push(format!(
                "{here}: the extraction has no submenu, one is drawn"
            ));
        }
    }
}

#[test]
fn the_menu_bar_matches_the_extraction() {
    let doc = spec("app.json");
    let wanted = doc
        .get("menubar")
        .and_then(|b| b.as_array())
        .expect("menubar");
    let drawn = load_menus();
    assert_eq!(
        wanted.len(),
        drawn.len(),
        "the reference has {} menus, the shell draws {}",
        wanted.len(),
        drawn.len()
    );
    let mut mismatches = Vec::new();
    for (spec_menu, mine) in wanted.iter().zip(&drawn) {
        let want = spec_menu
            .get("text")
            .and_then(|t| t.as_str())
            .unwrap_or_default();
        assert_eq!(label(&mine.text), want, "menu order");
        let children = spec_menu.get("items").and_then(|i| i.as_array());
        walk_mismatches(
            children.map(Vec::as_slice).unwrap_or(&[]),
            &mine.items,
            want,
            &mut mismatches,
        );
    }
    assert!(mismatches.is_empty(), "menu differences: {mismatches:#?}");
}

#[test]
fn every_extracted_shortcut_is_attached_to_its_item() {
    let doc = spec("shortcuts.json");
    let map = doc
        .get("shortcuts")
        .and_then(|s| s.as_object())
        .expect("shortcuts");
    let menus = load_menus();
    let mut missing = Vec::new();
    for (path, keys) in map {
        let keys = keys.as_str().unwrap_or_default();
        // "File/Open Company" walks one level down from the menu bar.
        let mut parts = path.split('/');
        let top = parts.next().unwrap_or_default();
        let rest: Vec<&str> = parts.collect();
        let Some(menu) = menus
            .iter()
            .find(|m| rebranded(label(&m.text)).eq_ignore_ascii_case(top))
        else {
            missing.push(format!("{path}: menu {top:?} not drawn"));
            continue;
        };
        let mut items = &menu.items;
        let mut found = None;
        for (depth, step) in rest.iter().enumerate() {
            found = items
                .iter()
                .find(|item| rebranded(label(&item.text)).eq_ignore_ascii_case(step));
            match found {
                Some(item) if depth + 1 < rest.len() => items = &item.items,
                _ => break,
            }
        }
        match found {
            None => missing.push(format!("{path}: item not drawn")),
            Some(item) => {
                let Some((_, suffix)) = item.text.split_once('\t') else {
                    missing.push(format!("{path}: drawn without its shortcut {keys:?}"));
                    continue;
                };
                if suffix != keys {
                    missing.push(format!("{path}: shortcut {suffix:?}, extraction {keys:?}"));
                }
            }
        }
    }
    assert!(missing.is_empty(), "shortcut differences: {missing:#?}");
}
