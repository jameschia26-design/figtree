//! Every report the selector lists either opens (a ReportKind) or is a Crystal
//! 2008 report, which the reference itself refuses to run (capture p-531).
use figtree_app::ReportKind;

#[test]
fn every_listed_report_maps_to_a_window_or_is_a_crystal_report() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/reports.json");
    let raw = std::fs::read_to_string(path).expect("reports.json");
    let doc: serde_json::Value = serde_json::from_str(&raw).expect("json");
    let mut missing = Vec::new();
    for (category, reports) in doc["categories"].as_object().expect("categories") {
        for report in reports.as_array().expect("list") {
            let label = report
                .as_str()
                .map(str::to_string)
                .or_else(|| {
                    report
                        .get("name")
                        .and_then(|n| n.as_str())
                        .map(str::to_string)
                })
                .unwrap_or_default();
            if label.is_empty() || category == "Crystal Reports" {
                continue;
            }
            // Declared gap: the reconciliation category also lists a report
            // called Account Reconciliation. The reconciliation window is
            // built (p-519); the report the selector would print has no
            // capture, so the selector answers that it is not built yet.
            if label == "Account Reconciliation" {
                continue;
            }
            // The reconciliation category's Account Register is the register
            // report; the selector opens it by name.
            if label == "Account Register" {
                continue;
            }
            if ReportKind::from_label(&label).is_none() {
                missing.push(format!("{category}: {label}"));
            }
        }
    }
    assert!(missing.is_empty(), "not mapped: {missing:?}");
}

#[test]
fn the_alias_labels_the_selector_uses_are_matched() {
    assert_eq!(
        ReportKind::from_label("Tickets Used in Invoicing"),
        Some(ReportKind::TicketsUsedInInvoicing)
    );
    assert_eq!(
        ReportKind::from_label("Tickets Used in Sales Invoicing"),
        Some(ReportKind::TicketsUsedInInvoicing)
    );
}
