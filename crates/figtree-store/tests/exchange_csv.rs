//! The four CSV files, in the shapes a Peachtree list export already has.
//!
//! A reader that cannot carry identifiers or checksums still has to reach the
//! same figures, so the contract is checked here: a signed amount per
//! distribution, each transaction summing to zero, and a balance per account
//! that equals its own movements.
use figtree_core::account::{AccountType, Chart};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::exchange::Exchange;
use figtree_store::CompanyDb;
use uuid::Uuid;

fn filled() -> CompanyDb {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "Synthetic CSV Co",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    for (n, d, k) in [
        ("1000", "Cash", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("4000", "Sales", AccountType::Income),
    ] {
        db.add_account(&Chart::new_account(n, d, k)).unwrap();
    }
    for (date, reference, cents) in [
        ("2026-12-20", "EX1", 432_109_i64),
        ("2026-12-20", "EX2", 100_000),
    ] {
        db.save_journal(&JournalEntry {
            id: Uuid::new_v4(),
            date: date.into(),
            period: Period::new(2026, 12),
            reference: reference.into(),
            description: "synthetic sale".into(),
            reversing: false,
            rows: vec![
                JournalRow::debit("1100", "sale", Cents::from_cents(cents)),
                JournalRow::credit("4000", "sale", Cents::from_cents(cents)),
            ],
            posted: true,
        })
        .unwrap();
    }
    db
}

fn cells(line: &str) -> Vec<&str> {
    line.split(',').collect()
}

/// `-1234.56` as cents, without ever going through a float.
fn cents_of(text: &str) -> i64 {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text),
    };
    let (whole, fraction) = digits.split_once('.').expect("two decimal places");
    assert_eq!(fraction.len(), 2, "{text} is written to the cent");
    sign * (whole.parse::<i64>().unwrap() * 100 + fraction.parse::<i64>().unwrap())
}

#[test]
fn the_journal_is_one_row_per_distribution_and_each_transaction_sums_to_zero() {
    let document = Exchange::read(&filled()).unwrap();
    let text = document.journal_csv();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        cells(lines[0]),
        [
            "Date",
            "Transaction Number",
            "Account ID",
            "Description",
            "Reference",
            "Amount"
        ],
        "a reader matches these columns by name, so they must not drift"
    );
    assert_eq!(lines.len(), 5, "two transactions, two distributions each");

    // Two entries share a date, so the transaction number is what keeps them
    // apart; without it the reader would merge them into one group.
    let mut groups: std::collections::BTreeMap<&str, i64> = Default::default();
    for line in &lines[1..] {
        let row = cells(line);
        *groups.entry(row[1]).or_default() += cents_of(row[5]);
    }
    assert_eq!(groups.len(), 2, "one group per transaction");
    for (number, total) in groups {
        assert_eq!(total, 0, "transaction {number} must balance");
    }

    // Debits positive, credits negative: the sign is what tells the sides apart.
    assert!(lines.iter().any(|l| cells(l)[5] == "4321.09"));
    assert!(lines.iter().any(|l| cells(l)[5] == "-4321.09"));
}

#[test]
fn the_chart_carries_the_movement_and_the_type_in_words() {
    let document = Exchange::read(&filled()).unwrap();
    let text = document.chart_csv();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        cells(lines[0]),
        [
            "Account ID",
            "Account Description",
            "Account Type",
            "Balance"
        ]
    );
    let receivable = lines
        .iter()
        .find(|l| l.starts_with("1100,"))
        .expect("1100 is in the chart");
    assert_eq!(
        cells(receivable),
        [
            "1100",
            "Accounts Receivable",
            "Accounts Receivable",
            "5321.09"
        ],
        "both transactions land on 1100, debits only"
    );
    let sales = lines.iter().find(|l| l.starts_with("4000,")).unwrap();
    assert_eq!(cells(sales)[3], "-5321.09", "a credit reads negative");
    let cash = lines.iter().find(|l| l.starts_with("1000,")).unwrap();
    assert_eq!(cells(cash)[3], "0.00", "an untouched account is zero");
}

#[test]
fn the_party_lists_carry_no_identifier_this_build_cannot_read() {
    let document = Exchange::read(&filled()).unwrap();
    let [customers, vendors] = document.party_csvs();
    assert_eq!(customers.0, "Customer List.csv");
    assert_eq!(customers.1, "Name,Balance\n");
    assert_eq!(vendors.0, "Vendor List.csv");
    assert_eq!(vendors.1, "Name,Balance\n", "no parties in this company");

    // An ID column here would be filled with nothing, and a reader that needs an
    // identifier would drop the party. Leaving it out lets it generate its own.
    assert!(!customers.1.contains("ID"), "no invented identifier");
}

#[test]
fn the_files_land_where_the_caller_asked() {
    let document = Exchange::read(&filled()).unwrap();
    let dir = std::env::temp_dir().join(format!("figtree-csv-{}", Uuid::new_v4()));
    let written = document.write_csv_dir(&dir).unwrap();
    assert_eq!(written.len(), 4);
    for path in &written {
        let text = std::fs::read_to_string(path).unwrap();
        assert!(text.ends_with('\n'), "{path:?} ends with a newline");
        assert!(text.lines().count() >= 1, "{path:?} has a header");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_name_with_a_comma_stays_one_cell() {
    let document = Exchange::read(&filled()).unwrap();
    let mut document = document;
    document.accounts[0].description = "Cash, petty".into();
    let text = document.chart_csv();
    let line = text
        .lines()
        .find(|l| l.starts_with("1000,"))
        .expect("1000 is in the chart");
    assert_eq!(
        cells(line).len(),
        5,
        "a quoted comma splits into one extra cell, never into two rows"
    );
    assert!(line.contains("\"Cash, petty\""), "the cell is quoted");
}
