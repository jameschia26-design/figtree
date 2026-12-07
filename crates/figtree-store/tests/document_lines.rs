//! Item lines of an invoice or bill are part of the stored record.
use figtree_core::money::Cents;
use figtree_store::subledger::DocumentLineRecord;
use figtree_store::CompanyDb;
use uuid::Uuid;

#[test]
fn the_lines_of_a_document_are_stored_and_read_back_in_order() {
    let mut db = CompanyDb::open_memory().expect("db");
    let document_id = Uuid::new_v4();
    let line = |line_no: i64, item: &str, amount: &str| DocumentLineRecord {
        document_id,
        line_no,
        item: item.into(),
        description: "Synthetic item".into(),
        quantity: "4".into(),
        unit_price: "125.00".into(),
        amount: Cents::from_str_amount(amount).expect("amount"),
        cost: Cents::from_cents(0),
        account: "5000".into(),
    };
    db.save_document_lines(
        document_id,
        &[line(1, "SYN-1", "500.00"), line(2, "SYN-2", "250.00")],
    )
    .expect("save");
    let stored = db.document_lines().expect("read");
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].item, "SYN-1");
    assert_eq!(stored[1].line_no, 2);
    assert_eq!(stored[1].amount.cents(), 25_000);
    assert_eq!(stored[0].cost.cents(), 0);

    // Re-saving replaces the set rather than appending to it.
    db.save_document_lines(document_id, &[line(1, "SYN-3", "10.00")])
        .expect("save again");
    let stored = db.document_lines().expect("read");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].item, "SYN-3");
    assert!(db.audit_count().expect("audit") >= 2);
}
