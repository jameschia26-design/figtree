//! Every label the spec carries, run through the one rebrand table, must reach
//! the user without the vendor's name.
use std::path::Path;

fn texts(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(s) => out.push(s.clone()),
        serde_json::Value::Array(items) => {
            for item in items {
                texts(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for (key, item) in map {
                if matches!(key.as_str(), "title" | "text" | "label" | "caption") {
                    texts(item, out);
                } else {
                    texts(item, out);
                }
            }
        }
        _ => {}
    }
}

fn sweep(file: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../spec")
        .join(file);
    let raw = std::fs::read_to_string(path).expect("spec file");
    let doc: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let mut labels = Vec::new();
    texts(&doc, &mut labels);
    let mut seen = Vec::new();
    for label in labels {
        let shown = figtree_app::clean(&label);
        // Whole words only: "message" contains "sage".
        let names_vendor = |text: &str| {
            text.split(|c: char| !c.is_alphabetic())
                .any(|word| matches!(word.to_ascii_lowercase().as_str(), "peachtree" | "sage"))
        };
        if names_vendor(&shown) {
            seen.push(format!("{label} => {shown}"));
        }
    }
    assert!(seen.is_empty(), "{file}: still names the vendor: {seen:?}");
}

#[test]
fn no_captured_label_names_the_vendor() {
    sweep("dialogs.json");
    sweep("strings.json");
}
