//! The vendor ledger reproduces the reference's own capture
//! (p-226-vendor-ledgers.png) for the fixture bill B-1.
use figtree_core::money::Cents;
use figtree_reports::{party_ledger, LedgerRow};

#[test]
fn the_vendor_ledger_shows_the_bill_as_a_credit_and_carries_the_balance() {
    let rows = vec![LedgerRow {
        party_id: "SYN-V1".into(),
        party_name: "Synthetic Vendor One".into(),
        date: "12/12/26".into(),
        reference: "B-1".into(),
        kind: "PJ".into(),
        debit: Cents::ZERO,
        credit: Cents::from_cents(50_000),
        balance: Cents::from_cents(50_000),
    }];
    let out = party_ledger(
        "SYNTHETIC PARITY FIXTURE",
        "Vendor Ledgers",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &rows,
    );
    let heads: Vec<&str> = out.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        heads,
        [
            "Vendor ID",
            "Date",
            "Trans No",
            "Type",
            "Paid",
            "Debit Amt",
            "Credit Amt",
            "Balance"
        ]
    );
    let text = out.render_text().lines.join("\n");
    assert!(text.contains("Synthetic Vendor One"), "{text}");
    assert!(text.contains("B-1") && text.contains("PJ"), "{text}");
    assert!(text.contains("Report Total"), "{text}");
    assert_eq!(text.matches("500.00").count(), 4, "{text}");
}
