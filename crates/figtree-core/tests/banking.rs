//! Banking: receipts into undeposited funds, deposits, transfers and cheques.
use figtree_core::banking::{
    post_cheque, post_deposit, post_receipt, post_transfer, undeposited, undeposited_total,
    Deposit, Receipt,
};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use uuid::Uuid;

fn receipt(amount: i64, deposited: bool) -> Receipt {
    Receipt {
        id: Uuid::new_v4(),
        date: "12/02/26".into(),
        payer: "Synthetic Customer".into(),
        amount: Cents::from_cents(amount),
        deposited,
    }
}

fn period() -> Period {
    Period::new(2026, 12)
}

#[test]
fn a_receipt_goes_to_undeposited_funds_first() {
    let e = post_receipt(
        "1050",
        "1100",
        "12/02/26",
        period(),
        "R1",
        "Synthetic Customer",
        Cents::from_cents(25_000),
    )
    .unwrap();
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "1050" && r.debit.cents() == 25_000));
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "1100" && r.credit.cents() == 25_000));
}

#[test]
fn deposit_moves_the_selected_receipts_to_the_bank() {
    let a = receipt(10_000, false);
    let b = receipt(5_000, false);
    let deposit = Deposit {
        id: Uuid::new_v4(),
        date: "12/03/26".into(),
        bank_account: "1010".into(),
        reference: "DEP1".into(),
        receipts: vec![a.id, b.id],
    };
    let e = post_deposit("1050", &deposit, &[a, b], period()).unwrap();
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "1010" && r.debit.cents() == 15_000));
    assert!(e
        .rows
        .iter()
        .any(|r| r.account == "1050" && r.credit.cents() == 15_000));
    let (debit, credit) = e.totals();
    assert_eq!(debit, credit);
}

#[test]
fn an_empty_deposit_is_refused() {
    let deposit = Deposit {
        id: Uuid::new_v4(),
        date: "12/03/26".into(),
        bank_account: "1010".into(),
        reference: "DEP0".into(),
        receipts: vec![],
    };
    assert!(post_deposit("1050", &deposit, &[], period()).is_err());
}

#[test]
fn a_deposit_naming_an_unknown_receipt_is_refused() {
    let deposit = Deposit {
        id: Uuid::new_v4(),
        date: "12/03/26".into(),
        bank_account: "1010".into(),
        reference: "DEP2".into(),
        receipts: vec![Uuid::new_v4()],
    };
    assert!(post_deposit("1050", &deposit, &[receipt(100, false)], period()).is_err());
}

#[test]
fn transfers_and_cheques_balance() {
    let transfer = post_transfer(
        "1010",
        "1020",
        "12/04/26",
        period(),
        "T1",
        Cents::from_cents(70_000),
    )
    .unwrap();
    assert_eq!(transfer.totals().0, transfer.totals().1);

    let cheque = post_cheque(
        "1010",
        "6000",
        "12/05/26",
        period(),
        "C100",
        "Synthetic Vendor",
        Cents::from_cents(12_345),
    )
    .unwrap();
    assert!(cheque
        .rows
        .iter()
        .any(|r| r.account == "6000" && r.debit.cents() == 12_345));
    assert!(cheque
        .rows
        .iter()
        .any(|r| r.account == "1010" && r.credit.cents() == 12_345));
}

#[test]
fn undeposited_lists_and_totals_only_open_receipts() {
    let open = receipt(1_000, false);
    let done = receipt(9_000, true);
    let receipts = vec![open, done];
    assert_eq!(undeposited(&receipts).len(), 1);
    assert_eq!(undeposited_total(&receipts), Cents::from_cents(1_000));
}

#[test]
fn zero_amounts_are_refused_everywhere() {
    assert!(post_receipt("1050", "1100", "12/02/26", period(), "R0", "X", Cents::ZERO).is_err());
    assert!(post_transfer("1010", "1020", "12/04/26", period(), "T0", Cents::ZERO).is_err());
    assert!(post_cheque("1010", "6000", "12/05/26", period(), "C0", "X", Cents::ZERO).is_err());
}
