use figtree_core::inventory::{CostingMethod, Inventory, InventoryError, Item, Qty};
use figtree_core::money::Cents;

fn units(n: i64) -> Qty {
    Qty::from_thousandths(n * 1000)
}

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

fn item(method: CostingMethod) -> Item {
    Item::new("WIDGET", "Synthetic widget", method)
}

#[test]
fn fifo_issues_span_lots_in_receipt_order() {
    let mut it = item(CostingMethod::Fifo);
    it.receive("2026-01-01", units(10), cents(100_000)).unwrap();
    it.receive("2026-01-02", units(5), cents(60_000)).unwrap();

    // 10 @ 10,000 + 2 @ 12,000.
    assert_eq!(
        it.issue("2026-01-03", units(12), None).unwrap(),
        cents(124_000)
    );
    assert_eq!(it.on_hand, units(3));
    assert_eq!(it.value, cents(36_000));
    assert_eq!(it.unit_cost(), cents(12_000));
}

#[test]
fn lifo_consumes_reverse_lot_order() {
    let mut it = item(CostingMethod::Lifo);
    it.receive("2026-01-01", units(10), cents(100_000)).unwrap();
    it.receive("2026-01-02", units(5), cents(60_000)).unwrap();

    // 5 @ 12,000 + 7 @ 10,000.
    assert_eq!(
        it.issue("2026-01-03", units(12), None).unwrap(),
        cents(130_000)
    );
    assert_eq!(it.on_hand, units(3));
    assert_eq!(it.value, cents(30_000));
    assert_eq!(it.unit_cost(), cents(10_000));
}

#[test]
fn average_keeps_exact_value_and_rounds_display() {
    let mut it = item(CostingMethod::Average);
    it.receive("2026-01-01", units(1), cents(333)).unwrap();
    it.receive("2026-01-02", units(1), cents(334)).unwrap();
    it.receive("2026-01-03", units(1), cents(334)).unwrap();
    assert_eq!(it.value, cents(1001));

    // round(1001 / 3) for display, exact 1001/3 kept in value.
    assert_eq!(it.unit_cost(), cents(334));
    assert_eq!(it.issue("2026-01-04", units(1), None).unwrap(), cents(334));
    assert_eq!(it.value, cents(667));
    assert_eq!(it.issue("2026-01-05", units(2), None).unwrap(), cents(667));
    assert_eq!(it.value, Cents::ZERO);
    assert_eq!(it.on_hand, Qty::ZERO);
}

#[test]
fn specific_issue_uses_named_lot() {
    let mut it = item(CostingMethod::Specific);
    let a = it.receive("2026-01-01", units(5), cents(50_000)).unwrap();
    let b = it.receive("2026-01-02", units(5), cents(60_000)).unwrap();
    assert_ne!(a, b);

    assert_eq!(
        it.issue("2026-01-03", units(3), Some(b)).unwrap(),
        cents(36_000)
    );
    assert_eq!(
        it.issue("2026-01-04", units(2), Some(b)).unwrap(),
        cents(24_000)
    );
    assert_eq!(it.value, cents(50_000));
    assert_eq!(it.on_hand, units(5));
}

#[test]
fn specific_lot_oversell_is_rejected() {
    let mut it = item(CostingMethod::Specific);
    let a = it.receive("2026-01-01", units(5), cents(50_000)).unwrap();
    it.receive("2026-01-02", units(5), cents(60_000)).unwrap();
    it.issue("2026-01-03", units(3), Some(a)).unwrap();

    // Stock overall is enough, but lot A only has 2 left.
    let err = it.issue("2026-01-04", units(4), Some(a)).unwrap_err();
    assert_eq!(
        err,
        InventoryError::ShortLot {
            lot: a,
            on_hand: units(2),
            requested: units(4),
        }
    );
    assert_eq!(it.on_hand, units(7));
    assert_eq!(it.value, cents(80_000));

    assert_eq!(
        it.issue("2026-01-05", units(1), Some(999)).unwrap_err(),
        InventoryError::UnknownLot(999)
    );
    assert_eq!(
        it.issue("2026-01-06", units(1), None).unwrap_err(),
        InventoryError::LotRequired
    );
}

#[test]
fn short_stock_is_rejected_without_mutation() {
    let mut it = item(CostingMethod::Fifo);
    it.receive("2026-01-01", units(2), cents(4_000)).unwrap();
    let err = it.issue("2026-01-02", units(3), None).unwrap_err();
    assert_eq!(
        err,
        InventoryError::ShortStock {
            on_hand: units(2),
            requested: units(3),
        }
    );
    assert_eq!(it.on_hand, units(2));
    assert_eq!(it.value, cents(4_000));
}

/// value = sum receipts - sum COGS, for every method, partial and full issue.
#[test]
fn valuation_matches_receipts_minus_cogs_for_all_methods() {
    for method in [
        CostingMethod::Fifo,
        CostingMethod::Lifo,
        CostingMethod::Average,
        CostingMethod::Specific,
    ] {
        let mut inv = Inventory::new();
        let mut it = item(method);
        let a = it.receive("2026-01-01", units(4), cents(1_001)).unwrap();
        let b = it.receive("2026-01-02", units(3), cents(1_003)).unwrap();
        let c = it.receive("2026-01-03", units(2), cents(1_007)).unwrap();
        inv.add(it);

        let receipts = cents(3_011);
        let (partial, rest) = if method == CostingMethod::Specific {
            let p = inv
                .issue("WIDGET", "2026-01-04", units(4), Some(a))
                .unwrap();
            let r = inv
                .issue("WIDGET", "2026-01-05", units(3), Some(b))
                .unwrap()
                + inv
                    .issue("WIDGET", "2026-01-06", units(2), Some(c))
                    .unwrap();
            (p, r)
        } else {
            let p = inv.issue("WIDGET", "2026-01-04", units(4), None).unwrap();
            let r = inv.issue("WIDGET", "2026-01-05", units(5), None).unwrap();
            (p, r)
        };

        assert_eq!(partial + rest, receipts);
        let empty = inv.valuation();
        assert_eq!(empty.qty, Qty::ZERO);
        assert_eq!(empty.value, Cents::ZERO);
        assert_eq!(empty.items[0].value, Cents::ZERO);
    }
}

/// Same invariant while stock is still on hand (partial issue only).
#[test]
fn partial_valuation_matches_receipts_minus_cogs() {
    for method in [
        CostingMethod::Fifo,
        CostingMethod::Lifo,
        CostingMethod::Average,
        CostingMethod::Specific,
    ] {
        let mut inv = Inventory::new();
        let mut it = item(method);
        let a = it.receive("2026-01-01", units(4), cents(1_001)).unwrap();
        it.receive("2026-01-02", units(3), cents(1_003)).unwrap();
        it.receive("2026-01-03", units(2), cents(1_007)).unwrap();
        inv.add(it);

        let lot = (method == CostingMethod::Specific).then_some(a);
        let sold = inv.issue("WIDGET", "2026-01-04", units(4), lot).unwrap();
        let v = inv.valuation();
        assert_eq!(v.qty, units(5));
        assert_eq!(v.value, cents(3_011) - sold);
        assert_eq!(v.items[0].value, cents(3_011) - sold);
    }
}
