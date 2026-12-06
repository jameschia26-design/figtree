//! No label the user can see may name the vendor or link to its web site.
use figtree_forms::rebrand::Rebrand;

#[test]
fn every_captured_label_comes_out_clean() {
    let spec = std::fs::read_to_string("../../spec/rebrand.json").expect("rebrand table");
    let table = Rebrand::from_json(&spec).expect("table parses");
    let mut labels: Vec<String> = Vec::new();
    for path in [
        "../../spec/menus/app.json",
        "../../spec/behaviour/messages.json",
        "../../spec/strings.json",
    ] {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        collect(&value, &mut labels);
    }
    assert!(labels.len() > 100, "the spec should carry many labels");
    let mut offenders = Vec::new();
    for label in labels {
        let cleaned = table.apply(&label);
        let lower = cleaned.to_lowercase();
        for banned in ["peachtree", "peachsync"] {
            if lower.contains(banned) {
                offenders.push((banned, cleaned.clone()));
            }
        }
        // "sage" must be a word of its own: the word "message" contains it.
        if lower
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == "sage")
        {
            offenders.push(("sage", cleaned.clone()));
        }
    }
    assert!(
        offenders.is_empty(),
        "still naming the vendor: {offenders:?}"
    );
}

fn collect(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => {
            if text.len() > 3 && !text.starts_with("p-") && !text.contains('/') {
                out.push(text.clone());
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for (key, item) in map {
                if key == "source" || key == "capture" || key == "text_original" {
                    continue;
                }
                collect(item, out);
            }
        }
        _ => {}
    }
}
