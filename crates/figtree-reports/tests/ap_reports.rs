//! Purchase Order Journal and 1099 Vendor Report, from captures p-457/p-449.
use figtree_core::money::Cents;
use figtree_reports::ap::{purchase_order_journal, vendor_1099, PoLine, VendorPayment};

fn amount(text: &str) -> Cents {
    Cents::from_str_amount(text).expect("amount")
}

#[test]
fn the_purchase_order_journal_prints_the_account_and_both_amounts() {
    let report = purchase_order_journal(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[PoLine {
            date: "12/7/2026".into(),
            account: "5000".into(),
            account_description: "Purchases".into(),
            po_number: "PO-1".into(),
            description: "Synthetic supplies".into(),
            debit: amount("500.00"),
            credit: Cents::ZERO,
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Purchase Orders Journal",
        "Account ID",
        "Account Description",
        "PO No",
        "Debit Amount",
        "Credit Amount",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("500.00"), "{text}");
}

#[test]
fn the_1099_report_prints_the_box_and_whether_the_limit_was_met() {
    let report = vendor_1099(
        "SYNTHETIC PARITY FIXTURE",
        2026,
        &[VendorPayment {
            vendor_id: "SYN-V1".into(),
            vendor: "Synthetic Vendor".into(),
            kind: "Miscellaneous".into(),
            box_number: "7".into(),
            box_description: "Nonemployee compensation".into(),
            date: "12/7/26".into(),
            transaction: "B-1".into(),
            amount: amount("600.00"),
            limit: amount("600.00"),
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "1099 Vendor Report",
        "For the Year 2026",
        "1099 Type",
        "Box Desc.",
        "Limit Met?",
        "Yes",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

#[test]
fn an_empty_1099_report_prints_the_reference_message() {
    let text = vendor_1099("SYNTHETIC PARITY FIXTURE", 2026, &[])
        .render_text()
        .lines
        .join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
}
