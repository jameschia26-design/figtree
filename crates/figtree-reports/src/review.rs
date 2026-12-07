//! Internal Accounting Review.
//!
//! Fifteen checks in the reference; the ones built here are the checks whose
//! columns and wording were read off the offline captures p-305 to p-307. Each
//! check either lists what it found or says it found nothing, and the two
//! summary lines count the checks that found nothing against the ones that need
//! looking at.

use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::Date;
use figtree_core::journal::JournalEntry;
use figtree_core::money::Cents;

pub const INTRO: &str = "The Figtree Internal Accounting Review allows you to easily identify common transaction mistakes and transactions or conditions that may not adhere to Generally Accepted Accounting Principles. The Review identifies potential \u{201c}red flag\u{201d} transactions, and allows you to drill down to detail, investigate, and make corrections if necessary. The Review checks your company for up to 15 types of transactions and/or postings that represent common mistakes and items that may be identified in an audit.";
pub const DISCLAIMER: &str = "Figtree is not liable or responsible for any fines or penalties that may result from errors in your company accounting records. The Internal Accounting Review is not intended to uncover all questionable transactions.";
pub const NOTHING: &str = "No transactions have been found that meet the criteria of this check.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocKind {
    Invoice,
    Bill,
    Payment,
}

/// What the review needs to know about one invoice, bill or payment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocFact {
    pub kind: DocKind,
    pub number: String,
    pub date: Date,
    pub outstanding: Cents,
    pub account: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub title: String,
    pub columns: Vec<&'static str>,
    pub rows: Vec<Vec<String>>,
    pub explanation: &'static str,
}

impl Check {
    pub fn flagged(&self) -> bool {
        !self.rows.is_empty()
    }
}

fn balance(chart: &Chart, entries: &[JournalEntry], number: &str) -> Cents {
    let kind = chart
        .accounts()
        .iter()
        .find(|account| account.number == number)
        .map(|account| account.kind);
    let mut total = Cents::ZERO;
    for entry in entries {
        for row in &entry.rows {
            if row.account != number {
                continue;
            }
            // Debit-positive for assets and expenses, credit-positive for the rest.
            let debit_side = matches!(
                kind,
                Some(
                    AccountType::Cash
                        | AccountType::AccountsReceivable
                        | AccountType::Inventory
                        | AccountType::OtherCurrentAssets
                        | AccountType::FixedAssets
                        | AccountType::OtherAssets
                        | AccountType::CostOfSales
                        | AccountType::Expenses
                )
            );
            total += if debit_side {
                row.debit - row.credit
            } else {
                row.credit - row.debit
            };
        }
    }
    total
}

fn has_row(entry: &JournalEntry, kind: AccountType, chart: &Chart, debit: bool) -> bool {
    entry.rows.iter().any(|row| {
        let matches_kind = chart
            .accounts()
            .iter()
            .find(|account| account.number == row.account)
            .map(|account| account.kind == kind)
            .unwrap_or(false);
        matches_kind
            && if debit {
                row.debit > Cents::ZERO
            } else {
                row.credit > Cents::ZERO
            }
    })
}

/// The three posting checks: a bill must credit payables, an invoice must debit
/// receivables, a payment must credit cash.
pub fn posting_checks(chart: &Chart, entries: &[JournalEntry], docs: &[DocFact]) -> Vec<Check> {
    let find = |number: &str| entries.iter().find(|entry| entry.reference == number);
    let mut purchases = Vec::new();
    let mut sales = Vec::new();
    let mut payments = Vec::new();
    for doc in docs {
        let Some(entry) = find(&doc.number) else {
            continue;
        };
        let bad = match doc.kind {
            DocKind::Bill => !has_row(entry, AccountType::AccountsPayable, chart, false),
            DocKind::Invoice => !has_row(entry, AccountType::AccountsReceivable, chart, true),
            DocKind::Payment => !has_row(entry, AccountType::Cash, chart, false),
        };
        if !bad {
            continue;
        }
        let row = vec![
            doc.date.us_short(),
            doc.number.clone(),
            doc.account.clone(),
            doc.outstanding.display(),
            doc.account.clone(),
        ];
        match doc.kind {
            DocKind::Bill => purchases.push(row),
            DocKind::Invoice => sales.push(row),
            DocKind::Payment => payments.push(row),
        }
    }
    vec![
        Check {
            title: "Purchases or bills that do not credit an accounts payable account".to_string(),
            columns: vec!["Date", "Purchase No.", "Vendor ID", "Amount", "Account ID"],
            rows: purchases,
            explanation: "This check helps you identify purchase transactions that may credit an incorrect general ledger account type. For companies using the accrual accounting method, the Internal Accounting Review searches for purchases whose purchase journal entry does not credit an accounts payable account. Typically, purchases credit an accounts payable account.",
        },
        Check {
            title: "Sales or invoices that do not debit an accounts receivable account".to_string(),
            columns: vec!["Date", "Invoice No.", "Customer ID", "Amount", "Account ID"],
            rows: sales,
            explanation: "This check helps you identify sales transactions that may debit an incorrect general ledger account type. For companies using the accrual accounting method, the Internal Accounting Review searches for sales invoices whose sales journal entry does not debit an accounts receivable account. Typically, sales transactions debit an accounts receivable account.",
        },
        Check {
            title: "Payments or checks that do not credit a cash account".to_string(),
            columns: vec!["Date", "Check No.", "ID", "Amount", "Account ID"],
            rows: payments,
            explanation: "This check helps you identify payments that may credit an incorrect general ledger account type. The Internal Accounting Review searches for payments and time of purchase payments whose payment journal entry does not credit a cash account.",
        },
    ]
}

/// The receivable and payable accounts whose ledger balance no longer matches
/// what the aged reports would print.
pub fn subledger_checks(
    chart: &Chart,
    entries: &[JournalEntry],
    docs: &[DocFact],
    as_of: Date,
) -> Vec<Check> {
    let mut receivable = Vec::new();
    let mut payable = Vec::new();
    for account in chart.accounts() {
        let (kind, docs_kind, bucket) = match account.kind {
            AccountType::AccountsReceivable => (
                AccountType::AccountsReceivable,
                DocKind::Invoice,
                &mut receivable,
            ),
            AccountType::AccountsPayable => {
                (AccountType::AccountsPayable, DocKind::Bill, &mut payable)
            }
            _ => continue,
        };
        let _ = kind;
        let aged = docs
            .iter()
            .filter(|doc| doc.kind == docs_kind && doc.account == account.number)
            .fold(Cents::ZERO, |sum, doc| sum + doc.outstanding);
        let ledger = balance(chart, entries, &account.number);
        if ledger == aged {
            continue;
        }
        bucket.push(vec![
            account.number.clone(),
            account.description.clone(),
            ledger.display(),
            aged.display(),
            (ledger - aged).display(),
        ]);
    }
    vec![
        Check {
            title: format!(
                "Accounts receivable accounts that are out of balance with the aged receivables report - As of {}",
                as_of.us_long()
            ),
            columns: vec![
                "Account ID",
                "Account Name",
                "Account Balance",
                "Aged Receivables Balance",
                "Difference",
            ],
            rows: receivable,
            explanation: "This check alerts you that there is a discrepancy between the accounts receivable general ledger balance and the aged receivables report. For companies using the accrual accounting method, the Internal Accounting Review searches for accounts whose aged receivables and general ledger balances are not equal. Balance differences may indicate a calculation error.",
        },
        Check {
            title: format!(
                "Accounts payable accounts that are out of balance with the aged payables report - As of {}",
                as_of.us_long()
            ),
            columns: vec![
                "Account ID",
                "Account Name",
                "Account Balance",
                "Aged Payables Balance",
                "Difference",
            ],
            rows: payable,
            explanation: "This check alerts you that there is a discrepancy between the accounts payable general ledger balance and the aged payables report. For companies using the accrual accounting method, the Internal Accounting Review searches for accounts whose aged payables and general ledger balances are not equal. Balance differences may indicate a calculation error.",
        },
    ]
}

/// Transactions that touch an inactive account, which the reference flags
/// because inactive records are meant to be purged at year end.
pub fn inactive_records_check(chart: &Chart, entries: &[JournalEntry]) -> Check {
    let mut rows = Vec::new();
    for entry in entries {
        for row in &entry.rows {
            let Some(account) = chart
                .accounts()
                .iter()
                .find(|account| account.number == row.account && account.inactive)
            else {
                continue;
            };
            rows.push(vec![
                entry.date.clone(),
                entry.reference.clone(),
                "General Journal".to_string(),
                entry.id.to_string(),
                format!("GL Account - {}", account.number),
            ]);
        }
    }
    Check {
        title: "Transactions that contain inactive records".to_string(),
        columns: vec!["Date", "Ref No.", "Type", "ID", "Inactive Record Type - ID"],
        rows,
        explanation: "This check warns that you have transactions that contain inactive records. The Internal Accounting Review searches for transactions that contain inactive customers, vendors, employees, items, jobs and general ledger accounts. Since inactive records are purged at year-end close, make sure you intended these records to be inactive.",
    }
}

/// Cash accounts with no reconciliation in the period.
pub fn unreconciled_check(chart: &Chart, reconciled: &[String], from: Date, to: Date) -> Check {
    let rows: Vec<Vec<String>> = chart
        .accounts()
        .iter()
        .filter(|account| account.kind == AccountType::Cash)
        .filter(|account| !reconciled.contains(&account.number))
        .map(|account| {
            vec![
                account.number.clone(),
                account.description.clone(),
                format!("Period (From {} to {})", from.us_long(), to.us_long()),
            ]
        })
        .collect();
    Check {
        title: "Un-reconciled cash accounts".to_string(),
        columns: vec!["Account ID", "Name", "Period"],
        rows,
        explanation: "This check helps you find accounts that have not been reconciled. The Internal Accounting Review searches for cash accounts that have not been reconciled in the specified time period. Generally, accounts are reconciled every period or month to help you detect bank errors, identify uncleared checks and possible fraudulent activity.",
    }
}

/// Payment numbers that skip a value.
pub fn out_of_sequence_check(chart: &Chart, docs: &[DocFact]) -> Check {
    let mut rows = Vec::new();
    for account in chart.accounts() {
        if account.kind != AccountType::Cash {
            continue;
        }
        let mut numbers: Vec<i64> = docs
            .iter()
            .filter(|doc| doc.kind == DocKind::Payment && doc.account == account.number)
            .filter_map(|doc| {
                doc.number
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse::<i64>()
                    .ok()
            })
            .collect();
        if numbers.len() < 2 {
            continue;
        }
        numbers.sort_unstable();
        let mut missing = Vec::new();
        for pair in numbers.windows(2) {
            for gap in (pair[0] + 1)..pair[1] {
                missing.push(gap.to_string());
            }
        }
        if missing.is_empty() {
            continue;
        }
        rows.push(vec![
            account.number.clone(),
            account.description.clone(),
            missing.join(", "),
        ]);
    }
    Check {
        title: "Out of sequence checks".to_string(),
        columns: vec!["Account ID", "Account Name", "Missing Check Numbers"],
        rows,
        explanation: "This check helps you identify missing checks. The Internal Accounting Review searches for missing check numbers for all accounts from which you make payments. Checks that are out of sequence may indicate that the checks were lost, stolen, or voided.",
    }
}

/// Checks the journals themselves: entries that do not balance, entries outside
/// the chosen period, entries with no amount, and repeated document numbers.
/// Their wording is help-derived, not read off a capture.
pub fn journal_checks(entries: &[JournalEntry], from: Date, to: Date) -> Vec<Check> {
    let mut unbalanced = Vec::new();
    let mut outside = Vec::new();
    let mut empty = Vec::new();
    let mut seen: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut duplicates = Vec::new();
    for entry in entries {
        let (debit, credit) = entry.totals();
        if debit != credit {
            unbalanced.push(vec![
                entry.date.clone(),
                entry.reference.clone(),
                debit.display(),
                credit.display(),
                (debit - credit).display(),
            ]);
        }
        if let Ok(date) = Date::parse(&entry.date) {
            if date < from || date > to {
                outside.push(vec![
                    entry.date.clone(),
                    entry.reference.clone(),
                    entry.description.clone(),
                ]);
            }
        }
        if debit == Cents::ZERO && credit == Cents::ZERO {
            empty.push(vec![entry.date.clone(), entry.reference.clone()]);
        }
        *seen.entry(entry.reference.clone()).or_insert(0) += 1;
        if seen[&entry.reference] == 2 {
            duplicates.push(vec![entry.reference.clone(), "2 or more".to_string()]);
        }
    }
    vec![
        Check {
            title: "Journal entries that do not balance".to_string(),
            columns: vec!["Date", "Ref No.", "Debits", "Credits", "Difference"],
            rows: unbalanced,
            explanation: "This check lists journal entries whose debits and credits are not equal. Every posting must balance before it can be trusted.",
        },
        Check {
            title: "Transactions dated outside the selected period".to_string(),
            columns: vec!["Date", "Ref No.", "Description"],
            rows: outside,
            explanation: "This check lists transactions whose date falls outside the period chosen above, which would affect reports for another period.",
        },
        Check {
            title: "Transactions with a zero amount".to_string(),
            columns: vec!["Date", "Ref No."],
            rows: empty,
            explanation: "This check lists transactions with no value, which usually mean a posting was started and never filled in.",
        },
        Check {
            title: "Duplicate document numbers".to_string(),
            columns: vec!["Ref No.", "Occurrences"],
            rows: duplicates,
            explanation: "This check lists document numbers used more than once, which makes a transaction hard to trace.",
        },
    ]
}

/// Accounts named by a transaction that the chart does not hold, cash accounts
/// that end up negative, and entries with no lines at all.
pub fn structure_checks(chart: &Chart, entries: &[JournalEntry]) -> Vec<Check> {
    let mut missing = Vec::new();
    let mut blank = Vec::new();
    for entry in entries {
        if entry.rows.is_empty() {
            blank.push(vec![entry.date.clone(), entry.reference.clone()]);
        }
        for row in &entry.rows {
            if chart.accounts().iter().any(|a| a.number == row.account) {
                continue;
            }
            missing.push(vec![
                entry.date.clone(),
                entry.reference.clone(),
                row.account.clone(),
            ]);
        }
    }
    let mut negative = Vec::new();
    for account in chart.accounts() {
        if account.kind != AccountType::Cash {
            continue;
        }
        let balance = balance(chart, entries, &account.number);
        if balance.cents() < 0 {
            negative.push(vec![
                account.number.clone(),
                account.description.clone(),
                balance.display(),
            ]);
        }
    }
    vec![
        Check {
            title: "Transactions that name an account the chart does not hold".to_string(),
            columns: vec!["Date", "Ref No.", "Account ID"],
            rows: missing,
            explanation: "This check lists postings to an account that is not in the chart of accounts, which would leave the trial balance unable to place the amount.",
        },
        Check {
            title: "Cash accounts with a negative balance".to_string(),
            columns: vec!["Account ID", "Account Name", "Balance"],
            rows: negative,
            explanation: "This check lists cash accounts whose balance has gone below zero, which usually means a payment was recorded before its deposit.",
        },
        Check {
            title: "Transactions with no lines".to_string(),
            columns: vec!["Date", "Ref No."],
            rows: blank,
            explanation: "This check lists transactions that hold no debit or credit lines at all.",
        },
    ]
}

/// Runs every built check and returns them in the reference's order.
pub fn internal_review(
    chart: &Chart,
    entries: &[JournalEntry],
    docs: &[DocFact],
    reconciled: &[String],
    from: Date,
    to: Date,
) -> Vec<Check> {
    let mut checks = posting_checks(chart, entries, docs);
    checks.push(inactive_records_check(chart, entries));
    checks.push(unreconciled_check(chart, reconciled, from, to));
    checks.push(out_of_sequence_check(chart, docs));
    checks.extend(subledger_checks(chart, entries, docs, to));
    checks.extend(journal_checks(entries, from, to));
    checks.extend(structure_checks(chart, entries));
    checks
}

/// The two summary lines above the list.
pub fn summary(checks: &[Check]) -> (usize, usize) {
    let flagged = checks.iter().filter(|check| check.flagged()).count();
    (checks.len() - flagged, flagged)
}

/// The whole review as plain text, the way a report prints it.
pub fn internal_review_report(
    company: &str,
    checks: &[Check],
    from: Date,
    to: Date,
) -> Vec<String> {
    let (clean, flagged) = summary(checks);
    let mut lines = vec![
        "Internal Accounting Review".to_string(),
        company.to_string(),
        format!(
            "For: This Period    From: {} To: {}",
            from.us_long(),
            to.us_long()
        ),
        String::new(),
        format!("{clean} of the checks have found no transactions"),
        format!("{flagged} of the checks need to be reviewed"),
        String::new(),
        INTRO.to_string(),
        String::new(),
    ];
    for check in checks {
        lines.push(check.title.clone());
        lines.push(check.columns.join("    "));
        if check.rows.is_empty() {
            lines.push(NOTHING.to_string());
        } else {
            for row in &check.rows {
                lines.push(row.join("    "));
            }
        }
        lines.push(check.explanation.to_string());
        lines.push(String::new());
    }
    lines.push(DISCLAIMER.to_string());
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::journal::JournalRow;
    use uuid::Uuid;

    fn chart() -> Chart {
        let mut chart = Chart::default();
        for (number, description, kind) in [
            ("1010", "Cash on Hand", AccountType::Cash),
            (
                "1100",
                "Accounts Receivable",
                AccountType::AccountsReceivable,
            ),
            ("2000", "Accounts Payable", AccountType::AccountsPayable),
            ("4000", "Sales", AccountType::Income),
            ("5000", "Cost of Sales", AccountType::CostOfSales),
        ] {
            chart
                .add(Chart::new_account(number, description, kind))
                .expect("account");
        }
        chart
    }

    fn entry(reference: &str, rows: Vec<JournalRow>) -> JournalEntry {
        JournalEntry {
            id: Uuid::new_v4(),
            date: "12/06/26".to_string(),
            period: figtree_core::period::Period::new(2026, 12),
            reference: reference.to_string(),
            description: String::new(),
            reversing: false,
            rows,
            posted: true,
        }
    }

    #[test]
    fn an_invoice_that_misses_receivables_is_flagged() {
        let chart = chart();
        let entries = vec![entry(
            "1001",
            vec![
                JournalRow::debit("1010", "cash", Cents::from_cents(100)),
                JournalRow::credit("4000", "sales", Cents::from_cents(100)),
            ],
        )];
        let docs = vec![DocFact {
            kind: DocKind::Invoice,
            number: "1001".into(),
            date: Date::parse("12/6/26").expect("date"),
            outstanding: Cents::from_cents(100),
            account: "1100".into(),
        }];
        let checks = posting_checks(&chart, &entries, &docs);
        assert!(checks[1].flagged());
        assert!(!checks[0].flagged());
        assert!(checks[1].rows[0].contains(&"1001".to_string()));
    }

    #[test]
    fn a_receivable_ledger_that_disagrees_with_the_aged_report_is_flagged() {
        let chart = chart();
        let entries = vec![entry(
            "GJ1",
            vec![
                JournalRow::debit("1100", "receivable", Cents::from_cents(225_000)),
                JournalRow::credit("4000", "sales", Cents::from_cents(225_000)),
            ],
        )];
        let docs = vec![DocFact {
            kind: DocKind::Invoice,
            number: "1001".into(),
            date: Date::parse("12/1/26").expect("date"),
            outstanding: Cents::from_cents(100_000),
            account: "1100".into(),
        }];
        let checks = subledger_checks(
            &chart,
            &entries,
            &docs,
            Date::parse("12/31/26").expect("date"),
        );
        assert!(checks[0].flagged());
        assert_eq!(
            checks[0].rows[0],
            vec![
                "1100",
                "Accounts Receivable",
                "2,250.00",
                "1,000.00",
                "1,250.00"
            ]
        );
        assert!(!checks[1].flagged());
    }

    #[test]
    fn an_unreconciled_cash_account_and_a_missing_check_are_both_flagged() {
        let chart = chart();
        let from = Date::parse("12/1/26").expect("date");
        let to = Date::parse("12/31/26").expect("date");
        let check = unreconciled_check(&chart, &[], from, to);
        assert!(check.flagged());
        let check = unreconciled_check(&chart, &["1010".to_string()], from, to);
        assert!(!check.flagged());

        let payments = vec![
            DocFact {
                kind: DocKind::Payment,
                number: "CHK 1001".into(),
                date: from,
                outstanding: Cents::from_cents(100),
                account: "1010".into(),
            },
            DocFact {
                kind: DocKind::Payment,
                number: "CHK 1004".into(),
                date: from,
                outstanding: Cents::from_cents(100),
                account: "1010".into(),
            },
        ];
        let check = out_of_sequence_check(&chart, &payments);
        assert_eq!(check.rows[0][2], "1002, 1003");
    }

    #[test]
    fn a_posting_to_an_inactive_account_is_flagged() {
        let mut chart = chart();
        let mut account = Chart::new_account("1500", "Old Equipment", AccountType::FixedAssets);
        account.inactive = true;
        chart.add(account).expect("account");
        let entries = vec![entry(
            "GJ2",
            vec![
                JournalRow::debit("1500", "equipment", Cents::from_cents(5_000)),
                JournalRow::credit("1010", "cash", Cents::from_cents(5_000)),
            ],
        )];
        let check = inactive_records_check(&chart, &entries);
        assert!(check.flagged());
        assert_eq!(check.rows[0][4], "GL Account - 1500");
    }

    #[test]
    fn the_summary_counts_clean_against_flagged() {
        let chart = chart();
        let checks = internal_review(
            &chart,
            &[],
            &[],
            &[],
            Date::parse("12/1/26").expect("date"),
            Date::parse("12/31/26").expect("date"),
        );
        let (clean, flagged) = summary(&checks);
        assert_eq!(clean + flagged, checks.len());
        // Nothing posted, so only the unreconciled cash account is flagged.
        assert_eq!(flagged, 1);
        let lines = internal_review_report(
            "SYNTHETIC PARITY FIXTURE",
            &checks,
            Date::parse("12/1/26").expect("date"),
            Date::parse("12/31/26").expect("date"),
        );
        assert!(lines
            .iter()
            .any(|line| line.contains("of the checks need to be reviewed")));
    }
}

#[cfg(test)]
mod journal_check_tests {
    use super::*;
    use figtree_core::journal::{JournalEntry, JournalRow};
    use figtree_core::period::Period;

    fn entry(reference: &str, date: &str, amount: Cents) -> JournalEntry {
        JournalEntry {
            id: uuid::Uuid::new_v4(),
            date: date.to_string(),
            period: Period::new(2026, 12),
            reference: reference.to_string(),
            description: String::new(),
            reversing: false,
            posted: true,
            rows: vec![
                JournalRow {
                    account: "1100".to_string(),
                    description: String::new(),
                    debit: amount,
                    credit: Cents::ZERO,
                    job: None,
                },
                JournalRow {
                    account: "4000".to_string(),
                    description: String::new(),
                    debit: Cents::ZERO,
                    credit: amount,
                    job: None,
                },
            ],
        }
    }

    #[test]
    fn the_structure_checks_find_missing_accounts_and_blank_entries() {
        let chart = {
            let mut chart = Chart::default();
            let _ = chart.add(figtree_core::account::Chart::new_account(
                "1100",
                "Cash",
                AccountType::Cash,
            ));
            chart
        };
        let mut blank = entry("GJ-3", "2026-12-07", Cents::from_cents(50));
        blank.rows.clear();
        let good = entry("GJ-4", "2026-12-08", Cents::from_cents(20));
        let mut spend = entry("GJ-5", "2026-12-09", Cents::from_cents(80));
        spend.rows[0].debit = Cents::ZERO;
        spend.rows[0].credit = Cents::from_cents(80);
        spend.rows[1].credit = Cents::ZERO;
        spend.rows[1].debit = Cents::from_cents(80);
        let checks = structure_checks(&chart, &[blank, good, spend]);
        assert_eq!(
            checks[0].rows.len(),
            2,
            "the revenue account is not in the chart"
        );
        assert_eq!(checks[1].rows.len(), 1, "cash went negative");
        assert_eq!(checks[2].rows.len(), 1, "one entry has no lines");
    }

    #[test]
    fn a_duplicate_reference_and_a_foreign_date_are_both_listed() {
        let from = Date::parse("2026-12-01").expect("date");
        let to = Date::parse("2026-12-31").expect("date");
        let entries = vec![
            entry("GJ-1", "2026-12-05", Cents::from_cents(100)),
            entry("GJ-1", "2026-11-05", Cents::from_cents(100)),
            entry("GJ-2", "2026-12-06", Cents::ZERO),
        ];
        let checks = journal_checks(&entries, from, to);
        assert_eq!(checks.len(), 4);
        assert_eq!(checks[0].rows.len(), 0, "the entries balance");
        assert_eq!(checks[1].rows.len(), 1, "one entry is outside December");
        assert_eq!(checks[2].rows.len(), 1, "one entry has no amount");
        assert_eq!(checks[3].rows.len(), 1, "GJ-1 appears twice");
    }
}
