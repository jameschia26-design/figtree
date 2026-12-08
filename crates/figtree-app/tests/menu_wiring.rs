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
        let mut shell = Shell::default();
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
