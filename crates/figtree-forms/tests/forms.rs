//! Form engine checks against the extracted spec and small synthetic fixtures.
use figtree_core::money::Cents;
use figtree_forms::model::Align;
use figtree_forms::render::text_page_layout;
use figtree_forms::{
    layout, load, render_svg, render_text, FieldSource, Form, ItemKind, LayoutOptions, Rebrand,
};

fn spec() -> String {
    std::fs::read_to_string(format!(
        "{}/../../spec/forms.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("spec/forms.json")
}

fn rebrand_json() -> String {
    std::fs::read_to_string(format!(
        "{}/../../spec/rebrand.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("spec/rebrand.json")
}

fn rebrand() -> Rebrand {
    Rebrand::from_json(&rebrand_json()).expect("rebrand table")
}

fn form(json: &str) -> Form {
    load(json)
        .expect("fixture form")
        .into_values()
        .next()
        .expect("one form")
}

fn page_of(name: &str) -> usize {
    let doc = layout(
        name,
        &form(name),
        &FieldSource::new(),
        &LayoutOptions::default(),
    );
    doc.pages.len()
}

/// Minimal XML well-formedness checker: balanced tags, quoted attributes, only
/// the five predefined entities in text.
fn assert_well_formed(xml: &str) {
    let b: Vec<char> = xml.chars().collect();
    let mut stack: Vec<String> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '<' => {
                let mut j = i + 1;
                while j < b.len() && b[j] != '>' {
                    assert_ne!(b[j], '<', "nested '<' at {j}");
                    if b[j] == '=' {
                        assert_eq!(b.get(j + 1), Some(&'"'), "unquoted attribute near {j}");
                    }
                    j += 1;
                }
                assert!(j < b.len(), "unterminated tag");
                let tag: String = b[i + 1..j].iter().collect();
                i = j + 1;
                if tag.starts_with('?') || tag.starts_with('!') {
                    continue;
                }
                if let Some(name) = tag.strip_prefix('/') {
                    assert_eq!(stack.pop().as_deref(), Some(name), "mismatched close");
                } else if !tag.ends_with('/') {
                    let name = tag.split_whitespace().next().expect("tag name").to_string();
                    stack.push(name);
                }
            }
            '&' => {
                let mut j = i + 1;
                while j < b.len() && b[j] != ';' {
                    j += 1;
                }
                assert!(j < b.len(), "unterminated entity");
                let ent: String = b[i + 1..j].iter().collect();
                assert!(
                    matches!(ent.as_str(), "amp" | "lt" | "gt" | "quot" | "apos"),
                    "bad entity &{ent};"
                );
                i = j + 1;
            }
            _ => i += 1,
        }
    }
    assert!(stack.is_empty(), "unclosed tags: {stack:?}");
}

const CHECK_FORM: &str = r#"{"CHECK.FRM":{"page":{"width_units":850,"height_units":1100},
 "items":[
  {"kind":"text","name":"Pay to:","text":"Pay to:","align":"Left","font_height":13,
   "rect":{"x":100,"y":-980,"w":400,"h":16}},
  {"kind":"data","name":"Vendor Name","format":"x","align":"Left",
   "rect":{"x":100,"y":-950,"w":400,"h":16}},
  {"kind":"data","name":"Check Amount","format":"x","align":"Right",
   "rect":{"x":300,"y":-900,"w":400,"h":16}},
  {"kind":"text","name":"Check No","text":"Check No","align":"Right",
   "rect":{"x":300,"y":-850,"w":200,"h":16}}
 ]}}"#;

#[test]
fn loader_handles_all_38_forms() {
    let forms = load(&spec()).expect("load spec");
    assert_eq!(forms.len(), 38, "form count");
    let items: usize = forms.values().map(|f| f.items.len()).sum();
    assert_eq!(items, 3406, "item count");
    assert!(forms.values().all(|f| !f.items.is_empty()));
}

#[test]
fn unknown_numeric_type_keeps_geometry() {
    let f = form(
        r#"{"X.FRM":{"items":[
        {"kind":"999","name":"Mystery","rect":{"x":10,"y":-100,"w":50,"h":10}}]}}"#,
    );
    let item = &f.items[0];
    assert_eq!(item.kind(), ItemKind::Other(999));
    assert_eq!(item.kind_code, "999");
    let r = item.rect.expect("rect kept");
    assert_eq!((r.x, r.y, r.w, r.h), (10, -100, 50, 10));
}

#[test]
fn unknown_textual_type_keeps_geometry() {
    let f = form(
        r#"{"X.FRM":{"items":[
        {"kind":"widget","name":"Mystery","rect":{"x":1,"y":-2,"w":3,"h":4}}]}}"#,
    );
    assert!(matches!(f.items[0].kind(), ItemKind::Other(n) if n != 0));
    assert_eq!(f.items[0].rect.expect("rect kept").w, 3);
}

#[test]
fn units_are_centi_inches_converted_to_points() {
    // 100 units = 1 inch = 72 pt; a Letter page is 612 x 792 pt.
    assert_eq!(figtree_forms::layout::units_to_points(100), 72);
    assert_eq!(figtree_forms::layout::units_to_points(850), 612);
    let doc = layout(
        "X",
        &form(CHECK_FORM),
        &FieldSource::new(),
        &LayoutOptions::default(),
    );
    assert_eq!((doc.pages[0].width_pt, doc.pages[0].height_pt), (612, 792));
}

#[test]
fn negative_y_is_measured_from_the_page_bottom() {
    let doc = layout(
        "X",
        &form(CHECK_FORM),
        &FieldSource::new(),
        &LayoutOptions::default(),
    );
    let top = &doc.pages[0].items[0];
    // y = -980 on a 1100-unit page -> 120 units from the top -> 86 pt.
    assert_eq!(top.rect.y, 86);
    assert_eq!(top.rect.x, 72);
}

#[test]
fn layout_keeps_every_spec_item() {
    let forms = load(&spec()).expect("load spec");
    let source = FieldSource::new();
    let mut placed = 0;
    let mut unplaced = 0;
    for (name, form) in &forms {
        let doc = layout(name, form, &source, &LayoutOptions::default());
        assert!(!doc.pages.is_empty(), "{name} produced no page");
        placed += doc.pages.iter().map(|p| p.items.len()).sum::<usize>();
        unplaced += doc
            .pages
            .iter()
            .flat_map(|p| &p.items)
            .filter(|i| !i.has_geometry)
            .count();
    }
    assert_eq!(placed, 3406, "no item dropped");
    assert_eq!(unplaced, 77, "items without spec geometry are kept");
}

#[test]
fn text_pagination_breaks_at_sixty_six_rows() {
    let f = form(
        r#"{"P.FRM":{"items":[
        {"kind":"text","name":"TOP","text":"TOP","rect":{"x":100,"y":-20,"w":400,"h":16}},
        {"kind":"text","name":"BOTTOM","text":"BOTTOM","rect":{"x":100,"y":0,"w":400,"h":16}}]}}"#,
    );
    let doc = layout("P", &f, &FieldSource::new(), &LayoutOptions::default());
    assert_eq!(doc.pages.len(), 2, "y=0 is the first row of page 2");
    let rows = text_page_layout(&doc.pages[0]).1;
    assert_eq!(rows, 66, "Letter at 6 lpi");
    assert!(doc.pages[0].items.iter().any(|i| i.text == "TOP"));
    assert!(doc.pages[1].items.iter().any(|i| i.text == "BOTTOM"));
    assert_eq!(page_of(CHECK_FORM), 1);
}

#[test]
fn money_fields_show_two_decimals_and_thousands_separators() {
    let mut source = FieldSource::new();
    source.set_money(
        "Check Amount",
        Cents::from_str_amount("1234567.89").expect("amount"),
    );
    let doc = layout("X", &form(CHECK_FORM), &source, &LayoutOptions::default());
    let text = render_text(&doc, &rebrand());
    assert!(text.contains("1,234,567.89"), "{text}");

    source.set_money(
        "Check Amount",
        Cents::from_str_amount("-1250").expect("amount"),
    );
    let text = render_text(
        &layout("X", &form(CHECK_FORM), &source, &LayoutOptions::default()),
        &rebrand(),
    );
    assert!(text.contains("-1,250.00"), "{text}");
}

#[test]
fn data_binding_only_touches_data_items() {
    let mut source = FieldSource::new();
    source.set_text("Vendor Name", "SYNTHETIC VENDOR");
    let doc = layout("X", &form(CHECK_FORM), &source, &LayoutOptions::default());
    let texts: Vec<&str> = doc.pages[0].items.iter().map(|i| i.text.as_str()).collect();
    assert!(texts.contains(&"SYNTHETIC VENDOR"), "{texts:?}");
    // Literal label kept verbatim, placeholder not invented content.
    assert!(texts.contains(&"Pay to:"), "{texts:?}");
    assert!(texts.contains(&"{{Check Amount}}"), "{texts:?}");
}

#[test]
fn text_items_are_not_substituted() {
    let f = form(
        r#"{"L.FRM":{"items":[
        {"kind":"text","name":"L","text":"{{Vendor Name}}","rect":{"x":10,"y":-10,"w":400,"h":16}}]}}"#,
    );
    let mut source = FieldSource::new();
    source.set_text("Vendor Name", "LEAK");
    let doc = layout("L", &f, &source, &LayoutOptions::default());
    assert_eq!(doc.pages[0].items[0].text, "{{Vendor Name}}");
}

#[test]
fn right_aligned_items_end_at_the_rect_edge() {
    let doc = layout(
        "X",
        &form(CHECK_FORM),
        &FieldSource::new(),
        &LayoutOptions::default(),
    );
    let item = doc.pages[0]
        .items
        .iter()
        .find(|i| i.text == "Check No")
        .expect("Check No");
    assert_eq!(item.align, Align::Right);
    // rect ends at (300+200) units = 360 pt.
    assert_eq!(item.rect.x + item.rect.w, 360);
}

#[test]
fn repeated_bands_expand_down_the_page() {
    let f = form(
        r#"{"B.FRM":{"items":[
        {"kind":"text","name":"A","text":"A","layer":"Band","rect":{"x":10,"y":-1000,"w":400,"h":16}},
        {"kind":"text","name":"B","text":"B","layer":"Band","rect":{"x":10,"y":-950,"w":400,"h":16}}]}}"#,
    );
    let mut options = LayoutOptions::default();
    options.repeat_bands.insert("Band".to_string(), 3);
    let doc = layout("B", &f, &FieldSource::new(), &options);
    let items = &doc.pages[0].items;
    assert_eq!(items.len(), 6, "two items, three copies");
    let ys: Vec<i32> = items
        .iter()
        .filter(|i| i.text == "A")
        .map(|i| i.rect.y)
        .collect();
    assert_eq!(ys.len(), 3);
    assert!(ys[0] < ys[1] && ys[1] < ys[2], "{ys:?}");
}

#[test]
fn z_order_follows_stream_order() {
    let doc = layout(
        "X",
        &form(CHECK_FORM),
        &FieldSource::new(),
        &LayoutOptions::default(),
    );
    let zs: Vec<usize> = doc.pages[0].items.iter().map(|i| i.z).collect();
    let mut sorted = zs.clone();
    sorted.sort_unstable();
    assert_eq!(zs, sorted);
}

#[test]
fn text_output_has_page_numbers_and_footer() {
    let doc = layout(
        "CHECK.FRM",
        &form(CHECK_FORM),
        &FieldSource::new(),
        &LayoutOptions::default(),
    );
    let text = render_text(&doc, &rebrand());
    assert!(text.contains("Page 1 of 1"), "{text}");
    assert!(text.contains("CHECK.FRM"), "{text}");
}

#[test]
fn svg_output_is_well_formed() {
    let mut source = FieldSource::new();
    source.set_text("Vendor Name", "A&B <Synthetic>");
    let doc = layout("X", &form(CHECK_FORM), &source, &LayoutOptions::default());
    let pages = render_svg(&doc, &rebrand());
    assert_eq!(pages.len(), 1);
    assert_well_formed(&pages[0]);
    assert!(
        pages[0].contains("&amp;") && pages[0].contains("&lt;"),
        "{}",
        pages[0]
    );
    assert!(pages[0].starts_with("<svg"));
    assert!(pages[0].trim_end().ends_with("</svg>"));
    // Two pages of the paginated fixture are each well formed.
    let f = form(
        r#"{"P.FRM":{"items":[
        {"kind":"text","name":"T","text":"T","rect":{"x":1,"y":-20,"w":100,"h":16}},
        {"kind":"text","name":"B","text":"B","rect":{"x":1,"y":0,"w":100,"h":16}}]}}"#,
    );
    let two = render_svg(
        &layout("P", &f, &FieldSource::new(), &LayoutOptions::default()),
        &rebrand(),
    );
    assert_eq!(two.len(), 2);
    for page in &two {
        assert_well_formed(page);
    }
}

#[test]
fn rebrand_replaces_the_vendor_name_everywhere() {
    let r = rebrand();
    assert!(r.rule_count() >= 8);
    assert_eq!(r.apply("Peachtree Accounting"), "Figtree");
    assert_eq!(r.apply("Peachtree"), "Figtree");
    assert_eq!(r.apply("Sage Software, Inc."), "Figtree, Inc.");
    assert_eq!(r.apply("Sage"), "Figtree");
    assert_eq!(r.apply("Sausage"), "Sausage", "word boundary holds");
    assert_eq!(r.apply("www.figtree.com"), "");
}

#[test]
fn rebrand_applies_to_bound_values_and_labels() {
    let mut source = FieldSource::new();
    source.set_text("Vendor Name", "Peachtree Accounting");
    let doc = layout("X", &form(CHECK_FORM), &source, &LayoutOptions::default());
    let text = render_text(&doc, &rebrand());
    assert!(text.contains("Figtree"), "{text}");
    assert!(!text.contains("Peachtree"), "{text}");
}

#[test]
fn every_extracted_form_lays_out_and_renders() {
    let forms = load(&spec()).expect("forms");
    assert_eq!(forms.len(), 38, "the install CD holds 38 forms");
    let rebrand = rebrand();
    for (name, form) in &forms {
        let doc = layout(name, form, &FieldSource::new(), &LayoutOptions::default());
        assert!(!doc.pages.is_empty(), "{name} laid out no page");
        let text = render_text(&doc, &rebrand);
        assert!(!text.trim().is_empty(), "{name} rendered no text");
        let svg = render_svg(&doc, &rebrand);
        assert!(!svg.is_empty(), "{name} rendered no SVG");
        assert!(
            !text.to_lowercase().contains("peachtree"),
            "{name} still names the vendor"
        );
    }
}
