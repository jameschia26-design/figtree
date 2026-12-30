//! Every leaf of the extracted menu opens a window or says why it does not.
//! A leaf that falls through to the status bar's "not wired" line is a hole in
//! the shell, so this test fails rather than lists.
use figtree_app::Shell;

#[test]
fn every_menu_leaf_opens_a_window() {
    let spec = std::fs::read_to_string("../../spec/menus/app.json").expect("menus");
    let menus: serde_json::Value = serde_json::from_str(&spec).expect("json");
    let mut unwired = Vec::new();
    let mut paths: Vec<(String, String)> = Vec::new();
    fn walk(top: &str, prefix: &str, item: &serde_json::Value, out: &mut Vec<(String, String)>) {
        let text = item["text"].as_str().unwrap_or("").to_string();
        if text.is_empty() {
            return;
        }
        let path = if prefix.is_empty() {
            text.clone()
        } else {
            format!("{prefix}/{text}")
        };
        if let Some(items) = item["items"].as_array() {
            for child in items {
                walk(top, &path, child, out);
            }
        } else {
            out.push((top.to_string(), path));
        }
    }
    for menu in menus["menubar"].as_array().expect("menubar") {
        let top = menu["text"].as_str().unwrap_or("").to_string();
        for item in menu["items"].as_array().expect("items") {
            walk(&top, "", item, &mut paths);
        }
    }
    let visited = paths.len();
    for (top, path) in paths {
        let mut shell = Shell::synthetic();
        shell.open_screen_with_menu(&top, &path);
        let status = shell.status_message().to_string();
        if status.ends_with("is not wired to a window yet") {
            unwired.push(format!("{top} > {path}"));
        }
    }
    assert!(
        visited > 120,
        "sanity: the menu tree walk found {visited} leaves"
    );
    assert!(
        unwired.is_empty(),
        "menu leaves with no window:\n{}",
        unwired.join("\n")
    );
}

/// Every accelerator the reference shows beside a menu item is on that item
/// here too. The shortcut map is the transcribed capture, so a mismatch means
/// the menu tree and the reference disagree rather than that the map is stale.
#[test]
fn every_captured_shortcut_is_shown() {
    let spec = std::fs::read_to_string("../../spec/menus/shortcuts.json").expect("shortcuts");
    let doc: serde_json::Value = serde_json::from_str(&spec).expect("json");
    let map = doc["shortcuts"].as_object().expect("shortcuts map");
    let shell = Shell::synthetic();

    // Walk the bar the same way the shortcut map is keyed.
    let mut missing = Vec::new();
    for (path, keys) in map {
        let keys = keys.as_str().unwrap_or("");
        let mut found = false;
        fn walk(
            items: &[figtree_app::MenuItem],
            prefix: &str,
            want: &str,
            keys: &str,
            out: &mut bool,
        ) {
            for item in items {
                let label = figtree_app::clean(item.text.split('\t').next().unwrap_or(""));
                let here = if prefix.is_empty() {
                    label
                } else {
                    format!("{prefix}/{label}")
                };
                if here == want {
                    *out = item.text.ends_with(&format!("\t{keys}"));
                    return;
                }
                if !item.items.is_empty() {
                    walk(&item.items, &here, want, keys, out);
                }
            }
        }
        walk(shell.menus_for_test(), "", path, keys, &mut found);
        if !found {
            missing.push(format!("{path} -> {keys}"));
        }
    }
    assert!(
        map.len() >= 7,
        "sanity: the shortcut map holds {} entries",
        map.len()
    );
    assert!(
        missing.is_empty(),
        "menu items without their captured accelerator:\n{}",
        missing.join("\n")
    );
}
