//! The Payroll Journal against `spec/goldens/payroll-journal-output.json`
//! (capture p-408).
use figtree_reports::{payroll_journal, PayrollJournalRow};

fn golden() -> serde_json::Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/goldens/payroll-journal-output.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("golden")).expect("json")
}

#[test]
fn an_empty_payroll_journal_prints_the_captured_heading_and_columns() {
    let golden = golden();
    let report = payroll_journal(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[],
    );
    let page = report.render_text();
    let trimmed: Vec<String> = page
        .lines
        .iter()
        .map(|line| line.trim().to_string())
        .collect();
    for title in golden["titles"].as_array().unwrap() {
        assert!(
            trimmed.contains(&title.as_str().unwrap().to_string()),
            "missing title {title}"
        );
    }
    assert!(trimmed.contains(&golden["filter"].as_str().unwrap().to_string()));
    assert!(trimmed.contains(&golden["empty_note"].as_str().unwrap().to_string()));
    let headings: Vec<&str> = report.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        headings,
        ["Date", "GL Acct ID", "Reference", "Amount as DR/CR"]
    );
    // "Employee" prints beneath "Date", as the capture shows.
    let second: Vec<String> = report.extra_header[0]
        .iter()
        .map(|cell| match cell {
            figtree_reports::Cell::Text(text) => text.clone(),
            figtree_reports::Cell::Amount(_) => String::new(),
        })
        .collect();
    assert_eq!(second[0], "Employee");
}

#[test]
fn a_checks_date_and_employee_print_once_with_its_lines_beneath() {
    let rows = vec![
        PayrollJournalRow {
            date: "12/31/26".into(),
            employee: "Synthetic Worker".into(),
            account_id: "5000".into(),
            reference: "PR-1".into(),
            debit: figtree_core::money::Cents::from_cents(300_000),
            credit: figtree_core::money::Cents::ZERO,
        },
        PayrollJournalRow {
            date: "12/31/26".into(),
            employee: "Synthetic Worker".into(),
            account_id: "2200".into(),
            reference: "PR-1".into(),
            debit: figtree_core::money::Cents::ZERO,
            credit: figtree_core::money::Cents::from_cents(240_000),
        },
    ];
    let report = payroll_journal(
        "Synthetic",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &rows,
    );
    let page = report.render_text();
    let body: Vec<&String> = page
        .lines
        .iter()
        .skip_while(|line| !line.contains("Amount as DR/CR"))
        .collect();
    let text = body
        .iter()
        .map(|line| line.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(text.matches("12/31/26").count(), 1, "{text}");
    assert_eq!(text.matches("PR-1").count(), 1, "{text}");
    assert_eq!(text.matches("Synthetic Worker").count(), 1, "{text}");
    assert!(text.contains("2,400.00"), "{text}");
    assert!(text.contains("3,000.00"), "{text}");
}
