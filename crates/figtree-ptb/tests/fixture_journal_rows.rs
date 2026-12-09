//! The row amount rule, checked against two backups taken either side of one
//! posting in the reference.
//!
//! The plain journal entry of 4321.09 between two accounts is the only
//! difference the posting made to `JRNLROW.DAT`, so it pins the encoding down
//! without trusting the decoder to grade itself. The fixtures are local only
//! and never published, so the test reports that it checked nothing when they
//! are absent.
use figtree_ptb::Ptb;

fn cached(name: &str) -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let path = std::path::PathBuf::from(home)
        .join(".cache/figtree-ptb-local")
        .join(name);
    path.is_file().then_some(path)
}

fn sides(path: &std::path::Path) -> (i64, i64) {
    let backup = Ptb::open(path).expect("opens");
    let rows = backup.journal_rows().expect("rows");
    let debit: i64 = rows.iter().filter(|r| !r.credit).map(|r| r.cents).sum();
    let credit: i64 = rows.iter().filter(|r| r.credit).map(|r| r.cents).sum();
    (debit, credit)
}

/// Every transaction whose rows land on both sides must balance to the cent.
/// An invoice or a receipt posts one leg on a general-ledger row and the other
/// on a subledger row, whose figure these rows do not carry, so those
/// transactions are one-sided here by construction and are left alone.
fn assert_each_two_sided_transaction_balances(path: &std::path::Path) {
    let backup = Ptb::open(path).expect("opens");
    let rows = backup.journal_rows().expect("rows");
    let mut trx: std::collections::BTreeMap<u32, (i64, i64)> = Default::default();
    for row in &rows {
        let entry = trx.entry(row.transaction).or_default();
        if row.credit {
            entry.1 += row.cents;
        } else {
            entry.0 += row.cents;
        }
    }
    for (transaction, (debit, credit)) in trx {
        if debit > 0 && credit > 0 {
            assert_eq!(debit, credit, "transaction {transaction} does not balance");
        }
    }
}

#[test]
fn the_reference_trial_balance_comes_back_out_of_the_rows() {
    let (Some(before), Some(after)) = (cached("SYNTH4.ptb"), cached("SYNTH5.ptb")) else {
        eprintln!("fixtures not in the cache; nothing checked");
        return;
    };

    let (debit, credit) = sides(&before);
    assert!(debit > 0, "no debit row decoded at all");
    assert!(credit > 0, "no credit row decoded at all");
    assert_each_two_sided_transaction_balances(&before);

    // One journal of 4321.09 was posted between the two backups, so each side
    // grows by that figure and by nothing else.
    let (debit_after, credit_after) = sides(&after);
    assert_eq!(debit_after - debit, 432_109);
    assert_eq!(credit_after - credit, 432_109);
    assert_each_two_sided_transaction_balances(&after);
}
