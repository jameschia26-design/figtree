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
fn every_row_names_its_account() {
    let Some(after) = cached("SYNTH6.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let backup = Ptb::open(&after).expect("opens");
    let rows = backup.journal_rows().expect("rows");
    let mut pairs: Vec<(u32, String, i64, bool)> = rows
        .iter()
        .map(|r| {
            (
                r.transaction,
                r.account.clone().unwrap_or_default(),
                r.cents,
                r.credit,
            )
        })
        .collect();
    pairs.sort();
    // The two journals this project posted, and the first one the company came
    // with: 1010 against 3920 for the capital, then 3920 against 4000 for the
    // probe that settled the amount encoding.
    assert!(pairs.contains(&(1, "1010".into(), 500_000, false)));
    assert!(pairs.contains(&(1, "3920".into(), 500_000, true)));
    assert!(pairs.contains(&(12, "3920".into(), 12_345, false)));
    assert!(pairs.contains(&(12, "4000".into(), 12_345, true)));
    // And no row is left without an account in this file.
    assert!(
        rows.iter().all(|r| r.account.is_some()),
        "a row's id was not in the chart's number index"
    );
}

#[test]
fn a_journal_header_carries_the_rows_that_balance_it() {
    let Some(after) = cached("SYNTH6.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let backup = Ptb::open(&after).expect("opens");
    let journals = backup.journals().expect("journals");
    // The first general journal the company came with: 5000.00 of capital, one
    // account on each side. A header's own transaction link is only proven for
    // the general journals, so the check uses one of those.
    let capital = journals
        .iter()
        .find(|j| j.reference == "GJ1")
        .expect("the fixture's first general journal");
    assert_eq!(capital.totals(), (500_000, 500_000));
    let mut accounts: Vec<&str> = capital
        .rows
        .iter()
        .filter_map(|r| r.account.as_deref())
        .collect();
    accounts.sort();
    assert_eq!(accounts, ["1010", "3920"]);
}

#[test]
fn a_posted_bill_posts_both_of_its_legs() {
    let Some(after) = cached("SYNTH7.ptb") else {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    };
    let backup = Ptb::open(&after).expect("opens");
    let rows = backup.journal_rows().expect("rows");
    // The bill of 777.77 posted in the reference: the expense side lands on a
    // general-ledger row and the payable side on a five-byte subledger row, and
    // both carry the same figure, one each way.
    let pairs: Vec<(Option<String>, i64, bool)> = rows
        .iter()
        .filter(|r| r.transaction == 13)
        .map(|r| (r.account.clone(), r.cents, r.credit))
        .collect();
    assert!(
        pairs.contains(&(Some("5000".into()), 77_777, false)),
        "{pairs:?}"
    );
    assert!(
        pairs.contains(&(Some("2000".into()), 77_777, true)),
        "{pairs:?}"
    );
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
