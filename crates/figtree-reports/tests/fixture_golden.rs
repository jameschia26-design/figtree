//! The fixture company's figures, as captured from the reference
//! (`spec/goldens/balance-sheet.json` and `income-statement.json`).
use figtree_core::account::{AccountType, Chart};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use figtree_reports::{
    balance_sheet, balance_sheet_with_budget, general_ledger, gl_account_summary, income_statement,
    journal_report, retained_earnings, statement_of_cash_flow, statement_of_changes, Cell,
    JournalLineRow, LedgerHeading, Line,
};
use uuid::Uuid;

fn amount(s: &str) -> Cents {
    Cents::from_str_amount(s).expect("amount")
}

fn fixture_chart() -> Chart {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("1500", "Property and Equipment", AccountType::FixedAssets),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        ("3920", "Paid-In Capital", AccountType::EquityDoesntClose),
        (
            "3910",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("4000", "Professional Fees", AccountType::Income),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    chart
}

fn posted(date: &str, reference: &str, rows: Vec<JournalRow>) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: date.into(),
        period: Period::new(2026, 12),
        reference: reference.into(),
        description: String::new(),
        reversing: false,
        rows,
        posted: true,
    }
}

/// The three entries posted in the reference on 2026-12-06, in the same order.
fn fixture_entries() -> Vec<JournalEntry> {
    vec![
        posted(
            "12/05/26",
            "GJ1",
            vec![
                JournalRow::debit("1010", "", amount("5000.00")),
                JournalRow::credit("3920", "", amount("5000.00")),
            ],
        ),
        posted(
            "12/10/26",
            "GJ2",
            vec![
                JournalRow::debit("1100", "", amount("1250.00")),
                JournalRow::credit("4000", "", amount("1250.00")),
            ],
        ),
        posted(
            "12/15/26",
            "GJ3",
            vec![
                JournalRow::debit("1500", "", amount("2000.00")),
                JournalRow::credit("1010", "", amount("2000.00")),
            ],
        ),
    ]
}

fn income_cells(report: &figtree_reports::Report, label: &str) -> Vec<String> {
    report
        .lines
        .iter()
        .find_map(|line| {
            let cells = match line {
                Line::Row(cells) | Line::Subtotal(cells) | Line::Total(cells) => cells,
            };
            let first = match cells.first()? {
                Cell::Text(text) => text.trim(),
                Cell::Amount(_) => return None,
            };
            (first == label).then(|| {
                cells
                    .iter()
                    .map(|cell| match cell {
                        Cell::Text(text) => text.clone(),
                        Cell::Amount(cents) => cents.display(),
                    })
                    .collect()
            })
        })
        .unwrap_or_else(|| panic!("no income statement row {label:?}"))
}

fn figure(report: &figtree_reports::Report, label: &str) -> String {
    let page = report.render_text();
    let line = page
        .lines
        .iter()
        .find(|l| l.trim_start().starts_with(label))
        .unwrap_or_else(|| {
            panic!(
                "no line starting with {label:?}:\n{}",
                page.lines.join("\n")
            )
        });
    let numbers: Vec<&str> = line
        .split_whitespace()
        .filter(|w| w.contains('.') || w.contains(','))
        .collect();
    // A row may carry a percent beside the amount; the amount comes first.
    numbers.first().copied().unwrap_or("").to_string()
}

#[test]
fn the_fixture_balance_sheet_matches_the_captured_figures() {
    let report = balance_sheet(
        "SYNTHETIC PARITY FIXTURE",
        "December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
    )
    .expect("balances");
    for (label, expected) in [
        ("Total Current Assets", "4,250.00"),
        ("Total Property and Equipment", "2,000.00"),
        ("Total Other Assets", "0.00"),
        ("Total Assets", "6,250.00"),
        ("Total Liabilities", "0.00"),
        ("Net Income", "1,250.00"),
        ("Total Capital", "6,250.00"),
    ] {
        assert_eq!(figure(&report, label), expected, "{label}");
    }
}

#[test]
fn the_fixture_income_statement_matches_the_captured_figures() {
    let report = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "For the Twelve Months Ending December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
    );
    for (label, current, current_pct, ytd, ytd_pct) in [
        ("Total Revenues", "1,250.00", "100.00", "1,250.00", "100.00"),
        ("Total Cost of Sales", "0.00", "0.00", "0.00", "0.00"),
        ("Gross Profit", "1,250.00", "100.00", "1,250.00", "100.00"),
        ("Total Expenses", "0.00", "0.00", "0.00", "0.00"),
        ("Net Income", "1,250.00", "100.00", "1,250.00", "100.00"),
    ] {
        let cells = income_cells(&report, label);
        assert_eq!(cells[1], current, "{label} current month");
        assert_eq!(cells[2], current_pct, "{label} current month percent");
        assert_eq!(cells[3], ytd, "{label} year to date");
        assert_eq!(cells[4], ytd_pct, "{label} year to date percent");
    }
}

#[test]
fn the_fixture_trial_balance_matches_the_captured_rows() {
    // spec/goldens/trial-balance.json
    let report = figtree_reports::trial_balance_report(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
    )
    .expect("balanced");
    let page = report.render_text();
    for line in &page.lines {
        for (account, figure) in [
            ("1010", "3,000.00"),
            ("1100", "1,250.00"),
            ("1500", "2,000.00"),
            ("3920", "5,000.00"),
            ("4000", "1,250.00"),
        ] {
            if line.contains(account) && line.contains("Cash")
                || line.trim_start().starts_with(account)
            {
                assert!(line.contains(figure), "{account} line reads {line:?}");
            }
        }
    }
    assert_eq!(page.lines[0].trim(), "SYNTHETIC PARITY FIXTURE");
    let total = page
        .lines
        .iter()
        .find(|l| l.contains("Total:"))
        .expect("total line");
    assert_eq!(
        total.matches("6,250.00").count(),
        2,
        "total reads {total:?}"
    );
    assert!(page.lines[1].contains("General Ledger Trial Balance"));
    let header = page
        .lines
        .iter()
        .find(|l| l.contains("Account ID"))
        .expect("header");
    for column in ["Account Description", "Debit Amt", "Credit Amt"] {
        assert!(header.contains(column), "header reads {header:?}");
    }
}

#[test]
fn the_general_ledger_prints_the_captured_closing_balances() {
    use figtree_reports::{general_ledger, LedgerHeading};
    let report = general_ledger(
        LedgerHeading {
            company: "SYNTHETIC PARITY FIXTURE",
            period_label: "For the Period From Dec 1, 2026 to Dec 31, 2026",
            period_start: "12/01/26",
            period_end: "12/31/26",
        },
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
        true,
    );
    let page = report.render_text();
    let text = page.lines.join("\n");
    // Capture p-250: cash 5,000 in and 2,000 out leaves 3,000; this fixture's
    // receivables posting is 1,250 rather than the reference's 1,000 plus 1,250;
    // equipment 2,000; capital 5,000.
    assert!(text.contains("3,000.00"), "{text}");
    assert!(text.contains("1,250.00"), "{text}");
    assert!(text.contains("2,000.00"), "{text}");
    assert!(text.contains("5,000.00"), "{text}");
    assert!(
        text.contains("Ending Balance"),
        "each account ends with an ending balance row"
    );
    assert!(text.contains("Filter Criteria includes:"), "{text}");
    // Capture p-250 prints GJ1 and GJ3 in the Jnl column, not a bare GJ.
    assert!(text.contains("GJ1"), "{text}");
    assert!(text.contains("GJ3"), "{text}");
}

#[test]
fn the_audit_trail_prints_the_captured_header_and_rows() {
    use figtree_reports::{audit_trail, AuditLine};
    let lines = vec![
        AuditLine {
            at: "12/05/26 9:10 AM".into(),
            action: "Add".into(),
            subject: "Maintain Chart of Accounts".into(),
            detail: "1000".into(),
        },
        AuditLine {
            at: "12/05/26 9:16 AM".into(),
            action: "Add".into(),
            subject: "General Journal Entry".into(),
            detail: "1,250.00".into(),
        },
    ];
    let page = audit_trail(
        "SYNTHETIC PARITY FIXTURE",
        "Dec 5, 2026",
        "Dec 5, 2026",
        &lines,
    )
    .render_text();
    let text = page.lines.join("\n");
    assert!(text.contains("Audit Trail Report"), "{text}");
    assert!(
        text.contains("For the Period From Dec 5, 2026 to Dec 5, 2026"),
        "{text}"
    );
    assert!(
        text.contains("Filter Criteria includes: 1) All Actions."),
        "{text}"
    );
    for heading in [
        "Date",
        "Time",
        "User Name",
        "Action",
        "Window Name",
        "Transaction ID",
        "Transaction Reference",
        "Amount",
    ] {
        assert!(text.contains(heading), "missing {heading}: {text}");
    }
    assert!(text.contains("Not Available"), "{text}");
    assert!(text.contains("9:10 AM"), "{text}");
}

#[test]
fn the_trial_balance_prints_the_captured_page() {
    use figtree_reports::trial_balance_report;
    let page = trial_balance_report(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
    )
    .expect("trial balance")
    .render_text();
    let text = page.lines.join("\n");
    assert!(text.contains("General Ledger Trial Balance"), "{text}");
    assert!(text.contains("As of Dec 31, 2026"), "{text}");
    assert!(
        text.contains("Filter Criteria includes: Report order is by ID."),
        "{text}"
    );
    assert!(text.contains("Account Description"), "{text}");
    assert!(text.contains("Debit Amt"), "{text}");
    assert!(text.contains("Credit Amt"), "{text}");
    assert!(text.contains("Total:"), "{text}");
    assert!(text.contains("5,000.00"), "{text}");
    assert!(text.contains("6,250.00"), "{text}");
    // An unused side prints blank, so no row ends with a bare zero amount.
    assert!(
        !text.lines().any(|line| line.trim_end().ends_with(" 0.00")),
        "{text}"
    );
}

#[test]
fn the_general_journal_prints_the_captured_page() {
    use figtree_reports::{journal_report, JournalLineRow};
    let rows = vec![
        JournalLineRow {
            date: "12/5/26".into(),
            account_id: "1010".into(),
            account_description: "Cash on Hand".into(),
            number: "GJ1".into(),
            line_description: "Capital".into(),
            debit: amount("5000.00"),
            credit: Cents::ZERO,
        },
        JournalLineRow {
            date: "12/5/26".into(),
            account_id: "3920".into(),
            account_description: "Paid-In Capital".into(),
            number: "GJ1".into(),
            line_description: "Capital".into(),
            debit: Cents::ZERO,
            credit: amount("5000.00"),
        },
    ];
    let page = journal_report(
        "SYNTHETIC PARITY FIXTURE",
        "General Journal",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        "Reference",
        false,
        &rows,
    )
    .render_text();
    let text = page.lines.join("\n");
    assert!(
        text.contains("Report is printed with Accounts having Zero Amounts"),
        "{text}"
    );
    assert!(text.contains("Trans Description"), "{text}");
    assert!(text.contains("Debit Amt"), "{text}");
    assert!(text.contains("Credit Amt"), "{text}");
    assert_eq!(
        text.matches("GJ1").count(),
        1,
        "the reference prints the reference once per entry: {text}"
    );
}

#[test]
fn the_financial_statements_head_the_page_as_captured() {
    use figtree_reports::{balance_sheet, income_statement};
    let sheet = balance_sheet(
        "SYNTHETIC PARITY FIXTURE",
        "December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
    )
    .expect("balanced");
    let text = sheet.render_text().lines.join("\n");
    assert!(text.contains("December 31, 2026"), "{text}");
    assert!(
        !text.contains("As of"),
        "capture p-128 prints the date alone: {text}"
    );
    assert!(text.contains("LIABILITIES AND CAPITAL"), "{text}");
    assert!(text.contains("Total Capital"), "{text}");
    assert!(!text.contains("Total Liabilities & Equity"), "{text}");

    let statement = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "For the Twelve Months Ending December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
    );
    let text = statement.render_text().lines.join("\n");
    assert!(
        text.contains("For the Twelve Months Ending December 31, 2026"),
        "{text}"
    );
}

fn general_ledger_golden() -> serde_json::Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/goldens/general-ledger.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("golden")).expect("json")
}

#[test]
fn the_general_ledger_reproduces_the_captured_account_balances() {
    let golden = general_ledger_golden();
    let chart = fixture_chart();
    let entries = fixture_entries();
    let report = general_ledger(
        LedgerHeading {
            company: "SYNTHETIC PARITY FIXTURE",
            period_label: "For the Period From Dec 1, 2026 to Dec 31, 2026",
            period_start: "12/1/26",
            period_end: "12/31/26",
        },
        &chart,
        &entries,
        Period::new(2026, 12),
        false,
    );
    let headings: Vec<&str> = report.columns.iter().map(|c| c.title.as_str()).collect();
    let captured: Vec<&str> = golden["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(headings, captured);
    // Each captured account's ending balance, to the cent.
    for account in golden["rows"].as_array().unwrap() {
        let id = account["account"].as_str().unwrap();
        let number = id.split_whitespace().next().unwrap();
        let ending = account["ending"].as_str().unwrap();
        // The account id prints once, on its first line; the ending balance
        // sits further down under that same account.
        let mut current = String::new();
        let mut found = false;
        for line in &report.lines {
            if let Line::Row(cells) = line {
                // A single cell that starts with a digit is the account id;
                // the single cell under it is the description.
                if let Some(id) = cells.first().and_then(|c| text_of(Some(c))) {
                    if id.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
                        current = id;
                    }
                }
                let label = text_of(cells.get(4));
                let balance = text_of(cells.get(7));
                if current == number && label.as_deref() == Some("Ending Balance") {
                    assert_eq!(balance.as_deref(), Some(ending), "{number} ending balance");
                    found = true;
                }
            }
        }
        assert!(found, "{number} has no ending balance line");
    }
}

fn text_of(cell: Option<&Cell>) -> Option<String> {
    match cell {
        Some(Cell::Text(text)) => Some(text.clone()),
        Some(Cell::Amount(cents)) => Some(cents.display()),
        None => None,
    }
}

fn general_journal_golden() -> serde_json::Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/goldens/general-journal-report.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("golden")).expect("json")
}

#[test]
fn the_general_journal_reproduces_the_captured_totals_and_one_date_per_entry() {
    let golden = general_journal_golden();
    let chart = fixture_chart();
    let mut rows = Vec::new();
    for entry in fixture_entries() {
        let date = figtree_core::arap::Date::parse(&entry.date)
            .map(|date| date.us_short())
            .unwrap_or_else(|_| entry.date.clone());
        for row in &entry.rows {
            rows.push(JournalLineRow {
                date: date.clone(),
                account_id: row.account.clone(),
                account_description: chart
                    .get(&row.account)
                    .map(|account| account.description.clone())
                    .unwrap_or_default(),
                number: entry.reference.clone(),
                line_description: row.description.clone(),
                debit: row.debit,
                credit: row.credit,
            });
        }
    }
    let report = journal_report(
        "SYNTHETIC PARITY FIXTURE",
        "General Journal",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        "Reference",
        false,
        &rows,
    );
    let headings: Vec<&str> = report.columns.iter().map(|c| c.title.as_str()).collect();
    let captured: Vec<&str> = golden["captured"]["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(headings, captured);
    assert_eq!(
        report.titles[3],
        golden["captured"]["filter_line"].as_str().unwrap(),
        "the filter sentence"
    );
    let page = report.render_text();
    let text = page.lines.join("\n");
    // The date and reference print once per entry (capture p-143).
    assert_eq!(text.matches("12/5/26").count(), 1, "{text}");
    assert_eq!(text.matches("GJ1").count(), 1, "{text}");
    let totals: Vec<&str> = golden["captured"]["total"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert!(text.contains(totals[0]), "debit total {text}");
    assert!(text.contains(totals[1]), "credit total {text}");
}

#[test]
fn the_income_statement_carries_the_captured_column_pairs_and_percentages() {
    // spec/goldens/income-statement.json and capture p-416.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/goldens/income-statement.json"
    );
    let golden: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("golden")).expect("json");
    let report = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "For the Twelve Months Ending December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
    );
    let headings: Vec<&str> = report.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(headings, ["", "Current Month", "", "Year to Date", ""]);
    let captured: Vec<&str> = golden["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(&headings[..captured.len()], captured.as_slice());
    for (label, expected) in golden["expected_figures"].as_object().unwrap() {
        let cells = income_cells(&report, label);
        assert_eq!(
            cells[1],
            expected["current_month"].as_str().unwrap(),
            "{label} current month"
        );
        if let Some(percent) = expected.get("current_month_percent") {
            assert_eq!(
                cells[2],
                percent.as_str().unwrap(),
                "{label} current month percent"
            );
        }
        assert_eq!(
            cells[3],
            expected["year_to_date"].as_str().unwrap(),
            "{label} year to date"
        );
        if let Some(percent) = expected.get("year_to_date_percent") {
            assert_eq!(
                cells[4],
                percent.as_str().unwrap(),
                "{label} year to date percent"
            );
        }
    }
    let page = report.render_text();
    let text = page.lines.join("\n");
    // Statements print the description, not the account number.
    assert!(!text.contains("4000"), "{text}");
}

#[test]
fn the_statement_of_changes_follows_the_captured_sources_and_uses() {
    // capture p-419: a source of 5,000.00 paid-in capital, a 2,000.00 use for
    // property and equipment, and a net change of 3,000.00.
    let report = statement_of_changes(
        "SYNTHETIC PARITY FIXTURE",
        "For the twelve months ended December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
    );
    let page = report.render_text();
    let text = page.lines.join("\n");
    for heading in [
        "Sources of Working Capital",
        "Total sources",
        "Uses of working capital",
        "Total uses",
        "Net change",
        "Increase <Decrease> in Current Assets",
    ] {
        assert!(text.contains(heading), "missing {heading}: {text}");
    }
    let figure = |label: &str| {
        page.lines
            .iter()
            .find(|line| line.trim_start().starts_with(label))
            .and_then(|line| line.split_whitespace().last())
            .unwrap_or("")
            .to_string()
    };
    // This fixture's income is 1,250.00 and its paid-in capital 5,000.00, so the
    // sources total 6,250.00 against a 2,000.00 use.
    assert_eq!(figure("Total sources"), "6,250.00", "{text}");
    assert_eq!(figure("Total uses"), "(2,000.00)", "{text}");
    assert_eq!(figure("Net change"), "4,250.00", "{text}");
}

#[test]
fn the_cash_flow_statement_reproduces_the_captured_figures() {
    // capture p-420: net income 1,750.00, adjustments (1,750.00), investing
    // (2,000.00), financing 5,000.00 and a net increase in cash of 3,000.00.
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("1500", "Property and Equipment", AccountType::FixedAssets),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        ("3920", "Paid-in Capital", AccountType::EquityDoesntClose),
        ("4000", "Professional Fees", AccountType::Income),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    let entry = posted(
        "12/31/26",
        "GJ1",
        vec![
            JournalRow::debit("1010", "", amount("3,000.00")),
            JournalRow::debit("1100", "", amount("2,250.00")),
            JournalRow::debit("1500", "", amount("2,000.00")),
            JournalRow::credit("2000", "", amount("500.00")),
            JournalRow::credit("3920", "", amount("5,000.00")),
            JournalRow::credit("4000", "", amount("1,750.00")),
        ],
    );
    let report = statement_of_cash_flow(
        "SYNTHETIC PARITY FIXTURE",
        "For the Twelve Months Ended December 31, 2026",
        &chart,
        &[entry],
        Period::new(2026, 12),
    );
    let page = report.render_text();
    let text = page.lines.join("\n");
    let figure = |label: &str| {
        page.lines
            .iter()
            .find(|line| line.trim_start().starts_with(label))
            .and_then(|line| line.split_whitespace().last())
            .unwrap_or("")
            .to_string()
    };
    assert_eq!(figure("Net Income"), "1,750.00", "{text}");
    assert_eq!(figure("Total Adjustments"), "(1,750.00)", "{text}");
    assert_eq!(figure("Net Cash provided by Operations"), "0.00", "{text}");
    assert_eq!(figure("Net cash used in investing"), "(2,000.00)", "{text}");
    assert_eq!(figure("Net cash used in financing"), "5,000.00", "{text}");
    assert_eq!(
        figure("Net Increase <decrease> in cash"),
        "3,000.00",
        "{text}"
    );
    assert_eq!(
        figure("Cash Balance at End of Period"),
        "3,000.00",
        "{text}"
    );
}

#[test]
fn the_balance_sheet_with_budget_lists_every_account_and_its_budget() {
    // capture p-414: two money columns, zero accounts included.
    let mut budget = std::collections::BTreeMap::new();
    budget.insert("1100".to_string(), amount("1,000.00"));
    let report = balance_sheet_with_budget(
        "SYNTHETIC PARITY FIXTURE",
        "December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
        &budget,
    )
    .expect("balanced");
    let headings: Vec<&str> = report.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(headings, ["", "Balance", "Budget"]);
    let text = report.render_text().lines.join("\n");
    // The budgeted account prints its plan beside its balance.
    assert!(text.contains("1,000.00"), "{text}");
    // Zero-balance accounts still appear, unlike the plain sheet.
    assert!(text.contains("Property and Equipment"), "{text}");
}

#[test]
fn the_gl_account_summary_reproduces_the_captured_columns_and_totals() {
    // capture p-422: seven columns, parentheses for credit-side amounts, and a
    // Totals row whose debit and credit changes agree.
    let report = gl_account_summary(
        "SYNTHETIC PARITY FIXTURE",
        "December 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
    );
    let headings: Vec<&str> = report.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        headings,
        [
            "Account Number",
            "Account Description",
            "Beginning Balance",
            "Debit Change",
            "Credit Change",
            "Net Change",
            "Ending Balance"
        ]
    );
    let page = report.render_text();
    let text = page.lines.join("\n");
    assert!(text.contains("GL Account Summary Report"), "{text}");
    assert!(text.contains("As of December 31, 2026"), "{text}");
    // Cash: 5,000.00 in, 2,000.00 out, 3,000.00 ending; credits in parentheses.
    let cash = page
        .lines
        .iter()
        .find(|line| line.trim_start().starts_with("1010"))
        .expect("cash row");
    assert!(cash.contains("5,000.00"), "{cash}");
    assert!(cash.contains("(2,000.00)"), "{cash}");
    assert!(cash.ends_with("3,000.00"), "{cash}");
    let totals = page
        .lines
        .iter()
        .find(|line| line.contains("Totals"))
        .expect("totals row");
    assert!(totals.contains("8,250.00"), "{totals}");
    assert!(totals.contains("(8,250.00)"), "{totals}");
}

#[test]
fn the_retained_earnings_statement_reproduces_the_captured_figures() {
    // capture p-423: beginning 0.00, net income 1,750.00, dividends 0.00 and an
    // ending balance of 1,750.00.
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        ("3920", "Paid-in Capital", AccountType::EquityDoesntClose),
        (
            "3910",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("4000", "Professional Fees", AccountType::Income),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    let entry = posted(
        "12/31/26",
        "GJ1",
        vec![
            JournalRow::debit("1010", "", amount("1,750.00")),
            JournalRow::credit("4000", "", amount("1,750.00")),
        ],
    );
    let report = retained_earnings(
        "SYNTHETIC PARITY FIXTURE",
        "For the Twelve Months Ending December 31, 2026",
        &chart,
        &[entry],
        Period::new(2026, 12),
    );
    let page = report.render_text();
    let figure = |label: &str| {
        page.lines
            .iter()
            .find(|line| line.trim_start().starts_with(label))
            .and_then(|line| line.split_whitespace().last())
            .unwrap_or("")
            .to_string()
    };
    assert_eq!(figure("Beginning Retained Earnings"), "0.00");
    assert_eq!(figure("Net Income"), "1,750.00");
    // Ending Retained Earnings carries the same figure as the capture.
    let ending = page
        .lines
        .iter()
        .find(|line| line.trim_start().starts_with("Ending Retained Earnings"))
        .expect("ending line");
    assert!(ending.ends_with("1,750.00"), "{ending}");
}

/// Capture p-526: current month and year to date, this year beside last year.
#[test]
fn the_two_year_income_statement_prints_four_money_columns() {
    let report = figtree_reports::income_statement_two_years(
        "SYNTHETIC PARITY FIXTURE",
        2026,
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
    );
    assert_eq!(figure(&report, "Total Revenues"), "1,250.00");
    assert_eq!(figure(&report, "Gross Profit"), "1,250.00");
    assert_eq!(figure(&report, "Net Income"), "1,250.00");
    let page = report.render_text();
    let header = page.lines.join("\n");
    for title in [
        "Current Month",
        "This Year",
        "Last Year",
        "Year to Date",
        "For the Twelve Months Ending December 31, 2026",
    ] {
        assert!(header.contains(title), "{title} missing:\n{header}");
    }
}

/// Captures p-527 and p-528: actual, budget 1, its variance, budget 2, its own.
#[test]
fn the_two_budget_statements_print_five_columns_and_their_variances() {
    let chart = fixture_chart();
    let entries = fixture_entries();
    let budgets = std::collections::BTreeMap::new();
    for year_to_date in [false, true] {
        let report = figtree_reports::income_statement_two_budgets(
            "SYNTHETIC PARITY FIXTURE",
            year_to_date,
            &chart,
            &entries,
            Period::new(2026, 12),
            &budgets,
            &budgets,
        );
        let header = report.render_text().lines.join("\n");
        let word = if year_to_date {
            "Current Year"
        } else {
            "Current Month"
        };
        for title in [
            word,
            "Actual",
            "Budget 1",
            "Budget 2",
            "Variance",
            "Compared with Budget 1  and Budget 2",
        ] {
            assert!(header.contains(title), "{title} missing:\n{header}");
        }
        assert_eq!(figure(&report, "Total Revenues"), "1,250.00");
        assert_eq!(figure(&report, "Net Income"), "1,250.00");
    }
}

/// Capture p-529: budget beside last year, each variance with a percentage.
#[test]
fn the_period_statement_compares_budget_and_last_year_with_percentages() {
    let report = figtree_reports::income_statement_budget_last_year(
        "SYNTHETIC PARITY FIXTURE",
        &fixture_chart(),
        &fixture_entries(),
        Period::new(2026, 12),
        &std::collections::BTreeMap::new(),
    );
    let page = report.render_text();
    let header = page.lines.join("\n");
    for title in [
        "Period Income Statement",
        "Compared with Budget and Last Year",
        "Variance",
        "Percent",
        "Change from",
        "Last Year",
    ] {
        assert!(header.contains(title), "{title} missing:\n{header}");
    }
    assert_eq!(figure(&report, "Total Revenues"), "1,250.00");
    // No budget and no last-year posting: both variances equal the actual.
    let revenues = page
        .lines
        .iter()
        .find(|line| line.trim_start().starts_with("Total Revenues"))
        .cloned()
        .unwrap();
    assert!(revenues.contains("-1,250.00"), "{revenues}");
}

/// Capture p-430: last year, this year, adjustments, ending balance, reference.
#[test]
fn the_working_trial_balance_prints_the_captured_columns() {
    let report = figtree_reports::working_trial_balance(
        "SYNTHETIC PARITY FIXTURE",
        "Dec 31, 2026",
        &fixture_chart(),
        &fixture_entries(),
        2026,
    );
    let page = report.render_text();
    let header = page.lines.join("\n");
    for title in [
        "Last FY Bal",
        "Current Bal",
        "Debit Adj",
        "Credit Adj",
        "End Bal",
        "Reference",
    ] {
        assert!(header.contains(title), "{title} missing:\n{header}");
    }
    assert!(header.contains("Cash on Hand"), "{header}");
    assert!(
        !header.contains("Professional Fees"),
        "only balance sheet accounts print:\n{header}"
    );
}

/// Capture p-429: the empty budget report prints its own message.
#[test]
fn the_budget_report_prints_the_no_data_message_when_nothing_is_budgeted() {
    let report = figtree_reports::budget_report(
        "SYNTHETIC PARITY FIXTURE",
        &fixture_chart(),
        Period::new(2026, 12),
        &std::collections::BTreeMap::new(),
    );
    let page = report.render_text();
    let text = page.lines.join("\n");
    assert!(text.contains("This report contains no data."), "{text}");
    assert!(text.contains("Budget Name:"), "{text}");
}

/// Captures p-427 and p-428: a line per period end, the over amount and its
/// percentage, and a sub total for each account.
#[test]
fn the_account_variance_prints_the_captured_columns_and_sub_totals() {
    for dual in [false, true] {
        let report = figtree_reports::account_variance(
            "SYNTHETIC PARITY FIXTURE",
            dual,
            &fixture_chart(),
            &fixture_entries(),
            2026,
            &std::collections::BTreeMap::new(),
        );
        let page = report.render_text();
        let text = page.lines.join("\n");
        for title in [
            "Period End",
            "Actual Amount",
            "Budget Amount",
            "Over Amount",
            "Over Percent",
            "Sub Total",
            "The Variance Calculation is Actual - Budget.",
        ] {
            assert!(text.contains(title), "{title} missing:\n{text}");
        }
        if dual {
            assert!(text.contains("Account Variance - Dual Budgets"), "{text}");
            assert!(text.contains("Over 2 Amount"), "{text}");
        } else {
            assert!(text.contains("Account Variance"), "{text}");
        }
    }
}

fn day(text: &str) -> figtree_core::arap::Date {
    figtree_core::arap::Date::parse(text).expect("date")
}

/// Capture p-431: nothing was posted on the one day the report covers.
#[test]
fn the_transaction_detail_is_empty_on_a_day_without_postings() {
    let report = figtree_reports::transaction_detail(
        "SYNTHETIC PARITY FIXTURE",
        day("2026-12-07"),
        day("2026-12-07"),
        &fixture_entries(),
    );
    let page = report.render_text();
    let text = page.lines.join("\n");
    for title in [
        "For the Period From Dec 7, 2026 to Dec 7, 2026",
        "This report contains no data.",
        "Transaction Detail Report",
        "Transaction Type",
        "Reference",
        "Amount",
        "All Transaction Types",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(!text.contains("General Journal"), "{text}");
}

/// The rows are the posted transactions of the range the heading names, both
/// ends included, in date order however each date was written.
#[test]
fn the_transaction_detail_lists_each_posted_transaction_of_its_range_once() {
    let entry = |date: &str, reference: &str, dollars: &str| {
        posted(
            date,
            reference,
            vec![
                JournalRow::debit("1010", "", amount(dollars)),
                JournalRow::credit("4000", "", amount(dollars)),
            ],
        )
    };
    let mut draft = entry("12/20/26", "UNPOSTED", "99.00");
    draft.posted = false;
    let entries = [
        entry("1/2/2027", "LAST", "6.00"),
        entry("2027-01-03", "AFTER", "99.00"),
        entry("12/9/26", "NINTH", "2.00"),
        entry("not a date", "UNREADABLE", "99.00"),
        entry("13/40/26", "IMPOSSIBLE", "99.00"),
        draft,
        entry("2026-12-10", "TENTH-B", "4.00"),
        entry("12/10/26", "TENTH-A", "3.00"),
        entry("Dec 31, 2026", "YEAR-END", "5.00"),
        entry("11/30/26", "FIRST", "1.00"),
        entry("11/29/2026", "BEFORE", "99.00"),
    ];
    let rows = |from: &str, to: &str| -> (String, Vec<String>) {
        let report = figtree_reports::transaction_detail(
            "SYNTHETIC PARITY FIXTURE",
            day(from),
            day(to),
            &entries,
        );
        let lines = report.render_text().lines;
        let rows = lines
            .iter()
            .filter(|line| line.contains("General Journal"))
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        (lines.join("\n"), rows)
    };

    let (text, listed) = rows("2026-11-30", "2027-01-02");
    assert!(
        text.contains("For the Period From Nov 30, 2026 to Jan 2, 2027"),
        "{text}"
    );
    assert!(!text.contains("This report contains no data."), "{text}");
    assert_eq!(
        listed,
        [
            "11/30/26 General Journal FIRST 1.00",
            "12/9/26 General Journal NINTH 2.00",
            "12/10/26 General Journal TENTH-A 3.00",
            "12/10/26 General Journal TENTH-B 4.00",
            "12/31/26 General Journal YEAR-END 5.00",
            "1/2/27 General Journal LAST 6.00",
        ],
        "{text}"
    );

    // A one-day range covers that day.
    let (text, listed) = rows("2026-12-09", "2026-12-09");
    assert_eq!(listed, ["12/9/26 General Journal NINTH 2.00"], "{text}");
}

/// Capture p-437: the customer's documents with the remaining amount and the
/// report total.
#[test]
fn the_management_detail_prints_the_captured_columns_and_total() {
    let rows = vec![
        figtree_reports::lists::ManagementRow {
            id: "SYN-C1".into(),
            name: "Synthetic Customer".into(),
            extra: "555-0100".into(),
            balance: amount("2,500.00"),
            credit_limit: Some(amount("5,000.00")),
            number: "INV-1".into(),
            terms: "Net 30 Days".into(),
            due: "1/5/27".into(),
            remaining: amount("1,000.00"),
        },
        figtree_reports::lists::ManagementRow {
            id: "SYN-C1".into(),
            name: "Synthetic Customer".into(),
            extra: "555-0100".into(),
            balance: amount("2,500.00"),
            credit_limit: Some(amount("5,000.00")),
            number: "INV-2".into(),
            terms: "Net 30 Days".into(),
            due: "2/5/27".into(),
            remaining: amount("1,500.00"),
        },
    ];
    let report = figtree_reports::lists::management_detail(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        true,
        &rows,
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Customer Management Detail",
        "Credit Limit",
        "Current Balance",
        "Invoice No.",
        "Date Due",
        "Amount Remaining",
        "Days to Pay",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("2,500.00"), "{text}");
    assert!(text.contains("Unpaid"), "{text}");
}

/// Capture p-440: a party line, its transactions, a sub total and the report
/// total.
#[test]
fn the_transaction_history_prints_a_sub_total_per_party_and_a_report_total() {
    let rows = vec![figtree_reports::lists::HistoryRow {
        id: "SYN-C1".into(),
        name: "Synthetic Customer".into(),
        number: "INV-1".into(),
        transaction: "Invoice".into(),
        trans_no: "INV-1".into(),
        date: "12/6/26".into(),
        amount: amount("1,000.00"),
    }];
    let report = figtree_reports::lists::transaction_history(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        true,
        &rows,
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Customer Transaction History",
        "Transaction",
        "Trans No.",
        "Report Total",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("SYN-C1"), "{text}");
    assert!(text.matches("1,000.00").count() >= 2, "{text}");
}
