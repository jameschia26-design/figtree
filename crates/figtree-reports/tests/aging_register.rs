//! Aged receivables and the payroll register.
use figtree_core::arap::{aging, Date, Document, Party, Terms};
use figtree_core::money::Cents;
use figtree_reports::{
    aged_report, aged_report_detail, payroll_register, AgedDetailRow, RegisterRow,
};

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

#[test]
fn aged_report_puts_each_document_in_the_right_bucket() {
    let customer = Party::new("Synthetic Buyer", Terms::net(30));
    let as_of = Date::parse("2026-12-31").unwrap();
    let docs = vec![
        // due 2026-12-20 -> current (not yet 31 days past due)
        Document::new(
            customer.id,
            Date::parse("2026-11-20").unwrap(),
            &Terms::net(30),
            cents(10_000),
        ),
        // due 2026-11-01 -> 60 days past due
        Document::new(
            customer.id,
            Date::parse("2026-10-02").unwrap(),
            &Terms::net(30),
            cents(20_000),
        ),
    ];
    let report = aging(&docs, std::slice::from_ref(&customer), as_of);
    let out = aged_report("Synthetic Co", "Aged Receivables", "12/31/26", &report);
    assert_eq!(out.titles[1], "Aged Receivables");
    assert_eq!(out.lines.len(), 2); // one party row plus the total
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("Synthetic Buyer"));
    assert!(text.contains("100.00"));
    assert!(text.contains("200.00"));
    assert!(text.contains("300.00"));
}

#[test]
fn payroll_register_totals_every_money_column() {
    let rows = vec![
        RegisterRow {
            code: "E001".into(),
            name: "Synthetic One".into(),
            gross: cents(300_000),
            employee_cpf: cents(60_000),
            employer_cpf: cents(51_000),
            sdl: cents(1_125),
            other_deductions: cents(2_000),
            net_pay: cents(237_500),
        },
        RegisterRow {
            code: "E002".into(),
            name: "Synthetic Two".into(),
            gross: cents(200_000),
            employee_cpf: cents(40_000),
            employer_cpf: cents(34_000),
            sdl: cents(1_125),
            other_deductions: Cents::ZERO,
            net_pay: cents(160_000),
        },
    ];
    let out = payroll_register("Synthetic Co", "12/31/26", &rows);
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("5,000.00")); // gross total
    assert!(text.contains("850.00")); // employer CPF total
    assert!(text.contains("3,975.00")); // net pay total
    assert!(text.contains("22.50")); // SDL total
    assert!(text.contains("2 employees") || text.contains("Synthetic Two"));
}

#[test]
fn an_empty_register_still_prints_its_totals() {
    let out = payroll_register("Synthetic Co", "01/31/27", &[]);
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("Payroll Register"));
    assert!(text.contains("Total"));
}

#[test]
fn the_aged_report_uses_the_reference_wording_and_columns() {
    let vendor = Party::new("Synthetic Vendor One", Terms::net(30));
    let as_of = Date::parse("2026-12-31").unwrap();
    let docs = vec![Document::new(
        vendor.id,
        Date::parse("2026-12-06").unwrap(),
        &Terms::net(30),
        cents(50_000),
    )];
    let report = aging(&docs, std::slice::from_ref(&vendor), as_of);
    let out = aged_report(
        "SYNTHETIC PARITY FIXTURE",
        "Aged Payables",
        "Dec 31, 2026",
        &report,
    );
    let heads: Vec<&str> = out.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        heads,
        [
            "Name",
            "Invoice/CM #",
            "0 - 30",
            "31 - 60",
            "61 - 90",
            "Over 90 days",
            "Amount Due"
        ]
    );
    assert!(out
        .titles
        .iter()
        .any(|t| t.starts_with("Filter Criteria includes")));
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("Report Total"), "{text}");
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn the_detail_format_prints_the_bill_number_and_the_party_subtotal() {
    let vendor = Party::new("Synthetic Vendor One", Terms::net(30));
    let as_of = Date::parse("2026-12-31").unwrap();
    let docs = vec![Document::new(
        vendor.id,
        Date::parse("2026-12-06").unwrap(),
        &Terms::net(30),
        cents(50_000),
    )];
    let report = aging(&docs, std::slice::from_ref(&vendor), as_of);
    let row = AgedDetailRow {
        id: "SYN-V1".into(),
        name: "Synthetic Vendor One".into(),
        number: "B-1".into(),
        buckets: report.rows[0].buckets,
        total: report.rows[0].total,
    };
    let out = aged_report_detail(
        "SYNTHETIC PARITY FIXTURE",
        "Aged Payables",
        "Dec 31, 2026",
        "Vendor ID",
        &[row],
    );
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("SYN-V1"), "{text}");
    assert!(text.contains("B-1"), "{text}");
    assert!(text.contains("Synthetic Vendor One"), "{text}");
    assert!(text.contains("500.00"), "{text}");
    assert!(text.contains("Report Total"), "{text}");
    // detail line, name line, party subtotal, report total
    assert_eq!(out.lines.len(), 4);
    // the reference stacks the party name, contact and telephone under the ID
    assert_eq!(out.extra_header.len(), 3);
    assert_eq!(out.columns[0].title, "Vendor ID");
}
