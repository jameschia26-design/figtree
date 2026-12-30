//! Report engine tests: layout, GL detail, trial balance and statements.
use figtree_core::account::{AccountType, Chart};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use figtree_reports::{
    balance_sheet, general_ledger, income_and_retained_earnings, income_statement,
    trial_balance_report, Align, Cell, Column, LedgerHeading, Line, Report, ReportError,
};
use uuid::Uuid;

fn amount(s: &str) -> Cents {
    Cents::from_str_amount(s).expect("amount")
}

fn post(mut entry: JournalEntry) -> JournalEntry {
    entry.posted = true;
    entry
}

fn entry(
    date: &str,
    period: Period,
    reference: &str,
    description: &str,
    rows: Vec<JournalRow>,
) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: date.into(),
        period,
        reference: reference.into(),
        description: description.into(),
        reversing: false,
        rows,
        posted: false,
    }
}

fn line_with<'a>(lines: &'a [String], needle: &str) -> &'a str {
    lines
        .iter()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("no line containing {needle:?}:\n{}", lines.join("\n")))
}

fn income_cells(report: &Report, label: &str) -> Vec<String> {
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

fn company() -> Chart {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1000", "Synthetic Cash", AccountType::Cash),
        (
            "1200",
            "Synthetic Receivables",
            AccountType::AccountsReceivable,
        ),
        ("2000", "Synthetic Payables", AccountType::AccountsPayable),
        ("3000", "Synthetic Capital", AccountType::EquityDoesntClose),
        (
            "3100",
            "Synthetic Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("4000", "Synthetic Sales", AccountType::Income),
        ("5000", "Synthetic Cost of Sales", AccountType::CostOfSales),
        ("6000", "Synthetic Rent", AccountType::Expenses),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    chart
}

fn period() -> Period {
    Period::new(2026, 12)
}

fn trading_entries() -> Vec<JournalEntry> {
    let p = period();
    vec![
        post(entry(
            "12/01/26",
            p,
            "J1",
            "Owner funding",
            vec![
                JournalRow::debit("1000", "Owner funding", amount("10000.00")),
                JournalRow::credit("3000", "Owner funding", amount("10000.00")),
            ],
        )),
        post(entry(
            "12/10/26",
            p,
            "J2",
            "Credit sale",
            vec![
                JournalRow::debit("1200", "Credit sale", amount("1250.00")),
                JournalRow::credit("4000", "Credit sale", amount("1250.00")),
            ],
        )),
        post(entry(
            "12/15/26",
            p,
            "J3",
            "Cost of goods sold",
            vec![
                JournalRow::debit("5000", "Cost of goods sold", amount("500.00")),
                JournalRow::credit("1000", "Cost of goods sold", amount("500.00")),
            ],
        )),
        post(entry(
            "12/20/26",
            p,
            "J4",
            "Rent",
            vec![
                JournalRow::debit("6000", "Rent", amount("300.00")),
                JournalRow::credit("1000", "Rent", amount("300.00")),
            ],
        )),
    ]
}

#[test]
fn money_column_pads_to_fixed_width() {
    let columns = vec![Column {
        title: "Amount".into(),
        width: 12,
        align: Align::Right,
        money: true,
    }];
    let mut report = Report::new(vec!["SYNTHETIC PARITY FIXTURE".into()], columns);
    for value in ["5.00", "1250.00", "1234567.89"] {
        report.row(vec![Cell::amount(amount(value))]);
    }
    let page = report.render_text();
    let body: Vec<&String> = page.lines[page.lines.len() - 3..].iter().collect();
    assert!(body[0].ends_with("5.00"), "{:?}", body[0]);
    assert_eq!(body[0].chars().count(), 12);
    assert!(body[1].ends_with("1,250.00"), "{:?}", body[1]);
    assert_eq!(body[1].chars().count(), 12);
    assert!(body[2].ends_with("1,234,567.89"), "{:?}", body[2]);
    assert_eq!(body[2].chars().count(), 12);
}

#[test]
fn general_ledger_runs_the_balance_from_the_opening_figure() {
    let chart = company();
    let entries = vec![
        post(entry(
            "11/05/26",
            Period::new(2026, 11),
            "N1",
            "Prior funding",
            vec![
                JournalRow::debit("1000", "Prior funding", amount("4000.00")),
                JournalRow::credit("3000", "Prior funding", amount("4000.00")),
            ],
        )),
        post(entry(
            "12/01/26",
            period(),
            "J2",
            "December funding",
            vec![
                JournalRow::debit("1000", "December funding", amount("6000.00")),
                JournalRow::credit("3000", "December funding", amount("6000.00")),
            ],
        )),
        post(entry(
            "12/12/26",
            period(),
            "J3",
            "Cash sale",
            vec![
                JournalRow::debit("1000", "Cash sale", amount("1000.00")),
                JournalRow::credit("4000", "Cash sale", amount("1000.00")),
            ],
        )),
    ];
    let report = general_ledger(
        LedgerHeading {
            company: "SYNTHETIC PARITY FIXTURE",
            period_label: "For the Period Dec 2026",
            period_start: "12/1/26",
            period_end: "12/31/26",
        },
        &chart,
        &entries,
        period(),
        false,
    );
    let lines = report.render_text().lines;
    assert!(line_with(&lines, "Beginning Balance").ends_with("4,000.00"));
    assert!(line_with(&lines, "December funding").ends_with("10,000.00"));
    assert!(line_with(&lines, "Cash sale").ends_with("11,000.00"));
    assert!(line_with(&lines, "Ending Balance").ends_with("11,000.00"));
}

#[test]
fn general_ledger_omits_accounts_without_activity() {
    let chart = company();
    let entries = trading_entries();
    let quiet = general_ledger(
        LedgerHeading {
            company: "SYNTHETIC PARITY FIXTURE",
            period_label: "For the Period Dec 2026",
            period_start: "12/1/26",
            period_end: "12/31/26",
        },
        &chart,
        &entries,
        period(),
        false,
    );
    assert!(!quiet.render_text().lines.iter().any(|l| l.contains("3100")));
    let verbose = general_ledger(
        LedgerHeading {
            company: "SYNTHETIC PARITY FIXTURE",
            period_label: "For the Period Dec 2026",
            period_start: "12/1/26",
            period_end: "12/31/26",
        },
        &chart,
        &entries,
        period(),
        true,
    );
    assert!(verbose
        .render_text()
        .lines
        .iter()
        .any(|l| l.contains("3100")));
}

#[test]
fn trial_balance_refuses_unbalanced_journals() {
    let chart = company();
    let bad = vec![post(entry(
        "12/31/26",
        period(),
        "BAD",
        "Out of balance",
        vec![
            JournalRow::debit("1000", "Out of balance", amount("100.00")),
            JournalRow::credit("4000", "Out of balance", amount("90.00")),
        ],
    ))];
    assert_eq!(
        trial_balance_report(
            "SYNTHETIC PARITY FIXTURE",
            "As of Dec 31, 2026",
            &chart,
            &bad
        )
        .unwrap_err(),
        ReportError::Unbalanced(amount("10.00"))
    );
}

#[test]
fn trial_balance_totals_each_side() {
    let chart = company();
    let report = trial_balance_report(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &chart,
        &trading_entries(),
    )
    .expect("balanced");
    let lines = report.render_text().lines;
    let totals = line_with(&lines, "Total:");
    assert!(totals.contains("11,250.00"), "{totals}");
    assert_eq!(totals.matches("11,250.00").count(), 2, "{totals}");
}

#[test]
fn balance_sheet_carries_earnings_and_balances() {
    let chart = company();
    let report = balance_sheet(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &chart,
        &trading_entries(),
    )
    .expect("balanced sheet");
    let lines = report.render_text().lines;
    let assets = line_with(&lines, "Total Assets");
    assert!(assets.ends_with("10,450.00"), "{assets}");
    assert!(line_with(&lines, "Net Income").contains("450.00"));
    assert!(line_with(&lines, "Total Capital").ends_with("10,450.00"));
    // Capture p-128 stops at Total Capital, so no grand total is printed.
    assert!(!lines
        .iter()
        .any(|line| line.contains("Total Liabilities & Equity")));
}

#[test]
fn income_statement_reports_net_income() {
    let chart = company();
    let report = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "For the Year Ended Dec 31, 2026",
        &chart,
        &trading_entries(),
        period(),
    );
    let lines = report.render_text().lines;
    // The amount is followed by its percent of revenue (capture p-416).
    assert!(line_with(&lines, "Total Revenues").contains("1,250.00"));
    assert!(line_with(&lines, "Total Cost of Sales").contains("500.00"));
    assert!(line_with(&lines, "Total Expenses").contains("300.00"));
    assert!(line_with(&lines, "Net Income").contains("450.00"));
}

#[test]
fn the_income_statement_splits_the_month_from_the_fiscal_year_to_date() {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1000", "Cash", AccountType::Cash),
        ("4000", "Sales", AccountType::Income),
        ("4100", "Service Revenue", AccountType::Income),
        ("5000", "Materials", AccountType::CostOfSales),
        ("6000", "Rent", AccountType::Expenses),
        ("6100", "Supplies", AccountType::Expenses),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    let sale = |date: &str, period: Period, account: &str, text: &str| {
        post(entry(
            date,
            period,
            text,
            text,
            vec![
                JournalRow::debit("1000", text, amount(text)),
                JournalRow::credit(account, text, amount(text)),
            ],
        ))
    };
    let expense = |date: &str, period: Period, account: &str, text: &str| {
        post(entry(
            date,
            period,
            text,
            text,
            vec![
                JournalRow::debit(account, text, amount(text)),
                JournalRow::credit("1000", text, amount(text)),
            ],
        ))
    };
    let entries = vec![
        sale("12/10/25", Period::new(2025, 12), "4000", "999.00"),
        sale("02/10/26", Period::new(2026, 2), "4100", "300.00"),
        expense("02/11/26", Period::new(2026, 2), "6000", "50.00"),
        expense("02/12/26", Period::new(2026, 2), "5000", "20.00"),
        sale("06/10/26", Period::new(2026, 6), "4000", "800.00"),
        sale("06/11/26", Period::new(2026, 6), "4100", "120.00"),
        expense("06/12/26", Period::new(2026, 6), "5000", "150.00"),
        expense("06/13/26", Period::new(2026, 6), "6000", "200.00"),
        expense("06/14/26", Period::new(2026, 6), "6100", "30.00"),
        entry(
            "06/15/26",
            Period::new(2026, 6),
            "UNPOSTED",
            "Unposted",
            vec![
                JournalRow::debit("1000", "Unposted", amount("1,000.00")),
                JournalRow::credit("4000", "Unposted", amount("1,000.00")),
            ],
        ),
        sale("07/10/26", Period::new(2026, 7), "4000", "700.00"),
        expense("07/11/26", Period::new(2026, 7), "6000", "400.00"),
    ];
    let report = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "For June 30, 2026",
        &chart,
        &entries,
        Period::new(2026, 6),
    );
    let check = |label: &str, current: &str, current_pct: &str, ytd: &str, ytd_pct: &str| {
        let cells = income_cells(&report, label);
        assert_eq!(cells[1], current, "{label} current month");
        assert_eq!(cells[2], current_pct, "{label} current month percent");
        assert_eq!(cells[3], ytd, "{label} year to date");
        assert_eq!(cells[4], ytd_pct, "{label} year to date percent");
    };
    check("Sales", "800.00", "86.95", "800.00", "65.57");
    check("Service Revenue", "120.00", "13.04", "420.00", "34.42");
    check("Total Revenues", "920.00", "100.00", "1,220.00", "100.00");
    check("Materials", "150.00", "16.30", "170.00", "13.93");
    check("Total Cost of Sales", "150.00", "16.30", "170.00", "13.93");
    check("Gross Profit", "770.00", "83.69", "1,050.00", "86.06");
    check("Rent", "200.00", "21.73", "250.00", "20.49");
    check("Supplies", "30.00", "3.26", "30.00", "2.45");
    check("Total Expenses", "230.00", "25.00", "280.00", "22.95");
    check("Net Income", "540.00", "58.69", "770.00", "63.11");
}

#[test]
fn an_income_statement_with_no_current_month_revenue_prints_zero_percents() {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1000", "Cash", AccountType::Cash),
        ("4000", "Sales", AccountType::Income),
        ("5000", "Materials", AccountType::CostOfSales),
        ("6000", "Rent", AccountType::Expenses),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    let entries = vec![
        post(entry(
            "03/15/26",
            Period::new(2026, 3),
            "PRIOR",
            "Sales",
            vec![
                JournalRow::debit("1000", "Sales", amount("1,000.00")),
                JournalRow::credit("4000", "Sales", amount("1,000.00")),
            ],
        )),
        entry(
            "06/15/26",
            Period::new(2026, 6),
            "UNPOSTED",
            "Unposted sale",
            vec![
                JournalRow::debit("1000", "Unposted sale", amount("200.00")),
                JournalRow::credit("4000", "Unposted sale", amount("200.00")),
            ],
        ),
        post(entry(
            "07/10/26",
            Period::new(2026, 7),
            "FUTURE",
            "Future sale",
            vec![
                JournalRow::debit("1000", "Future sale", amount("300.00")),
                JournalRow::credit("4000", "Future sale", amount("300.00")),
            ],
        )),
        post(entry(
            "06/20/26",
            Period::new(2026, 6),
            "RENT",
            "Rent",
            vec![
                JournalRow::debit("6000", "Rent", amount("500.00")),
                JournalRow::credit("1000", "Rent", amount("500.00")),
            ],
        )),
    ];
    let report = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "For June 30, 2026",
        &chart,
        &entries,
        Period::new(2026, 6),
    );
    let check = |label: &str, current: &str, current_pct: &str, ytd: &str, ytd_pct: &str| {
        let cells = income_cells(&report, label);
        assert_eq!(cells[1], current, "{label} current month");
        assert_eq!(cells[2], current_pct, "{label} current month percent");
        assert_eq!(cells[3], ytd, "{label} year to date");
        assert_eq!(cells[4], ytd_pct, "{label} year to date percent");
    };
    check("Sales", "0.00", "0.00", "1,000.00", "100.00");
    check("Total Revenues", "0.00", "0.00", "1,000.00", "100.00");
    check("Materials", "0.00", "0.00", "0.00", "0.00");
    check("Total Cost of Sales", "0.00", "0.00", "0.00", "0.00");
    check("Gross Profit", "0.00", "0.00", "1,000.00", "100.00");
    check("Rent", "500.00", "0.00", "500.00", "50.00");
    check("Total Expenses", "500.00", "0.00", "500.00", "50.00");
    check("Net Income", "-500.00", "0.00", "500.00", "50.00");
}

#[test]
fn the_combined_income_and_retained_statement_keeps_its_rows_distinct() {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1000", "Cash", AccountType::Cash),
        (
            "3100",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("4000", "Sales", AccountType::Income),
        ("6000", "Rent", AccountType::Expenses),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    let entries = vec![
        post(entry(
            "12/10/25",
            Period::new(2025, 12),
            "OPENING",
            "Opening retained earnings",
            vec![
                JournalRow::debit("1000", "Opening", amount("200.00")),
                JournalRow::credit("3100", "Opening", amount("200.00")),
            ],
        )),
        post(entry(
            "02/10/26",
            Period::new(2026, 2),
            "SALE-1",
            "Sale",
            vec![
                JournalRow::debit("1000", "Sale", amount("1,000.00")),
                JournalRow::credit("4000", "Sale", amount("1,000.00")),
            ],
        )),
        post(entry(
            "06/10/26",
            Period::new(2026, 6),
            "SALE-2",
            "Sale",
            vec![
                JournalRow::debit("1000", "Sale", amount("400.00")),
                JournalRow::credit("4000", "Sale", amount("400.00")),
            ],
        )),
        post(entry(
            "06/12/26",
            Period::new(2026, 6),
            "RENT",
            "Rent",
            vec![
                JournalRow::debit("6000", "Rent", amount("100.00")),
                JournalRow::credit("1000", "Rent", amount("100.00")),
            ],
        )),
    ];
    let report = income_and_retained_earnings(
        "SYNTHETIC PARITY FIXTURE",
        "For the Twelve Months Ending June 30, 2026",
        &chart,
        &entries,
        Period::new(2026, 6),
    );
    let check = |label: &str, current: &str, ytd: &str| {
        let cells = income_cells(&report, label);
        assert_eq!(cells[1], current, "{label} current month");
        assert_eq!(cells[3], ytd, "{label} year to date");
    };
    check("Total Revenues", "400.00", "1,400.00");
    check("Net Income", "300.00", "1,300.00");
    // Retained earnings keeps its own beginning/ending balances in both columns,
    // distinct from the income rows' selected month and year to date.
    check("Beginning Retained Earnings", "200.00", "200.00");
    check("Ending Retained Earnings", "1,500.00", "1,500.00");
}

#[test]
fn ending_retained_earnings_stops_at_the_selected_period() {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1000", "Cash", AccountType::Cash),
        (
            "3100",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("4000", "Sales", AccountType::Income),
    ] {
        chart
            .add(Chart::new_account(number, description, kind))
            .expect("account");
    }
    let receipt = |date: &str, period: Period, account: &str, value: &str| {
        post(entry(
            date,
            period,
            "SYN",
            "Synthetic",
            vec![
                JournalRow::debit("1000", "Synthetic", amount(value)),
                JournalRow::credit(account, "Synthetic", amount(value)),
            ],
        ))
    };
    let entries = vec![
        receipt("12/10/25", Period::new(2025, 12), "3100", "200.00"),
        receipt("02/10/26", Period::new(2026, 2), "4000", "1,000.00"),
        receipt("06/10/26", Period::new(2026, 6), "4000", "400.00"),
        receipt("07/10/26", Period::new(2026, 7), "4000", "700.00"),
        receipt("01/10/27", Period::new(2027, 1), "4000", "50.00"),
    ];
    for (month, net_income, ending) in [(6, "1,400.00", "1,600.00"), (7, "2,100.00", "2,300.00")] {
        let report = income_and_retained_earnings(
            "SYNTHETIC PARITY FIXTURE",
            "Synthetic period",
            &chart,
            &entries,
            Period::new(2026, month),
        );
        assert_eq!(income_cells(&report, "Net Income")[3], net_income);
        for column in [1, 3] {
            assert_eq!(
                income_cells(&report, "Beginning Retained Earnings")[column],
                "200.00"
            );
            assert_eq!(
                income_cells(&report, "Ending Retained Earnings")[column],
                ending
            );
        }
    }
}

#[test]
fn a_loss_drives_retained_earnings_negative() {
    let chart = company();
    let entries = vec![
        post(entry(
            "01/10/26",
            Period::new(2026, 1),
            "L0",
            "Prior year loss",
            vec![
                JournalRow::debit("3100", "Prior year loss", amount("200.00")),
                JournalRow::credit("1000", "Prior year loss", amount("200.00")),
            ],
        )),
        post(entry(
            "12/01/26",
            period(),
            "L1",
            "Owner funding",
            vec![
                JournalRow::debit("1000", "Owner funding", amount("1000.00")),
                JournalRow::credit("3000", "Owner funding", amount("1000.00")),
            ],
        )),
        post(entry(
            "12/20/26",
            period(),
            "L2",
            "Loss-making expense",
            vec![
                JournalRow::debit("6000", "Loss-making expense", amount("1500.00")),
                JournalRow::credit("1000", "Loss-making expense", amount("1500.00")),
            ],
        )),
    ];
    let report = balance_sheet(
        "SYNTHETIC PARITY FIXTURE",
        "As of Dec 31, 2026",
        &chart,
        &entries,
    )
    .expect("balanced sheet");
    let lines = report.render_text().lines;
    assert!(line_with(&lines, "3100").ends_with("-200.00"));
    assert!(line_with(&lines, "Net Income").ends_with("-1,500.00"));
    assert!(line_with(&lines, "Total Capital").ends_with("-700.00"));
    assert!(line_with(&lines, "Total Assets").ends_with("-700.00"));
    let statement = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "For the Year Ended Dec 31, 2026",
        &chart,
        &entries,
        period(),
    );
    assert!(line_with(&statement.render_text().lines, "Net Income").contains("-1,500.00"));
}

#[test]
fn statements_use_the_reference_headings() {
    // spec/goldens/balance-sheet.json and income-statement.json.
    let chart = company();
    let entries = trading_entries();
    let income = income_statement(
        "SYNTHETIC PARITY FIXTURE",
        "December 2026",
        &chart,
        &entries,
        period(),
    );
    let text = income.render_text().lines.join("\n");
    for heading in [
        "Revenues",
        "Total Revenues",
        "Cost of Sales",
        "Total Cost of Sales",
        "Gross Profit",
        "Expenses",
        "Net Income",
    ] {
        assert!(
            text.contains(heading),
            "income statement is missing {heading}"
        );
    }
    let sheet = balance_sheet(
        "SYNTHETIC PARITY FIXTURE",
        "December 31, 2026",
        &chart,
        &entries,
    )
    .expect("balanced");
    let text = sheet.render_text().lines.join("\n");
    for heading in [
        "ASSETS",
        "Current Assets",
        "Total Assets",
        "LIABILITIES AND CAPITAL",
        "Current Liabilities",
        "Total Liabilities",
        "Capital",
        "Total Capital",
    ] {
        assert!(text.contains(heading), "balance sheet is missing {heading}");
    }
}

#[test]
fn the_zero_amount_tick_leaves_quiet_accounts_out_of_the_trial_balance() {
    use figtree_core::account::{AccountType, Chart};
    use figtree_core::money::Cents;
    let mut chart = Chart::default();
    chart
        .add(Chart::new_account(
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ))
        .expect("account");
    chart
        .add(Chart::new_account("4000", "Sales", AccountType::Income))
        .expect("account");
    let entries: Vec<figtree_core::journal::JournalEntry> = Vec::new();
    let full =
        figtree_reports::trial_balance_report("ACME", "As of Dec 31, 2026", &chart, &entries)
            .expect("report");
    let quiet = figtree_reports::trial_balance_report_with(
        "ACME",
        "As of Dec 31, 2026",
        &chart,
        &entries,
        false,
    )
    .expect("report");
    let full_rows = full.lines.len();
    let quiet_rows = quiet.lines.len();
    assert!(full_rows > quiet_rows, "the tick adds the quiet accounts");
    let _ = Cents::ZERO;
}
