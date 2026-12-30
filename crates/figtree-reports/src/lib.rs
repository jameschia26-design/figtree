//! Report layout engine driven by the extracted VIEW definitions.
//!
//! A VIEW gives each report its columns, widths, alignment and titles; the
//! engine adds the reference page furniture (company name, report title,
//! period line) and renders rows.
pub mod output;

use figtree_core::account::{AccountType, Chart};
use figtree_core::journal::{net, trial_balance, JournalEntry, TrialRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use serde::Deserialize;

pub mod ap;
pub mod daily;
pub mod job;
pub mod lists;
pub mod recon;
pub mod review;
pub mod tax;
pub mod tickets;

#[derive(Debug, Clone, Deserialize)]
pub struct ViewField {
    pub title: String,
    #[serde(default)]
    pub width: String,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub decimals: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct View {
    #[serde(default)]
    pub fields: Vec<ViewField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub title: String,
    pub width: usize,
    pub align: Align,
    pub money: bool,
}

impl Column {
    /// A plain column, for reports whose VIEW is not the source of the widths.
    pub fn new(title: &str, width: usize) -> Self {
        Self {
            title: title.to_string(),
            width,
            align: Align::Left,
            money: false,
        }
    }

    /// Column widths come from the VIEW; money columns are right aligned and
    /// two-decimal, matching the reference report output.
    pub fn from_view(field: &ViewField) -> Self {
        let money = matches!(field.r#type.as_str(), "REAL_2" | "DECIMAL" | "MONEY");
        let width = field
            .width
            .trim()
            .parse::<usize>()
            .unwrap_or(12)
            .clamp(4, 60);
        Self {
            title: field.title.clone(),
            width,
            align: if money { Align::Right } else { Align::Left },
            money,
        }
    }
}

/// Column set for a named VIEW, in report order.
pub fn columns(views_json: &str, name: &str) -> Vec<Column> {
    let all: std::collections::BTreeMap<String, View> =
        serde_json::from_str(views_json).unwrap_or_default();
    all.get(name)
        .map(|v| v.fields.iter().map(Column::from_view).collect())
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportPage {
    pub lines: Vec<String>,
}

/// One cell: text stays text, amounts stay exact cents until rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    Text(String),
    Amount(Cents),
}

impl Cell {
    pub fn text(s: impl Into<String>) -> Self {
        Cell::Text(s.into())
    }

    pub fn amount(c: Cents) -> Self {
        Cell::Amount(c)
    }
}

/// A body line. `Total` draws a rule above itself, as the reference does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Row(Vec<Cell>),
    Subtotal(Vec<Cell>),
    Total(Vec<Cell>),
}

/// Report model: heading lines, fixed-width columns and body lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub titles: Vec<String>,
    pub columns: Vec<Column>,
    pub lines: Vec<Line>,
    /// A second header row, as Cash Requirements prints "Vendor" under
    /// "Vendor ID".
    pub extra_header: Vec<Vec<Cell>>,
    /// A sentence printed across the page where an empty report's body would be,
    /// as the reference does with "This report contains no data."
    pub note: Option<String>,
    /// Titles that print flush left instead of centred, as a journal's filter
    /// sentence does (capture p-408).
    pub left_titles: Vec<usize>,
}

impl Report {
    pub fn new(titles: Vec<String>, columns: Vec<Column>) -> Self {
        Self {
            titles,
            columns,
            lines: Vec::new(),
            extra_header: Vec::new(),
            note: None,
            left_titles: Vec::new(),
        }
    }

    pub fn width(&self) -> usize {
        self.columns
            .iter()
            .map(|c| c.width + 1)
            .sum::<usize>()
            .saturating_sub(1)
    }

    pub fn row(&mut self, cells: Vec<Cell>) {
        self.lines.push(Line::Row(cells));
    }

    pub fn subtotal(&mut self, cells: Vec<Cell>) {
        self.lines.push(Line::Subtotal(cells));
    }

    pub fn total(&mut self, cells: Vec<Cell>) {
        self.lines.push(Line::Total(cells));
    }

    pub fn render_text(&self) -> ReportPage {
        let width = self.width();
        let centre = |text: &str| {
            let pad = width.saturating_sub(text.chars().count()) / 2;
            format!("{}{}", " ".repeat(pad), text)
        };
        let mut lines: Vec<String> = self
            .titles
            .iter()
            .enumerate()
            .map(|(index, title)| {
                if self.left_titles.contains(&index) {
                    title.clone()
                } else {
                    centre(title)
                }
            })
            .collect();
        lines.push(String::new());
        let header: Vec<Cell> = self
            .columns
            .iter()
            .map(|c| Cell::text(c.title.clone()))
            .collect();
        lines.extend(join_rows(&self.columns, &header));
        for extra in &self.extra_header {
            lines.extend(join_rows(&self.columns, extra));
        }
        lines.push("-".repeat(width));
        if let Some(note) = &self.note {
            lines.push(String::new());
            lines.push(centre(note));
            return ReportPage { lines };
        }
        for line in &self.lines {
            let (cells, rule) = match line {
                Line::Row(c) => (c, false),
                Line::Subtotal(c) => (c, false),
                Line::Total(c) => (c, true),
            };
            if rule {
                lines.push("-".repeat(width));
            }
            lines.extend(join_rows(&self.columns, cells));
        }
        ReportPage { lines }
    }
}

/// Text rendering used for tests and for the parity diff of report bodies.
pub fn render_text(
    company: &str,
    title: &str,
    period: &str,
    columns: &[Column],
    rows: &[Vec<String>],
) -> ReportPage {
    let mut report = Report::new(
        vec![company.to_string(), title.to_string(), period.to_string()],
        columns.to_vec(),
    );
    report.lines = rows
        .iter()
        .map(|r| Line::Row(r.iter().map(Cell::text).collect()))
        .collect();
    report.render_text()
}

/// One printed row may be several physical lines: the reference stacks an ID
/// over its name, and the item price list stacks ten price levels. Amounts and
/// money columns print on the first line only, as they do in the captures.
fn join_rows(columns: &[Column], cells: &[Cell]) -> Vec<String> {
    let texts: Vec<Vec<String>> = columns
        .iter()
        .enumerate()
        .map(|(i, col)| {
            let raw = match cells.get(i) {
                None => String::new(),
                Some(Cell::Amount(c)) => c.display(),
                Some(Cell::Text(t)) => t.clone(),
            };
            let text = if col.money && matches!(cells.get(i), Some(Cell::Text(_))) {
                Cents::from_str_amount(&raw)
                    .map(|c| c.display())
                    .unwrap_or(raw)
            } else {
                raw
            };
            text.split('\n').map(|part| part.to_string()).collect()
        })
        .collect();
    let height = texts.iter().map(Vec::len).max().unwrap_or(1);
    let mut lines = Vec::new();
    for line in 0..height {
        let mut out = String::new();
        for (i, (col, parts)) in columns.iter().zip(&texts).enumerate() {
            let raw = parts.get(line).cloned().unwrap_or_default();
            let fit: String = raw.chars().take(col.width).collect();
            let pad = col.width.saturating_sub(fit.chars().count());
            if i > 0 {
                out.push(' ');
            }
            match col.align {
                Align::Left => {
                    out.push_str(&fit);
                    out.push_str(&" ".repeat(pad));
                }
                Align::Right => {
                    out.push_str(&" ".repeat(pad));
                    out.push_str(&fit);
                }
            }
        }
        lines.push(out.trim_end().to_string());
    }
    lines
}

/// General Ledger Trial Balance rows shaped for the VIEW's column order.
pub fn trial_balance_rows(chart: &Chart, entries: &[JournalEntry]) -> Vec<Vec<String>> {
    trial_balance(chart, entries)
        .into_iter()
        .map(|r: TrialRow| {
            vec![
                r.account,
                r.description,
                r.debit.display(),
                r.credit.display(),
            ]
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportError {
    Unbalanced(Cents),
    BalanceSheetOutOfBalance(Cents),
}

impl std::fmt::Display for ReportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unbalanced(diff) => write!(f, "trial balance is out of balance by {diff}"),
            Self::BalanceSheetOutOfBalance(diff) => {
                write!(f, "balance sheet is out of balance by {diff}")
            }
        }
    }
}

impl std::error::Error for ReportError {}

/// Where a type is reported. Mirrors the reference statements' sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Assets,
    Liabilities,
    Equity,
    Income,
    CostOfSales,
    Expenses,
}

fn section(kind: AccountType) -> Section {
    use AccountType::*;
    match kind {
        Cash
        | AccountsReceivable
        | ReceivableRetainage
        | Inventory
        | OtherCurrentAssets
        | FixedAssets
        | AccumulatedDepreciation
        | OtherAssets => Section::Assets,
        AccountsPayable | PayableRetainage | OtherCurrentLiabilities | LongTermLiabilities => {
            Section::Liabilities
        }
        EquityDoesntClose | EquityRetainedEarnings | EquityGetsClosed => Section::Equity,
        Income => Section::Income,
        CostOfSales => Section::CostOfSales,
        Expenses => Section::Expenses,
    }
}

/// Signed balance per chart account: debits positive, credits negative.
fn chart_nets(
    chart: &Chart,
    entries: &[JournalEntry],
) -> Vec<(String, String, AccountType, Cents)> {
    chart_nets_where(chart, entries, |_| true)
}

/// Signed balance per chart account from the posted entries that match `keep`,
/// without cloning the journals to filter them.
fn chart_nets_where(
    chart: &Chart,
    entries: &[JournalEntry],
    keep: impl Fn(&JournalEntry) -> bool,
) -> Vec<(String, String, AccountType, Cents)> {
    chart
        .accounts()
        .iter()
        .map(|account| {
            let mut balance = Cents::ZERO;
            for entry in entries.iter().filter(|e| e.posted && keep(e)) {
                for row in entry.rows.iter().filter(|r| r.account == account.number) {
                    balance += net(row);
                }
            }
            (
                account.number.clone(),
                account.description.clone(),
                account.kind,
                balance,
            )
        })
        .collect()
}

/// Income less cost of sales less expenses; a loss is negative.
fn net_income(nets: &[(String, String, AccountType, Cents)]) -> Cents {
    let mut total = Cents::ZERO;
    for (_, _, kind, balance) in nets {
        if !kind.is_balance_sheet() {
            total -= *balance;
        }
    }
    total
}

/// Accounts in one section with amounts on the section's normal side.
fn section_rows(
    nets: &[(String, String, AccountType, Cents)],
    want: Section,
    credit_side: bool,
    include_zero: bool,
) -> (Vec<(String, Cents)>, Cents) {
    let mut rows = Vec::new();
    let mut total = Cents::ZERO;
    for (number, description, kind, balance) in nets {
        if section(*kind) != want {
            continue;
        }
        let amount = if credit_side { -*balance } else { *balance };
        if amount.is_zero() && !include_zero {
            continue;
        }
        total += amount;
        rows.push((format!("    {number}  {description}"), amount));
    }
    (rows, total)
}

/// Asset sub-groups in the order the reference prints them (capture p-128).
pub const ASSET_GROUPS: [&str; 3] = ["Current Assets", "Property and Equipment", "Other Assets"];
/// Liability sub-groups in the same order.
pub const LIABILITY_GROUPS: [&str; 2] = ["Current Liabilities", "Long-Term Liabilities"];

fn group_of(kind: AccountType) -> Option<&'static str> {
    use AccountType::*;
    Some(match kind {
        Cash | AccountsReceivable | ReceivableRetainage | Inventory | OtherCurrentAssets => {
            "Current Assets"
        }
        FixedAssets | AccumulatedDepreciation => "Property and Equipment",
        OtherAssets => "Other Assets",
        AccountsPayable | PayableRetainage | OtherCurrentLiabilities => "Current Liabilities",
        LongTermLiabilities => "Long-Term Liabilities",
        _ => return None,
    })
}

fn group_rows(
    nets: &[(String, String, AccountType, Cents)],
    group: &str,
    credit_side: bool,
) -> (Vec<(String, Cents)>, Cents) {
    let mut rows = Vec::new();
    let mut total = Cents::ZERO;
    for (number, description, kind, balance) in nets {
        if group_of(*kind) != Some(group) {
            continue;
        }
        let amount = if credit_side { -*balance } else { *balance };
        if amount.is_zero() {
            continue;
        }
        total += amount;
        rows.push((format!("    {number}  {description}"), amount));
    }
    (rows, total)
}

fn push_section(report: &mut Report, label: &str, rows: &[(String, Cents)], total: Cents) {
    report.row(vec![Cell::text(label)]);
    for (text, amount) in rows {
        report.row(vec![Cell::text(text.clone()), Cell::amount(*amount)]);
    }
    report.subtotal(vec![
        Cell::text(format!("Total {label}")),
        Cell::amount(total),
    ]);
    report.row(Vec::new());
}

fn statement_columns() -> Vec<Column> {
    vec![
        Column {
            title: "Account".into(),
            width: 40,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Amount".into(),
            width: 16,
            align: Align::Right,
            money: true,
        },
    ]
}

/// Trial balance with totals; refuses to render when the journals do not balance.
pub fn trial_balance_report(
    company: &str,
    as_of: &str,
    chart: &Chart,
    entries: &[JournalEntry],
) -> Result<Report, ReportError> {
    trial_balance_report_with(company, as_of, chart, entries, true)
}

/// The same report with the report window's "Include accounts with zero
/// amounts" tick (capture p-146). Unticked, an account with no balance and no
/// postings is left out.
pub fn trial_balance_report_with(
    company: &str,
    as_of: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    include_zero: bool,
) -> Result<Report, ReportError> {
    let mut debit = Cents::ZERO;
    let mut credit = Cents::ZERO;
    for entry in entries.iter().filter(|e| e.posted) {
        let (dr, cr) = entry.totals();
        debit += dr;
        credit += cr;
    }
    if debit != credit {
        return Err(ReportError::Unbalanced(debit - credit));
    }
    let columns = vec![
        Column {
            title: "Account ID".into(),
            width: 15,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Account Description".into(),
            width: 30,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Debit Amt".into(),
            width: 15,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Credit Amt".into(),
            width: 15,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "General Ledger Trial Balance".into(),
            as_of.to_string(),
            // Capture p-145 prints this line under the heading.
            "Filter Criteria includes: Report order is by ID. Report is printed in Detail Format."
                .into(),
        ],
        columns,
    );
    // Each account shows its net balance on one side, so the total is the sum
    // of the rows rather than the gross activity (capture p-145: the fixture's
    // three entries move 8,250.00 each way but the total reads 6,250.00).
    let mut debit_total = Cents::ZERO;
    let mut credit_total = Cents::ZERO;
    // The tick decides whether an account with no balance and no postings is
    // printed at all (capture p-146).
    let mut rows: Vec<(String, String, Cents)> = Vec::new();
    for account in chart.accounts() {
        let mut balance = Cents::ZERO;
        let mut posted = false;
        for entry in entries.iter().filter(|entry| entry.posted) {
            for line in &entry.rows {
                if line.account == account.number {
                    posted = true;
                    balance += net(line);
                }
            }
        }
        if balance.is_zero() && !posted && !include_zero {
            continue;
        }
        rows.push((account.number.clone(), account.description.clone(), balance));
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    for (number, description, balance) in rows {
        let debit = if balance > Cents::ZERO {
            balance
        } else {
            Cents::ZERO
        };
        let credit = if balance < Cents::ZERO {
            -balance
        } else {
            Cents::ZERO
        };
        debit_total += debit;
        credit_total += credit;
        // The unused side of a row prints blank, as capture p-145 shows.
        let side = |value: Cents| {
            if value.is_zero() {
                Cell::text("")
            } else {
                Cell::amount(value)
            }
        };
        report.row(vec![
            Cell::text(number),
            Cell::text(description),
            side(debit),
            side(credit),
        ]);
    }
    report.total(vec![
        Cell::text("Total:"),
        Cell::text(""),
        Cell::amount(debit_total),
        Cell::amount(credit_total),
    ]);
    Ok(report)
}

/// General Ledger detail for `period`, one block per account with postings.
/// The four heading strings every general ledger page carries.
#[derive(Debug, Clone, Copy)]
pub struct LedgerHeading<'a> {
    pub company: &'a str,
    pub period_label: &'a str,
    pub period_start: &'a str,
    pub period_end: &'a str,
}

pub fn general_ledger(
    heading: LedgerHeading<'_>,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
    include_zero: bool,
) -> Report {
    let columns = vec![
        money_column("Account ID", 19, Align::Left, false),
        money_column("Date", 10, Align::Left, false),
        money_column("Reference", 12, Align::Left, false),
        money_column("Jnl", 6, Align::Left, false),
        money_column("Trans Description", 30, Align::Left, false),
        money_column("Debit Amt", 12, Align::Right, true),
        money_column("Credit Amt", 12, Align::Right, true),
        money_column("Balance", 12, Align::Right, true),
    ];
    let mut report = Report::new(
        vec![
            heading.company.to_string(),
            "General Ledger".into(),
            heading.period_label.to_string(),
            "Filter Criteria includes: Report order is by ID. Report is printed with shortened \
             descriptions and in Detail Format."
                .to_string(),
        ],
        columns,
    );
    // The description of the account sits under its ID, as in capture p-250.
    report.extra_header.push(vec![
        Cell::text("Account Description"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
    ]);
    for account in chart.accounts() {
        let mut opening = Cents::ZERO;
        let mut postings: Vec<(&JournalEntry, &figtree_core::journal::JournalRow)> = Vec::new();
        for entry in entries.iter().filter(|e| e.posted) {
            for row in entry.rows.iter().filter(|r| r.account == account.number) {
                if entry.period < period {
                    opening += net(row);
                } else if entry.period == period {
                    postings.push((entry, row));
                }
            }
        }
        if opening.is_zero() && postings.is_empty() && !include_zero {
            continue;
        }
        postings
            .sort_by(|a, b| (a.0.period, a.0.date.as_str()).cmp(&(b.0.period, b.0.date.as_str())));
        report.row(vec![Cell::text(account.number.clone())]);
        report.row(vec![Cell::text(account.description.clone())]);
        report.row(vec![
            Cell::text(""),
            Cell::text(heading.period_start.to_string()),
            Cell::text(""),
            Cell::text(""),
            Cell::text("Beginning Balance"),
            Cell::text(""),
            Cell::text(""),
            money_cell(opening),
        ]);
        let mut balance = opening;
        let mut period_debit = Cents::ZERO;
        let mut period_credit = Cents::ZERO;
        for (entry, row) in postings {
            balance += net(row);
            period_debit += row.debit;
            period_credit += row.credit;
            let description = if row.description.is_empty() {
                entry.description.clone()
            } else {
                row.description.clone()
            };
            report.row(vec![
                Cell::text(""),
                Cell::text(entry.date.clone()),
                Cell::text(entry.reference.clone()),
                Cell::text(journal_code(entry)),
                Cell::text(description),
                money_cell(row.debit),
                money_cell(row.credit),
                money_cell(balance),
            ]);
        }
        report.row(vec![
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
            Cell::text("Current Period Change"),
            money_cell(period_debit),
            money_cell(period_credit),
            money_cell(balance),
        ]);
        report.row(vec![
            Cell::text(""),
            Cell::text(heading.period_end.to_string()),
            Cell::text(""),
            Cell::text(""),
            Cell::text("Ending Balance"),
            Cell::text(""),
            Cell::text(""),
            money_cell(balance),
        ]);
        report.row(Vec::new());
    }
    report
}

/// The reference's journal code for an entry: SJ for a sales invoice, PJ for a
/// vendor bill, GEN where the source journal is not recorded.
fn journal_code(entry: &JournalEntry) -> String {
    let reference = entry.reference.trim_start();
    if reference.to_ascii_uppercase().starts_with("INV") {
        "SJ".into()
    } else if reference.to_ascii_uppercase().starts_with('B') && reference.contains('-') {
        "PJ".into()
    } else if reference.to_ascii_uppercase().starts_with("GJ") {
        // The reference's Jnl column keeps the general journal's own number.
        reference.to_ascii_uppercase()
    } else {
        entry
            .reference
            .chars()
            .take(2)
            .collect::<String>()
            .to_ascii_uppercase()
    }
}

/// Balance sheet; current-period earnings sit in equity so it balances.
pub fn balance_sheet(
    company: &str,
    as_of: &str,
    chart: &Chart,
    entries: &[JournalEntry],
) -> Result<Report, ReportError> {
    let nets = chart_nets(chart, entries);
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Balance Sheet".into(),
            as_of.to_string(),
        ],
        statement_columns(),
    );
    // The reference prints fixed sub-groups inside Assets, Liabilities and
    // Capital, and only lists accounts whose balance is not zero (capture
    // p-128: Show Zero Amounts is off for this report by default).
    report.row(vec![Cell::text("ASSETS")]);
    report.row(Vec::new());
    let mut total_assets = Cents::ZERO;
    for group in ASSET_GROUPS {
        let (rows, total) = group_rows(&nets, group, false);
        push_section(&mut report, group, &rows, total);
        total_assets += total;
    }
    report.subtotal(vec![Cell::text("Total Assets"), Cell::amount(total_assets)]);
    report.row(Vec::new());
    report.row(vec![Cell::text("LIABILITIES AND CAPITAL")]);
    let mut total_liabilities = Cents::ZERO;
    for group in LIABILITY_GROUPS {
        let (rows, total) = group_rows(&nets, group, true);
        push_section(&mut report, group, &rows, total);
        total_liabilities += total;
    }
    report.subtotal(vec![
        Cell::text("Total Liabilities"),
        Cell::amount(total_liabilities),
    ]);
    let (mut equity_rows, mut total_equity) = section_rows(&nets, Section::Equity, true, false);
    let earnings = net_income(&nets);
    equity_rows.push(("    Net Income".to_string(), earnings));
    total_equity += earnings;
    push_section(&mut report, "Capital", &equity_rows, total_equity);
    // The capture ends at Total Capital, so nothing is printed after it; the
    // sheet is still refused when the two sides disagree.
    let liab_and_equity = total_liabilities + total_equity;
    if liab_and_equity != total_assets {
        return Err(ReportError::BalanceSheetOutOfBalance(
            total_assets - liab_and_equity,
        ));
    }
    Ok(report)
}

/// `<Standard> Retained Earnings`: beginning retained earnings, adjustments,
/// net income, dividends and the ending balance (capture p-423).
pub fn retained_earnings(
    company: &str,
    label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
) -> Report {
    let opening: Vec<JournalEntry> = entries
        .iter()
        .filter(|entry| entry.period.year.0 < period.year.0)
        .cloned()
        .collect();
    let opening_nets = chart_nets(chart, &opening);
    let year_nets = chart_nets(chart, &in_year(entries, period.year.0));
    let beginning = retained_balance(&opening_nets);
    let earnings = net_income(&year_nets);
    let dividends = dividends_paid(&year_nets);
    let columns = vec![
        Column {
            title: String::new(),
            width: 40,
            align: Align::Left,
            money: false,
        },
        Column {
            title: String::new(),
            width: 15,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Statement of Retained Earnings".into(),
            label.into(),
        ],
        columns,
    );
    report.row(vec![
        Cell::text("Beginning Retained Earnings"),
        Cell::amount(beginning),
    ]);
    report.row(vec![
        Cell::text("Adjustments To Date"),
        Cell::amount(Cents::ZERO),
    ]);
    report.row(vec![Cell::text("Net Income"), Cell::amount(earnings)]);
    report.subtotal(vec![
        Cell::text("Subtotal"),
        Cell::amount(beginning + earnings),
    ]);
    report.row(vec![Cell::text("Dividends Paid"), Cell::amount(dividends)]);
    report.total(vec![
        Cell::text("Ending Retained Earnings"),
        Cell::amount(beginning + earnings - dividends),
    ]);
    report
}

/// `<Standard> Income/Earnings`: the income statement followed by the retained
/// earnings lines (captures p-424 and p-425).
pub fn income_and_retained_earnings(
    company: &str,
    label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
) -> Report {
    let mut report = income_statement(company, label, chart, entries, period);
    report.titles[1] = "Statement of Income and Retained Earnings".into();
    let opening: Vec<JournalEntry> = entries
        .iter()
        .filter(|entry| entry.period.year.0 < period.year.0)
        .cloned()
        .collect();
    let opening_nets = chart_nets(chart, &opening);
    // The same year to date as the Net Income row above, so later months never
    // reach the ending balance.
    let year_nets = chart_nets_where(chart, entries, |entry| {
        entry.period.year == period.year && entry.period <= period
    });
    let beginning = retained_balance(&opening_nets);
    let earnings = net_income(&year_nets);
    let dividends = dividends_paid(&year_nets);
    let blank_percent = Cell::text("0.00");
    report.row(vec![
        Cell::text("Beginning Retained Earnings"),
        Cell::amount(beginning),
        blank_percent.clone(),
        Cell::amount(beginning),
        blank_percent.clone(),
    ]);
    report.row(vec![
        Cell::text("Adjustments To Date"),
        Cell::amount(Cents::ZERO),
        blank_percent.clone(),
        Cell::amount(Cents::ZERO),
        blank_percent.clone(),
    ]);
    report.row(vec![
        Cell::text("Dividends Paid"),
        Cell::amount(dividends),
        blank_percent.clone(),
        Cell::amount(dividends),
        blank_percent.clone(),
    ]);
    report.total(vec![
        Cell::text("Ending Retained Earnings"),
        Cell::amount(beginning + earnings - dividends),
        blank_percent.clone(),
        Cell::amount(beginning + earnings - dividends),
        blank_percent,
    ]);
    report
}

fn retained_balance(nets: &[(String, String, AccountType, Cents)]) -> Cents {
    nets.iter()
        .filter(|(_, _, kind, _)| *kind == AccountType::EquityRetainedEarnings)
        .fold(Cents::ZERO, |total, (_, _, _, balance)| {
            total + (Cents::ZERO - *balance)
        })
}

fn dividends_paid(nets: &[(String, String, AccountType, Cents)]) -> Cents {
    nets.iter()
        .filter(|(_, description, kind, _)| {
            *kind == AccountType::EquityRetainedEarnings
                && description.to_ascii_lowercase().contains("dividend")
        })
        .fold(Cents::ZERO, |total, (_, _, _, balance)| total + *balance)
}

/// `<Standard> GL Account Summary`: beginning balance, debit and credit change,
/// net change and ending balance for every account (capture p-422).
pub fn gl_account_summary(
    company: &str,
    as_of: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
) -> Report {
    let columns = vec![
        Column {
            title: "Account Number".into(),
            width: 15,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Account Description".into(),
            width: 28,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Beginning Balance".into(),
            width: 17,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Debit Change".into(),
            width: 15,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Credit Change".into(),
            width: 15,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Net Change".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Ending Balance".into(),
            width: 16,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "GL Account Summary Report".into(),
            format!("As of {as_of}"),
        ],
        columns,
    );
    let mut totals = [Cents::ZERO; 5];
    for account in chart.accounts() {
        let mut beginning = Cents::ZERO;
        let mut debit = Cents::ZERO;
        let mut credit = Cents::ZERO;
        for entry in entries.iter().filter(|entry| entry.posted) {
            for row in entry
                .rows
                .iter()
                .filter(|row| row.account == account.number)
            {
                if entry.period < period {
                    beginning += net(row);
                } else if entry.period == period {
                    debit += row.debit;
                    credit += row.credit;
                }
            }
        }
        let net_change = debit - credit;
        let ending = beginning + net_change;
        report.row(vec![
            Cell::text(account.number.clone()),
            Cell::text(account.description.clone()),
            Cell::text(paren(beginning)),
            Cell::text(paren(debit)),
            Cell::text(paren(Cents::ZERO - credit)),
            Cell::text(paren(net_change)),
            Cell::text(paren(ending)),
        ]);
        totals[0] += beginning;
        totals[1] += debit;
        totals[2] += credit;
        totals[3] += net_change;
        totals[4] += ending;
    }
    report.total(vec![
        Cell::text(""),
        Cell::text("Totals"),
        Cell::text(paren(totals[0])),
        Cell::text(paren(totals[1])),
        Cell::text(paren(Cents::ZERO - totals[2])),
        Cell::text(paren(totals[3])),
        Cell::text(paren(totals[4])),
    ]);
    report
}

/// `<Standard> Balance Sheet/Budg.`: the balance sheet side by side with the
/// budget, listing every account including the zero ones (capture p-414).
pub fn balance_sheet_with_budget(
    company: &str,
    as_of: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    budget: &std::collections::BTreeMap<String, Cents>,
) -> Result<Report, ReportError> {
    let nets = chart_nets(chart, entries);
    let columns = vec![
        Column {
            title: String::new(),
            width: 36,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Balance".into(),
            width: 15,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Budget".into(),
            width: 15,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Balance Sheet Compared with Budget".into(),
            as_of.to_string(),
        ],
        columns,
    );
    let section = |report: &mut Report, label: &str, group: &str, credit_side: bool| {
        report.row(vec![Cell::text(label)]);
        let mut total_balance = Cents::ZERO;
        let mut total_budget = Cents::ZERO;
        for (number, description, kind, balance) in &nets {
            if group_of(*kind) != Some(group) {
                continue;
            }
            let shown = if credit_side {
                Cents::ZERO - *balance
            } else {
                *balance
            };
            let planned = budget.get(number).copied().unwrap_or(Cents::ZERO);
            report.row(vec![
                Cell::text(format!("    {description}")),
                Cell::amount(shown),
                Cell::amount(planned),
            ]);
            total_balance += shown;
            total_budget += planned;
        }
        report.subtotal(vec![
            Cell::text(format!("Total {label}")),
            Cell::amount(total_balance),
            Cell::amount(total_budget),
        ]);
        (total_balance, total_budget)
    };
    report.row(vec![Cell::text("ASSETS")]);
    report.row(Vec::new());
    let mut total_assets = Cents::ZERO;
    let mut budget_assets = Cents::ZERO;
    for group in ASSET_GROUPS {
        let (balance, planned) = section(&mut report, group, group, false);
        total_assets += balance;
        budget_assets += planned;
        report.row(Vec::new());
    }
    report.subtotal(vec![
        Cell::text("Total Assets"),
        Cell::amount(total_assets),
        Cell::amount(budget_assets),
    ]);
    report.row(Vec::new());
    report.row(vec![Cell::text("LIABILITIES AND CAPITAL")]);
    let mut total_liabilities = Cents::ZERO;
    let mut budget_liabilities = Cents::ZERO;
    for group in LIABILITY_GROUPS {
        let (balance, planned) = section(&mut report, group, group, true);
        total_liabilities += balance;
        budget_liabilities += planned;
        report.row(Vec::new());
    }
    report.subtotal(vec![
        Cell::text("Total Liabilities"),
        Cell::amount(total_liabilities),
        Cell::amount(budget_liabilities),
    ]);
    // Capital, with this period's earnings, closes the sheet.
    report.row(vec![Cell::text("Capital")]);
    let mut total_equity = Cents::ZERO;
    let mut budget_equity = Cents::ZERO;
    for (number, description, kind, balance) in &nets {
        if !matches!(
            kind,
            AccountType::EquityDoesntClose | AccountType::EquityRetainedEarnings
        ) {
            continue;
        }
        let shown = Cents::ZERO - *balance;
        let planned = budget.get(number).copied().unwrap_or(Cents::ZERO);
        report.row(vec![
            Cell::text(format!("    {description}")),
            Cell::amount(shown),
            Cell::amount(planned),
        ]);
        total_equity += shown;
        budget_equity += planned;
    }
    let earnings = net_income(&nets);
    report.row(vec![
        Cell::text("    Net Income"),
        Cell::amount(earnings),
        Cell::amount(Cents::ZERO),
    ]);
    total_equity += earnings;
    report.subtotal(vec![
        Cell::text("Total Capital"),
        Cell::amount(total_equity),
        Cell::amount(budget_equity),
    ]);
    Ok(report)
}

/// Income statement: income, cost of sales, expenses and net income for the
/// selected period and for that fiscal year through the same period.
pub fn income_statement(
    company: &str,
    period_label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
) -> Report {
    let current_nets = chart_nets_where(chart, entries, |entry| entry.period == period);
    let ytd_nets = chart_nets_where(chart, entries, |entry| {
        entry.period.year == period.year && entry.period.month <= period.month
    });
    // The reference prints the amount, then a percent of revenue beside it, for
    // both the current month and the year to date (capture p-416).
    let columns = vec![
        Column {
            title: String::new(),
            width: 34,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Current Month".into(),
            width: 13,
            align: Align::Right,
            money: true,
        },
        Column {
            title: String::new(),
            width: 8,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Year to Date".into(),
            width: 13,
            align: Align::Right,
            money: true,
        },
        Column {
            title: String::new(),
            width: 8,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Income Statement".into(),
            period_label.to_string(),
        ],
        columns,
    );
    // The statement prints the indented description alone, without the account
    // number the ledgers carry (capture p-416), in chart order. Rows pair by
    // account, never by label.
    let paired =
        |want, credit_side| income_section_rows(&current_nets, &ytd_nets, want, credit_side);
    let (income_rows, total_income, ytd_income) = paired(Section::Income, true);
    let (cos_rows, total_cos, ytd_cos) = paired(Section::CostOfSales, false);
    let (expense_rows, total_expenses, ytd_expenses) = paired(Section::Expenses, false);
    write_income_section(
        &mut report,
        "Revenues",
        &income_rows,
        total_income,
        total_income,
        ytd_income,
        ytd_income,
    );
    write_income_section(
        &mut report,
        "Cost of Sales",
        &cos_rows,
        total_cos,
        total_income,
        ytd_cos,
        ytd_income,
    );
    // Gross profit follows the cost of sales, as the capture shows.
    let gross = total_income - total_cos;
    let ytd_gross = ytd_income - ytd_cos;
    report.subtotal(vec![
        Cell::text("Gross Profit"),
        Cell::amount(gross),
        Cell::text(percent(gross, total_income)),
        Cell::amount(ytd_gross),
        Cell::text(percent(ytd_gross, ytd_income)),
    ]);
    report.row(Vec::new());
    write_income_section(
        &mut report,
        "Expenses",
        &expense_rows,
        total_expenses,
        total_income,
        ytd_expenses,
        ytd_income,
    );
    let net = net_income(&current_nets);
    let ytd_net = net_income(&ytd_nets);
    report.total(vec![
        Cell::text("Net Income"),
        Cell::amount(net),
        Cell::text(percent(net, total_income)),
        Cell::amount(ytd_net),
        Cell::text(percent(ytd_net, ytd_income)),
    ]);
    report
}

/// One income statement section: each account's selected-period and year-to-date
/// amounts, then the two totals. Both nets come from the same chart, so they
/// hold the same accounts in the same order.
fn income_section_rows(
    current: &[(String, String, AccountType, Cents)],
    ytd: &[(String, String, AccountType, Cents)],
    want: Section,
    credit_side: bool,
) -> (Vec<(String, Cents, Cents)>, Cents, Cents) {
    let side = |amount: Cents| if credit_side { -amount } else { amount };
    let mut rows = Vec::new();
    let mut totals = (Cents::ZERO, Cents::ZERO);
    for ((_, description, kind, month), (_, _, _, year)) in current.iter().zip(ytd) {
        if section(*kind) != want {
            continue;
        }
        let (month, year) = (side(*month), side(*year));
        totals.0 += month;
        totals.1 += year;
        rows.push((format!("    {description}"), month, year));
    }
    (rows, totals.0, totals.1)
}

fn write_income_section(
    report: &mut Report,
    label: &str,
    rows: &[(String, Cents, Cents)],
    total: Cents,
    revenue_total: Cents,
    ytd_total: Cents,
    ytd_revenue_total: Cents,
) {
    report.row(vec![Cell::text(label)]);
    for (text, amount, ytd_amount) in rows {
        report.row(vec![
            Cell::text(text.clone()),
            Cell::amount(*amount),
            Cell::text(percent(*amount, revenue_total)),
            Cell::amount(*ytd_amount),
            Cell::text(percent(*ytd_amount, ytd_revenue_total)),
        ]);
    }
    report.subtotal(vec![
        Cell::text(format!("Total {label}")),
        Cell::amount(total),
        Cell::text(percent(total, revenue_total)),
        Cell::amount(ytd_total),
        Cell::text(percent(ytd_total, ytd_revenue_total)),
    ]);
    report.row(Vec::new());
}

/// A percentage of total revenue, to two decimals, as the reference prints it.
pub(crate) fn percent(amount: Cents, total: Cents) -> String {
    if total.is_zero() {
        return "0.00".to_string();
    }
    // Work in hundredths of a percent so the rounding is integral.
    let scaled = amount.cents() * 10_000 / total.cents();
    let sign = if scaled < 0 { "-" } else { "" };
    let a = scaled.unsigned_abs();
    format!("{sign}{}.{:02}", a / 100, a % 100)
}

/// `<Standard> Income - 12 Periods`: one money column per fiscal period, with
/// the date line the capture prints (p-415).
pub fn income_statement_periods(
    company: &str,
    label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    year: i32,
) -> Report {
    let mut columns = vec![Column {
        title: String::new(),
        width: 30,
        align: Align::Left,
        money: false,
    }];
    for month in 1..=12 {
        columns.push(Column {
            title: format!("Period {month}"),
            width: 11,
            align: Align::Right,
            money: true,
        });
    }
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Income Statement - 12 Periods".into(),
            label.into(),
        ],
        columns,
    );
    // One net per account per period, so each section row carries twelve amounts.
    let mut per_period: Vec<Vec<(String, String, AccountType, Cents)>> = Vec::new();
    for month in 1..=12u8 {
        let slice: Vec<JournalEntry> = entries
            .iter()
            .filter(|entry| entry.period.year.0 == year && entry.period.month == month)
            .cloned()
            .collect();
        per_period.push(chart_nets(chart, &slice));
    }
    let section_rows = |want: Section, credit_side: bool| {
        let mut lines: Vec<(String, Vec<Cents>, Cents)> = Vec::new();
        for account in chart.accounts() {
            if section(account.kind) != want {
                continue;
            }
            let mut amounts = Vec::new();
            let mut total = Cents::ZERO;
            for nets in &per_period {
                let amount = nets
                    .iter()
                    .find(|(number, _, _, _)| number == &account.number)
                    .map(|(_, _, _, balance)| {
                        if credit_side {
                            Cents::ZERO - *balance
                        } else {
                            *balance
                        }
                    })
                    .unwrap_or(Cents::ZERO);
                amounts.push(amount);
                total += amount;
            }
            lines.push((format!("    {}", account.description), amounts, total));
        }
        lines
    };
    for (label, want, credit_side) in [
        ("Revenues", Section::Income, true),
        ("Cost of Sales", Section::CostOfSales, false),
        ("Expenses", Section::Expenses, false),
    ] {
        report.row(vec![Cell::text(label)]);
        let lines = section_rows(want, credit_side);
        let mut section_total = vec![Cents::ZERO; 12];
        for (text, amounts, _) in lines {
            let mut cells = vec![Cell::text(text)];
            for amount in &amounts {
                cells.push(Cell::amount(*amount));
            }
            report.row(cells);
            for (slot, amount) in section_total.iter_mut().zip(amounts) {
                *slot += amount;
            }
        }
        let mut cells = vec![Cell::text(format!("Total {label}"))];
        for amount in &section_total {
            cells.push(Cell::amount(*amount));
        }
        report.subtotal(cells);
        report.row(Vec::new());
    }
    report
}

/// `<Standard> Income Stmnt` compared with a budget: Actual, Budget and Variance
/// for the current month and the year to date (capture p-417). The budgets come
/// from the company's own budget, one amount per account.
pub fn income_statement_budget(
    company: &str,
    label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
    yearly_budget: &std::collections::BTreeMap<String, Cents>,
    monthly_budget: &std::collections::BTreeMap<String, Cents>,
) -> Report {
    let month_nets = chart_nets(chart, &in_period(entries, period));
    let year_nets = chart_nets(chart, &in_year(entries, period.year.0));
    let mut columns = vec![Column {
        title: String::new(),
        width: 30,
        align: Align::Left,
        money: false,
    }];
    let titles = ["Current Month", "", "", "Year to Date", "", ""];
    for title in titles {
        columns.push(Column {
            title: title.to_string(),
            width: 13,
            align: Align::Right,
            money: true,
        });
    }
    let mut report = Report::new(
        vec![company.to_string(), "Income Statement".into(), label.into()],
        columns,
    );
    // The group names sit above their three columns.
    report.extra_header.push(vec![
        Cell::text(""),
        Cell::text("Actual"),
        Cell::text("Budget"),
        Cell::text("Variance"),
        Cell::text("Actual"),
        Cell::text("Budget"),
        Cell::text("Variance"),
    ]);
    let line = |want: Section, credit_side: bool| -> Vec<(String, Cents, Cents, Cents, Cents)> {
        let mut out = Vec::new();
        for account in chart.accounts() {
            if section(account.kind) != want {
                continue;
            }
            let pick = |nets: &[(String, String, AccountType, Cents)]| {
                nets.iter()
                    .find(|(number, _, _, _)| number == &account.number)
                    .map(|(_, _, _, balance)| {
                        if credit_side {
                            Cents::ZERO - *balance
                        } else {
                            *balance
                        }
                    })
                    .unwrap_or(Cents::ZERO)
            };
            let actual_month = pick(&month_nets);
            let actual_year = pick(&year_nets);
            let budget_month = monthly_budget
                .get(&account.number)
                .copied()
                .unwrap_or(Cents::ZERO);
            let budget_year = yearly_budget
                .get(&account.number)
                .copied()
                .unwrap_or(Cents::ZERO);
            out.push((
                format!("    {}", account.description),
                actual_month,
                budget_month,
                actual_year,
                budget_year,
            ));
        }
        out
    };
    for (label, want, credit_side) in [
        ("Revenues", Section::Income, true),
        ("Cost of Sales", Section::CostOfSales, false),
        ("Expenses", Section::Expenses, false),
    ] {
        report.row(vec![Cell::text(label)]);
        let mut totals = [Cents::ZERO; 4];
        for (text, actual_month, budget_month, actual_year, budget_year) in line(want, credit_side)
        {
            report.row(vec![
                Cell::text(text),
                Cell::amount(actual_month),
                Cell::amount(budget_month),
                Cell::amount(actual_month - budget_month),
                Cell::amount(actual_year),
                Cell::amount(budget_year),
                Cell::amount(actual_year - budget_year),
            ]);
            totals[0] += actual_month;
            totals[1] += budget_month;
            totals[2] += actual_year;
            totals[3] += budget_year;
        }
        report.subtotal(vec![
            Cell::text(format!("Total {label}")),
            Cell::amount(totals[0]),
            Cell::amount(totals[1]),
            Cell::amount(totals[0] - totals[1]),
            Cell::amount(totals[2]),
            Cell::amount(totals[3]),
            Cell::amount(totals[2] - totals[3]),
        ]);
        report.row(Vec::new());
    }
    report
}

/// `<Standard> Cash Flow`: the Statement of Cash Flow, operating, investing and
/// financing, with the Summary block the capture ends on (p-420).
pub fn statement_of_cash_flow(
    company: &str,
    label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
) -> Report {
    let month_nets = chart_nets(chart, &in_period(entries, period));
    let year_nets = chart_nets(chart, &in_year(entries, period.year.0));
    let columns = vec![
        Column {
            title: String::new(),
            width: 44,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Current Month".into(),
            width: 14,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Year to Date".into(),
            width: 14,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Statement of Cash Flow".into(),
            label.into(),
        ],
        columns,
    );
    let income = |nets: &[(String, String, AccountType, Cents)]| {
        -(net_section(nets, Section::Income)
            + net_section(nets, Section::CostOfSales)
            + net_section(nets, Section::Expenses))
    };
    report.row(vec![Cell::text("Cash Flows from operating activities")]);
    report.row(vec![
        Cell::text("Net Income"),
        Cell::text(paren(income(&month_nets))),
        Cell::text(paren(income(&year_nets))),
    ]);
    report.row(vec![Cell::text("Adjustments to reconcile net")]);
    report.row(vec![Cell::text("income to net cash provided")]);
    report.row(vec![Cell::text("by operating activities")]);
    // Every current account the chart carries, in the capture's order.
    let mut adjustments_month = Cents::ZERO;
    let mut adjustments_year = Cents::ZERO;
    for account in chart.accounts() {
        let is_current_asset = matches!(
            account.kind,
            AccountType::Cash
                | AccountType::AccountsReceivable
                | AccountType::Inventory
                | AccountType::OtherCurrentAssets
        );
        let is_current_liability = matches!(
            account.kind,
            AccountType::AccountsPayable | AccountType::OtherCurrentLiabilities
        );
        if account.kind == AccountType::Cash {
            continue;
        }
        if !is_current_asset && !is_current_liability {
            continue;
        }
        let delta = |nets: &[(String, String, AccountType, Cents)]| {
            nets.iter()
                .find(|(number, _, _, _)| number == &account.number)
                .map(|(_, _, _, balance)| *balance)
                .unwrap_or(Cents::ZERO)
        };
        // An increase in a current asset uses cash and an increase in a current
        // liability provides it, so both take the negative of the balance move.
        let _ = is_current_liability;
        let month = Cents::ZERO - delta(&month_nets);
        let year = Cents::ZERO - delta(&year_nets);
        adjustments_month += month;
        adjustments_year += year;
        report.row(vec![
            Cell::text(account.description.clone()),
            Cell::text(paren(month)),
            Cell::text(paren(year)),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Total Adjustments"),
        Cell::text(paren(adjustments_month)),
        Cell::text(paren(adjustments_year)),
    ]);
    let operating_month = income(&month_nets) + adjustments_month;
    let operating_year = income(&year_nets) + adjustments_year;
    report.subtotal(vec![
        Cell::text("Net Cash provided by Operations"),
        Cell::text(paren(operating_month)),
        Cell::text(paren(operating_year)),
    ]);
    report.row(Vec::new());
    report.row(vec![Cell::text("Cash Flows from investing activities")]);
    report.row(vec![Cell::text("Used For")]);
    let fixed_delta = |nets: &[(String, String, AccountType, Cents)]| {
        nets.iter()
            .filter(|(_, _, kind, _)| *kind == AccountType::FixedAssets)
            .fold(Cents::ZERO, |total, (_, _, _, balance)| total + *balance)
    };
    let investing_month = Cents::ZERO - fixed_delta(&month_nets);
    let investing_year = Cents::ZERO - fixed_delta(&year_nets);
    report.row(vec![
        Cell::text("Property and Equipment"),
        Cell::text(paren(investing_month)),
        Cell::text(paren(investing_year)),
    ]);
    report.subtotal(vec![
        Cell::text("Net cash used in investing"),
        Cell::text(paren(investing_month)),
        Cell::text(paren(investing_year)),
    ]);
    report.row(Vec::new());
    report.row(vec![Cell::text("Cash Flows from financing activities")]);
    report.row(vec![Cell::text("Proceeds From")]);
    let financing_names = [
        (
            "Long Term Debt-Noncurrent",
            AccountType::LongTermLiabilities,
        ),
        ("Paid-in Capital", AccountType::EquityDoesntClose),
        ("Common Stock", AccountType::EquityRetainedEarnings),
    ];
    let mut financing_month = Cents::ZERO;
    let mut financing_year = Cents::ZERO;
    for (text, kind) in financing_names {
        let sum = |nets: &[(String, String, AccountType, Cents)]| {
            nets.iter()
                .filter(|(_, _, account_kind, _)| *account_kind == kind)
                .fold(Cents::ZERO, |total, (_, _, _, balance)| total - *balance)
        };
        let month = sum(&month_nets);
        let year = sum(&year_nets);
        financing_month += month;
        financing_year += year;
        report.row(vec![
            Cell::text(text),
            Cell::text(paren(month)),
            Cell::text(paren(year)),
        ]);
    }
    report.row(vec![
        Cell::text("Dividends Paid"),
        Cell::text(paren(Cents::ZERO)),
        Cell::text(paren(Cents::ZERO)),
    ]);
    report.row(vec![Cell::text("Used For")]);
    for text in [
        "Long Term Debt-Noncurrent",
        "Paid-in Capital",
        "Common Stock",
        "Dividends Paid",
    ] {
        report.row(vec![
            Cell::text(text),
            Cell::text(paren(Cents::ZERO)),
            Cell::text(paren(Cents::ZERO)),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Net cash used in financing"),
        Cell::text(paren(financing_month)),
        Cell::text(paren(financing_year)),
    ]);
    let net_month = operating_month + investing_month + financing_month;
    let net_year = operating_year + investing_year + financing_year;
    report.total(vec![
        Cell::text("Net Increase <decrease> in cash"),
        Cell::text(paren(net_month)),
        Cell::text(paren(net_year)),
    ]);
    report.row(Vec::new());
    report.row(Vec::new());
    report.row(vec![Cell::text("Summary")]);
    let cash_balance = |nets: &[(String, String, AccountType, Cents)]| {
        nets.iter()
            .filter(|(_, _, kind, _)| *kind == AccountType::Cash)
            .fold(Cents::ZERO, |total, (_, _, _, balance)| total + *balance)
    };
    let end_month = cash_balance(&month_nets);
    let end_year = cash_balance(&year_nets);
    let opening: Vec<JournalEntry> = entries
        .iter()
        .filter(|entry| entry.period.year.0 < period.year.0)
        .cloned()
        .collect();
    let opening_nets = chart_nets(chart, &opening);
    report.row(vec![
        Cell::text("Cash Balance at End of Period"),
        Cell::text(paren(end_month)),
        Cell::text(paren(end_year)),
    ]);
    report.row(vec![
        Cell::text("Cash Balance at Beg of Period"),
        Cell::text(paren(cash_balance(&opening_nets))),
        Cell::text(paren(cash_balance(&opening_nets))),
    ]);
    report.total(vec![
        Cell::text("Net Increase <Decrease> in Cash"),
        Cell::text(paren(net_month)),
        Cell::text(paren(net_year)),
    ]);
    report
}

/// `Year to Date Income Statement Compared with Budget and Last Year`
/// (capture p-418): seven money columns under four group headings.
pub fn income_statement_ytd_budget_last_year(
    company: &str,
    label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
    yearly_budget: &std::collections::BTreeMap<String, Cents>,
) -> Report {
    let year_nets = chart_nets(chart, &in_year(entries, period.year.0));
    let last_nets = chart_nets(chart, &in_year(entries, period.year.0 - 1));
    let mut columns = vec![Column {
        title: String::new(),
        width: 28,
        align: Align::Left,
        money: false,
    }];
    let groups = [
        "Current Year",
        "",
        "Variance",
        "",
        "Last Year",
        "Change from Last Year",
        "Percent Change",
    ];
    for (index, group) in groups.iter().enumerate() {
        columns.push(Column {
            title: group.to_string(),
            width: match index {
                5 => 22,
                6 => 15,
                _ => 13,
            },
            align: Align::Right,
            money: true,
        });
    }
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Year to Date Income Statement".into(),
            "Compared with Budget and Last Year".into(),
            label.into(),
        ],
        columns,
    );
    report.extra_header.push(vec![
        Cell::text(""),
        Cell::text("Actual"),
        Cell::text("Budget"),
        Cell::text("Amount"),
        Cell::text("Percent"),
        Cell::text("Actual"),
        Cell::text(""),
        Cell::text(""),
    ]);
    let line = |want: Section, credit_side: bool| -> Vec<(String, Cents, Cents, Cents, Cents)> {
        let mut out = Vec::new();
        let pick = |nets: &[(String, String, AccountType, Cents)], number: &str| {
            nets.iter()
                .find(|(account, _, _, _)| account == number)
                .map(|(_, _, _, balance)| {
                    if credit_side {
                        Cents::ZERO - *balance
                    } else {
                        *balance
                    }
                })
                .unwrap_or(Cents::ZERO)
        };
        for account in chart.accounts() {
            if section(account.kind) != want {
                continue;
            }
            out.push((
                format!("    {}", account.description),
                pick(&year_nets, &account.number),
                yearly_budget
                    .get(&account.number)
                    .copied()
                    .unwrap_or(Cents::ZERO),
                pick(&last_nets, &account.number),
                Cents::ZERO,
            ));
        }
        out
    };
    for (label, want, credit_side) in [
        ("Revenues", Section::Income, true),
        ("Cost of Sales", Section::CostOfSales, false),
        ("Expenses", Section::Expenses, false),
    ] {
        report.row(vec![Cell::text(label)]);
        let mut totals = [Cents::ZERO; 4];
        for (text, actual, budget, last, _) in line(want, credit_side) {
            let variance = actual - budget;
            let change = actual - last;
            report.row(vec![
                Cell::text(text),
                Cell::amount(actual),
                Cell::amount(budget),
                Cell::amount(variance),
                Cell::text(percent(variance, budget)),
                Cell::amount(last),
                Cell::amount(change),
                Cell::text(percent(change, last)),
            ]);
            totals[0] += actual;
            totals[1] += budget;
            totals[2] += last;
            totals[3] += change;
        }
        let variance = totals[0] - totals[1];
        report.subtotal(vec![
            Cell::text(format!("Total {label}")),
            Cell::amount(totals[0]),
            Cell::amount(totals[1]),
            Cell::amount(variance),
            Cell::text(percent(variance, totals[1])),
            Cell::amount(totals[2]),
            Cell::amount(totals[3]),
            Cell::text(percent(totals[3], totals[2])),
        ]);
        report.row(Vec::new());
    }
    report
}

/// `<Standard> Stmnt Changes`: the Statement of Changes in Financial Position,
/// with sources and uses of working capital (capture p-419).
pub fn statement_of_changes(
    company: &str,
    label: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
) -> Report {
    let month_nets = chart_nets(chart, &in_period(entries, period));
    let year_nets = chart_nets(chart, &in_year(entries, period.year.0));
    // The change is measured from the first day of the year.
    let opening: Vec<JournalEntry> = entries
        .iter()
        .filter(|entry| entry.period.year.0 < period.year.0)
        .cloned()
        .collect();
    let opening_nets = chart_nets(chart, &opening);
    let columns = vec![
        Column {
            title: String::new(),
            width: 40,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Current Month".into(),
            width: 15,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Year To Date".into(),
            width: 15,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Statement of Changes in Financial Position".into(),
            label.into(),
        ],
        columns,
    );
    report.row(vec![Cell::text("Sources of Working Capital")]);
    let income_month = -net_section(&month_nets, Section::Income)
        - net_section(&month_nets, Section::CostOfSales)
        - net_section(&month_nets, Section::Expenses);
    let income_year = -net_section(&year_nets, Section::Income)
        - net_section(&year_nets, Section::CostOfSales)
        - net_section(&year_nets, Section::Expenses);
    report.row(vec![
        Cell::text("  Net Income"),
        Cell::text(paren(income_month)),
        Cell::text(paren(income_year)),
    ]);
    report.row(vec![Cell::text("Add back items not requiring")]);
    report.row(vec![Cell::text("working capital")]);
    let dep_month = depreciation(&month_nets);
    let dep_year = depreciation(&year_nets);
    report.row(vec![
        Cell::text("  Accum. Depreciation - Prop&Eq"),
        Cell::text(paren(dep_month)),
        Cell::text(paren(dep_year)),
    ]);
    let wc_month = income_month + dep_month;
    let wc_year = income_year + dep_year;
    report.subtotal(vec![
        Cell::text("Working capital from operations"),
        Cell::text(paren(wc_month)),
        Cell::text(paren(wc_year)),
    ]);
    report.row(vec![Cell::text("Other sources")]);
    let mut sources = vec![
        (
            "  Property and Equipment".to_string(),
            Cents::ZERO,
            Cents::ZERO,
        ),
        (
            "  Long Term Debt-Noncurrent".to_string(),
            Cents::ZERO,
            Cents::ZERO,
        ),
        ("  Paid-in Capital".to_string(), Cents::ZERO, Cents::ZERO),
        ("  Common Stock".to_string(), Cents::ZERO, Cents::ZERO),
    ];
    let mut uses = sources.clone();
    for (number, description, kind, _) in &chart_nets(chart, entries) {
        let delta_month = delta(&month_nets, number) + delta(&opening_nets, number);
        let delta_year = delta(&year_nets, number) + delta(&opening_nets, number);
        let slot = match kind {
            AccountType::FixedAssets => 0,
            AccountType::LongTermLiabilities => 1,
            AccountType::EquityDoesntClose => 2,
            _ if description.to_ascii_lowercase().contains("common stock") => 3,
            _ => continue,
        };
        // An increase in a fixed asset is a use; in a liability or equity it is a
        // source, so each side takes the sign it earns.
        if *kind == AccountType::FixedAssets {
            uses[slot].1 -= delta_month.max(Cents::ZERO);
            uses[slot].2 -= delta_year.max(Cents::ZERO);
        } else {
            // A credit balance grows more negative, so the source is its decrease.
            let credit_month = Cents::ZERO - delta_month;
            let credit_year = Cents::ZERO - delta_year;
            sources[slot].1 += credit_month.max(Cents::ZERO);
            sources[slot].2 += credit_year.max(Cents::ZERO);
            uses[slot].1 -= (Cents::ZERO - credit_month).max(Cents::ZERO);
            uses[slot].2 -= (Cents::ZERO - credit_year).max(Cents::ZERO);
        }
    }
    let mut total_source_month = wc_month;
    let mut total_source_year = wc_year;
    for (text, month, year) in &sources {
        report.row(vec![
            Cell::text(text.clone()),
            Cell::text(paren(*month)),
            Cell::text(paren(*year)),
        ]);
        total_source_month += *month;
        total_source_year += *year;
    }
    report.subtotal(vec![
        Cell::text("Total sources"),
        Cell::text(paren(total_source_month)),
        Cell::text(paren(total_source_year)),
    ]);
    report.row(Vec::new());
    report.row(vec![Cell::text("Uses of working capital")]);
    let mut total_use_month = Cents::ZERO;
    let mut total_use_year = Cents::ZERO;
    for (text, month, year) in &uses {
        report.row(vec![
            Cell::text(text.clone()),
            Cell::text(paren(*month)),
            Cell::text(paren(*year)),
        ]);
        total_use_month += *month;
        total_use_year += *year;
    }
    report.subtotal(vec![
        Cell::text("Total uses"),
        Cell::text(paren(total_use_month)),
        Cell::text(paren(total_use_year)),
    ]);
    report.total(vec![
        Cell::text("Net change"),
        Cell::text(paren(total_source_month + total_use_month)),
        Cell::text(paren(total_source_year + total_use_year)),
    ]);
    report.row(Vec::new());
    report.row(vec![Cell::text("Analysis of components of changes")]);
    report.row(vec![Cell::text("Increase <Decrease> in Current Assets")]);
    for (number, description, kind, _) in &chart_nets(chart, entries) {
        if !matches!(
            kind,
            AccountType::Cash
                | AccountType::AccountsReceivable
                | AccountType::Inventory
                | AccountType::OtherCurrentAssets
        ) {
            continue;
        }
        let month = delta(&month_nets, number) + delta(&opening_nets, number);
        let year = delta(&year_nets, number) + delta(&opening_nets, number);
        report.row(vec![
            Cell::text(format!("  {description}")),
            Cell::text(paren(month)),
            Cell::text(paren(year)),
        ]);
    }
    report
}

/// A negative amount prints in parentheses, as the reference does.
fn paren(amount: Cents) -> String {
    if amount.cents() < 0 {
        format!("({})", (Cents::ZERO - amount).display())
    } else {
        amount.display()
    }
}

fn delta(nets: &[(String, String, AccountType, Cents)], number: &str) -> Cents {
    nets.iter()
        .find(|(account, _, _, _)| account == number)
        .map(|(_, _, _, balance)| *balance)
        .unwrap_or(Cents::ZERO)
}

fn net_section(nets: &[(String, String, AccountType, Cents)], want: Section) -> Cents {
    nets.iter()
        .filter(|(_, _, kind, _)| section(*kind) == want)
        .fold(Cents::ZERO, |total, (_, _, _, balance)| total + *balance)
}

fn depreciation(nets: &[(String, String, AccountType, Cents)]) -> Cents {
    nets.iter()
        .filter(|(_, _, kind, _)| *kind == AccountType::AccumulatedDepreciation)
        .fold(Cents::ZERO, |total, (_, _, _, balance)| {
            total + (Cents::ZERO - *balance)
        })
}

fn in_period(entries: &[JournalEntry], period: Period) -> Vec<JournalEntry> {
    entries
        .iter()
        .filter(|entry| entry.period == period)
        .cloned()
        .collect()
}

fn in_year(entries: &[JournalEntry], year: i32) -> Vec<JournalEntry> {
    entries
        .iter()
        .filter(|entry| entry.period.year.0 == year)
        .cloned()
        .collect()
}

/// Aged receivables or payables, one row per party plus the bucket totals.
///
/// The wording and columns follow the reference's own report (capture
/// p-221-aged-payables-report.png): four age columns, the last one holding
/// everything beyond 90 days, and a "Report Total" foot.
pub fn aged_report(
    company: &str,
    title: &str,
    as_of: &str,
    report: &figtree_core::arap::AgingReport,
) -> Report {
    let mut out = Report::new(aged_titles(company, title, as_of), aged_columns());
    for row in &report.rows {
        out.row(vec![
            Cell::text(row.name.clone()),
            Cell::text(""),
            Cell::amount(row.buckets.current),
            Cell::amount(row.buckets.days_31_60),
            Cell::amount(row.buckets.days_61_90),
            Cell::amount(row.buckets.days_91_120 + row.buckets.over_120),
            Cell::amount(row.total),
        ]);
    }
    out.total(vec![
        Cell::text("Report Total"),
        Cell::text(""),
        Cell::amount(report.totals.current),
        Cell::amount(report.totals.days_31_60),
        Cell::amount(report.totals.days_61_90),
        Cell::amount(report.totals.days_91_120 + report.totals.over_120),
        Cell::amount(report.total),
    ]);
    out
}

/// One line of a vendor or customer ledger, as the reference prints it.
pub struct LedgerRow {
    pub party_id: String,
    pub party_name: String,
    pub date: String,
    pub reference: String,
    /// The source journal's short name, "PJ" for the purchase journal.
    pub kind: String,
    pub debit: Cents,
    pub credit: Cents,
    pub balance: Cents,
}

/// Vendor Ledgers or Customer Ledgers: one row per transaction with the party's
/// name beneath, then a Report Total (capture p-226-vendor-ledgers.png).
/// Which ledger is being printed. The vendor ledger carries a Paid column and a
/// shorter filter sentence; the customer ledger does not (captures p-232, p-235).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LedgerStyle {
    pub title: &'static str,
    pub id_heading: &'static str,
    pub party_word: &'static str,
    pub paid_column: bool,
    pub filter: &'static str,
}

pub const VENDOR_LEDGERS: LedgerStyle = LedgerStyle {
    title: "Vendor Ledgers",
    id_heading: "Vendor ID",
    party_word: "Vendor",
    paid_column: true,
    filter: "Report order is by ID.",
};

pub const CUSTOMER_LEDGERS: LedgerStyle = LedgerStyle {
    title: "Customer Ledgers",
    id_heading: "Customer ID",
    party_word: "Customer",
    paid_column: false,
    filter: "Report order is by ID. Report is printed in Detail Format.",
};

pub fn party_ledger(company: &str, period: &str, style: LedgerStyle, rows: &[LedgerRow]) -> Report {
    let cells = 6 + usize::from(style.paid_column) + 1;
    let mut columns = vec![
        money_column(style.id_heading, 22, Align::Left, false),
        money_column("Date", 10, Align::Left, false),
        money_column("Trans No", 10, Align::Left, false),
        money_column("Type", 8, Align::Left, false),
    ];
    if style.paid_column {
        columns.push(money_column("Paid", 8, Align::Left, false));
    }
    columns.push(money_column("Debit Amt", 12, Align::Right, true));
    columns.push(money_column("Credit Amt", 12, Align::Right, true));
    columns.push(money_column("Balance", 12, Align::Right, true));
    let mut out = Report::new(
        vec![
            company.to_string(),
            style.title.to_string(),
            period.to_string(),
            format!("Filter Criteria includes: {}", style.filter),
        ],
        columns,
    );
    // The party's name sits under its ID, as the reference prints it.
    let mut header = vec![Cell::text(style.party_word)];
    header.resize(cells, Cell::text(""));
    out.extra_header.push(header);
    let mut debit = Cents::ZERO;
    let mut credit = Cents::ZERO;
    let mut balance = Cents::ZERO;
    for row in rows {
        let mut line = vec![
            Cell::text(row.party_id.clone()),
            Cell::text(row.date.clone()),
        ];
        line.push(Cell::text(row.reference.clone()));
        line.push(Cell::text(row.kind.clone()));
        if style.paid_column {
            line.push(Cell::text(""));
        }
        line.push(money_cell(row.debit));
        line.push(money_cell(row.credit));
        line.push(money_cell(row.balance));
        out.row(line);
        let mut under = vec![Cell::text(row.party_name.clone())];
        under.resize(cells, Cell::text(""));
        out.row(under);
        debit += row.debit;
        credit += row.credit;
        balance = row.balance;
    }
    if rows.is_empty() {
        out.note = Some("This report contains no data.".to_string());
        return out;
    }
    let mut total = vec![Cell::text("Report Total"), Cell::text("")];
    total.push(Cell::text(""));
    total.push(Cell::text(""));
    if style.paid_column {
        total.push(Cell::text(""));
    }
    total.push(money_cell(debit));
    total.push(money_cell(credit));
    total.push(money_cell(balance));
    out.total(total);
    out
}

/// One double-entry line of a journal-format report, as the reference prints it.
pub struct JournalLineRow {
    pub date: String,
    pub account_id: String,
    pub account_description: String,
    pub number: String,
    pub line_description: String,
    pub debit: Cents,
    pub credit: Cents,
}

/// The filter sentence under a journal report's heading. The purchase order
/// journals say they include drop shipments (capture p-224); the rest do not.
fn filter_line(title: &str) -> String {
    if title.contains("Purchase Order") {
        "Filter Criteria includes: 1) Includes Drop Shipments. Report order is by Date.          Report is printed in Detail Format."
            .to_string()
    } else if title == "Payroll Journal" || title == "Cash Receipts Journal" {
        // Both order by check date (captures p-408 and p-236).
        "Filter Criteria includes: Report order is by Check Date. Report is printed in Detail Format."
            .to_string()
    } else if title == "General Journal" {
        "Filter Criteria includes: Report order is by Date. Report is printed with Accounts having Zero Amounts and with shortened descriptions and in Detail Format."
            .to_string()
    } else {
        "Filter Criteria includes: Report order is by Date. Report is printed in Detail Format."
            .to_string()
    }
}

/// A journal-format report: the purchase journal, the cash receipts journal and
/// their siblings. The account number sits on the line, its description beneath,
/// and the two money columns total at the foot (capture p-224-purchase-journal.png).
/// One row of the payroll journal: a check's date, the employee it paid, the
/// account it hit, its reference and the amount (capture p-408).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayrollJournalRow {
    pub date: String,
    pub employee: String,
    pub account_id: String,
    pub reference: String,
    pub debit: Cents,
    pub credit: Cents,
}

/// The Payroll Journal prints four columns, with "Employee" under "Date", and
/// orders by check date (capture p-408).
pub fn payroll_journal(company: &str, period: &str, rows: &[PayrollJournalRow]) -> Report {
    let columns = vec![
        money_column("Date", 20, Align::Left, false),
        money_column("GL Acct ID", 22, Align::Left, false),
        money_column("Reference", 16, Align::Left, false),
        money_column("Amount as DR/CR", 16, Align::Right, true),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Payroll Journal".to_string(),
            period.to_string(),
            "Filter Criteria includes: Report order is by Check Date. Report is printed in Detail Format."
                .to_string(),
        ],
        columns,
    );
    out.left_titles = vec![3];
    out.extra_header = vec![vec![
        Cell::text("Employee"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
    ]];
    if rows.is_empty() {
        out.note = Some("This report contains no data.".to_string());
        return out;
    }
    let mut previous: Option<(String, String)> = None;
    for row in rows {
        let amount = if row.debit != Cents::ZERO {
            row.debit
        } else {
            Cents::ZERO - row.credit
        };
        // The check's date and reference print once, the employee beneath the
        // date, and its other lines follow with those columns blank.
        let key = (row.date.clone(), row.reference.clone());
        let first = previous.as_ref() != Some(&key);
        previous = Some(key);
        let (date, reference) = if first {
            (row.date.clone(), row.reference.clone())
        } else {
            (String::new(), String::new())
        };
        out.row(vec![
            Cell::text(date),
            Cell::text(row.account_id.clone()),
            Cell::text(reference),
            Cell::amount(amount),
        ]);
        if first && !row.employee.is_empty() {
            out.row(vec![
                Cell::text(row.employee.clone()),
                Cell::text(""),
                Cell::text(""),
                Cell::text(""),
            ]);
        }
    }
    out
}

pub fn journal_report(
    company: &str,
    title: &str,
    period: &str,
    number_heading: &str,
    number_first: bool,
    rows: &[JournalLineRow],
) -> Report {
    let date = money_column("Date", 10, Align::Left, false);
    let account = money_column("Account ID", 22, Align::Left, false);
    let number = money_column(number_heading, 14, Align::Left, false);
    // The general journal names its columns differently from the other journals
    // (capture p-143 against p-224).
    let (line_heading, debit_heading, credit_heading) = if title == "General Journal" {
        ("Trans Description", "Debit Amt", "Credit Amt")
    } else {
        ("Line Description", "Debit Amount", "Credit Amount")
    };
    let line = money_column(line_heading, 26, Align::Left, false);
    let debit_column = money_column(debit_heading, 14, Align::Right, true);
    let credit_column = money_column(credit_heading, 14, Align::Right, true);
    let columns = if number_first {
        vec![date, number, account, line, debit_column, credit_column]
    } else {
        vec![date, account, number, line, debit_column, credit_column]
    };
    let mut out = Report::new(
        vec![
            company.to_string(),
            title.to_string(),
            period.to_string(),
            filter_line(title),
        ],
        columns,
    );
    if rows.is_empty() {
        // The reference prints this sentence across the page in bold.
        out.note = Some("This report contains no data.".to_string());
        return out;
    }
    let mut debit = Cents::ZERO;
    let mut credit = Cents::ZERO;
    let mut previous: Option<(String, String)> = None;
    for row in rows {
        // One entry prints its date and reference once, then its other lines
        // sit under them with those two columns blank (capture p-143).
        let key = (row.date.clone(), row.number.clone());
        let repeat = previous.as_ref() == Some(&key);
        previous = Some(key);
        let (date_text, number_text) = if repeat {
            (String::new(), String::new())
        } else {
            (row.date.clone(), row.number.clone())
        };
        let mut cells = vec![
            Cell::text(date_text),
            Cell::text(row.account_id.clone()),
            Cell::text(number_text),
            Cell::text(row.line_description.clone()),
            money_cell(row.debit),
            money_cell(row.credit),
        ];
        if number_first {
            cells.swap(1, 2);
        }
        out.row(cells);
        let mut under = vec![
            Cell::text(""),
            Cell::text(row.account_description.clone()),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
        ];
        if number_first {
            under.swap(1, 2);
        }
        out.row(under);
        debit += row.debit;
        credit += row.credit;
    }
    out.subtotal(vec![
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        money_cell(debit),
        money_cell(credit),
    ]);
    out
}

/// The filter sentence for the options a cash report was run with. With no
/// filter it is the captured sentence (p-228, p-236, p-453); the wording of a
/// set filter has not been seen in the reference.
pub fn filter_criteria(filters: &[(&str, &str)], sort: &str, detail: bool) -> String {
    let mut out = "Filter Criteria includes: ".to_string();
    if !filters.is_empty() {
        let set: Vec<String> = filters
            .iter()
            .enumerate()
            .map(|(at, (name, value))| format!("{}) {name}: {value}", at + 1))
            .collect();
        out.push_str(&set.join("; "));
        out.push_str(". ");
    }
    out.push_str(&format!("Report order is by {sort}."));
    if detail {
        out.push_str(" Report is printed in Detail Format.");
    }
    out
}

/// One check on the Check Register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRegisterRow {
    pub number: String,
    pub date: String,
    pub payee: String,
    pub cash_account: String,
    pub amount: Cents,
}

/// `Check Register` (capture p-453): one line per check. The capture holds no
/// checks, so no total line has been seen and none is printed.
pub fn check_register(
    company: &str,
    period: &str,
    filter: &str,
    rows: &[CheckRegisterRow],
) -> Report {
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Check Register".to_string(),
            period.to_string(),
            filter.to_string(),
        ],
        vec![
            money_column("Check #", 14, Align::Left, false),
            money_column("Date", 10, Align::Left, false),
            money_column("Payee", 32, Align::Left, false),
            money_column("Cash Account", 16, Align::Left, false),
            money_column("Amount", 14, Align::Right, true),
        ],
    );
    if rows.is_empty() {
        out.note = Some("This report contains no data.".to_string());
    }
    for row in rows {
        out.row(vec![
            Cell::text(row.number.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.payee.clone()),
            Cell::text(row.cash_account.clone()),
            Cell::amount(row.amount),
        ]);
    }
    out
}

/// A money cell that stays blank at zero, as the reference's journal columns do.
fn money_cell(amount: Cents) -> Cell {
    if amount.is_zero() {
        Cell::text("")
    } else {
        Cell::amount(amount)
    }
}

/// One open document on an aged report, as the reference prints it.
pub struct AgedDetailRow {
    pub id: String,
    pub name: String,
    pub number: String,
    pub buckets: figtree_core::arap::AgingBuckets,
    pub total: Cents,
}

/// Aged receivables or payables in the reference's detail format: one line per
/// open document, the party's name underneath, then the party's subtotal.
pub fn aged_report_detail(
    company: &str,
    title: &str,
    as_of: &str,
    id_heading: &str,
    rows: &[AgedDetailRow],
) -> Report {
    let mut columns = aged_columns();
    columns[0].title = id_heading.to_string();
    let mut out = Report::new(aged_titles(company, title, as_of), columns);
    // The reference stacks the party's name, contact and telephone under its ID
    // (capture p-241).
    let party_word = id_heading
        .split(' ')
        .next()
        .unwrap_or("Customer")
        .to_string();
    for heading in [
        party_word,
        "Bill To Contact".to_string(),
        "Telephone 1".to_string(),
    ] {
        let mut row = vec![Cell::text(heading)];
        row.resize(7, Cell::text(""));
        out.extra_header.push(row);
    }
    let mut index = 0;
    while index < rows.len() {
        let id = rows[index].id.clone();
        let mut subtotal = figtree_core::arap::AgingBuckets::default();
        let mut party_total = Cents::ZERO;
        while index < rows.len() && rows[index].id == id {
            let row = &rows[index];
            out.row(vec![
                Cell::text(row.id.clone()),
                Cell::text(row.number.clone()),
                Cell::amount(row.buckets.current),
                Cell::amount(row.buckets.days_31_60),
                Cell::amount(row.buckets.days_61_90),
                Cell::amount(row.buckets.days_91_120 + row.buckets.over_120),
                Cell::amount(row.total),
            ]);
            out.row(vec![
                Cell::text(row.name.clone()),
                Cell::text(""),
                Cell::text(""),
                Cell::text(""),
                Cell::text(""),
                Cell::text(""),
                Cell::text(""),
            ]);
            subtotal.current += row.buckets.current;
            subtotal.days_31_60 += row.buckets.days_31_60;
            subtotal.days_61_90 += row.buckets.days_61_90;
            subtotal.days_91_120 += row.buckets.days_91_120;
            subtotal.over_120 += row.buckets.over_120;
            party_total += row.total;
            index += 1;
        }
        out.row(vec![
            Cell::text(id),
            Cell::text(""),
            Cell::amount(subtotal.current),
            Cell::amount(subtotal.days_31_60),
            Cell::amount(subtotal.days_61_90),
            Cell::amount(subtotal.days_91_120 + subtotal.over_120),
            Cell::amount(party_total),
        ]);
    }
    let mut totals = figtree_core::arap::AgingBuckets::default();
    let mut grand = Cents::ZERO;
    for row in rows {
        totals.current += row.buckets.current;
        totals.days_31_60 += row.buckets.days_31_60;
        totals.days_61_90 += row.buckets.days_61_90;
        totals.days_91_120 += row.buckets.days_91_120;
        totals.over_120 += row.buckets.over_120;
        grand += row.total;
    }
    out.total(vec![
        Cell::text("Report Total"),
        Cell::text(""),
        Cell::amount(totals.current),
        Cell::amount(totals.days_31_60),
        Cell::amount(totals.days_61_90),
        Cell::amount(totals.days_91_120 + totals.over_120),
        Cell::amount(grand),
    ]);
    out
}

fn aged_columns() -> Vec<Column> {
    vec![
        money_column("Name", 30, Align::Left, false),
        money_column("Invoice/CM #", 12, Align::Left, false),
        money_column("0 - 30", 13, Align::Right, true),
        money_column("31 - 60", 13, Align::Right, true),
        money_column("61 - 90", 13, Align::Right, true),
        money_column("Over 90 days", 14, Align::Right, true),
        money_column("Amount Due", 13, Align::Right, true),
    ]
}

fn aged_titles(company: &str, title: &str, as_of: &str) -> Vec<String> {
    vec![
        company.to_string(),
        title.to_string(),
        format!("As of {as_of}"),
        "Filter Criteria includes: 1) Includes Drop Shipments. Report order is by ID. \
         Report is printed in Detail Format."
            .to_string(),
    ]
}

/// One payslip row for the payroll register.
pub struct RegisterRow {
    pub code: String,
    pub name: String,
    pub gross: Cents,
    pub employee_cpf: Cents,
    pub employer_cpf: Cents,
    pub sdl: Cents,
    pub other_deductions: Cents,
    pub net_pay: Cents,
}

/// Payroll register: one row per employee, totals at the foot.
pub fn payroll_register(company: &str, run_date: &str, rows: &[RegisterRow]) -> Report {
    let columns = vec![
        money_column("ID", 8, Align::Left, false),
        money_column("Employee", 28, Align::Left, false),
        money_column("Gross", 13, Align::Right, true),
        money_column("Employee CPF", 13, Align::Right, true),
        money_column("Employer CPF", 13, Align::Right, true),
        money_column("SDL", 10, Align::Right, true),
        money_column("Deductions", 12, Align::Right, true),
        money_column("Net Pay", 13, Align::Right, true),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Payroll Register".to_string(),
            format!("Pay run {run_date}"),
        ],
        columns,
    );
    let mut totals = [Cents::ZERO; 6];
    for row in rows {
        out.row(vec![
            Cell::text(row.code.clone()),
            Cell::text(row.name.clone()),
            Cell::amount(row.gross),
            Cell::amount(row.employee_cpf),
            Cell::amount(row.employer_cpf),
            Cell::amount(row.sdl),
            Cell::amount(row.other_deductions),
            Cell::amount(row.net_pay),
        ]);
        for (slot, value) in totals.iter_mut().zip([
            row.gross,
            row.employee_cpf,
            row.employer_cpf,
            row.sdl,
            row.other_deductions,
            row.net_pay,
        ]) {
            *slot += value;
        }
    }
    out.total(vec![
        Cell::text("Total"),
        Cell::text(format!("{} employees", rows.len())),
        Cell::amount(totals[0]),
        Cell::amount(totals[1]),
        Cell::amount(totals[2]),
        Cell::amount(totals[3]),
        Cell::amount(totals[4]),
        Cell::amount(totals[5]),
    ]);
    out
}

/// Column helper: money columns right-align by default.
fn money_column(title: &str, width: usize, align: Align, money: bool) -> Column {
    Column {
        title: title.to_string(),
        width,
        align,
        money,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::account::AccountType;
    use figtree_core::journal::JournalRow;
    use figtree_core::period::Period;
    use uuid::Uuid;

    fn views() -> String {
        std::fs::read_to_string(format!(
            "{}/../../spec/views.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("spec/views.json")
    }

    #[test]
    fn gl_columns_come_from_the_view() {
        let cols = columns(&views(), "GLVIEW1");
        assert!(cols.len() >= 4, "{}", cols.len());
        assert_eq!(cols[0].title, "General Ledger Account ID");
        assert_eq!(cols[0].width, 15);
    }

    #[test]
    fn money_columns_are_right_aligned_and_formatted() {
        let cols = vec![
            Column {
                title: "Account".into(),
                width: 8,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Debit".into(),
                width: 12,
                align: Align::Right,
                money: true,
            },
        ];
        let page = render_text(
            "SYNTHETIC PARITY FIXTURE",
            "General Ledger Trial Balance",
            "As of Dec 31, 2026",
            &cols,
            &[vec!["1000".into(), "1250.00".into()]],
        );
        let row = page.lines.last().unwrap();
        assert!(row.ends_with("1,250.00"), "{row}");
        assert_eq!(row.find("1000"), Some(0));
    }

    #[test]
    fn trial_balance_rows_match_the_company_ledger() {
        let mut chart = Chart::default();
        chart
            .add(Chart::new_account(
                "1000",
                "Synthetic Cash",
                AccountType::Cash,
            ))
            .unwrap();
        chart
            .add(Chart::new_account(
                "3000",
                "Synthetic Capital",
                AccountType::EquityDoesntClose,
            ))
            .unwrap();
        let entry = JournalEntry {
            id: Uuid::new_v4(),
            date: "12/05/26".into(),
            period: Period::new(2026, 12),
            reference: String::new(),
            description: "Synthetic funding".into(),
            reversing: false,
            rows: vec![
                JournalRow::debit(
                    "1000",
                    "funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
                JournalRow::credit(
                    "3000",
                    "funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
            ],
            posted: true,
        };
        let rows = trial_balance_rows(&chart, &[entry]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][2], "1,250.00");
        assert_eq!(rows[1][3], "1,250.00");
    }
}

/// One line of the Audit Trail Report (capture p-48): date, time, the user
/// (the reference prints "Not Available" when no user is signed on), the action,
/// the window the action came from, and the transaction it touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditLine {
    /// `YYYY-MM-DD HH:MM:SS`, as SQLite writes it.
    pub at: String,
    pub action: String,
    pub subject: String,
    pub detail: String,
}

/// The Audit Trail Report: eight columns and the "For the Period From … to …"
/// heading the reference prints.
pub fn audit_trail(company: &str, from: &str, to: &str, lines: &[AuditLine]) -> Report {
    let mut columns = vec![
        Column::new("Date", 10),
        Column::new("Time", 10),
        Column::new("User Name", 14),
        Column::new("Action", 9),
        Column::new("Window Name", 22),
        Column::new("Transaction ID", 15),
        Column::new("Transaction Reference", 22),
        Column::new("Amount", 13),
    ];
    columns[7].align = Align::Right;
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Audit Trail Report".to_string(),
            format!("For the Period From {from} to {to}"),
            "Filter Criteria includes: 1) All Actions.".to_string(),
        ],
        columns,
    );
    for line in lines {
        let (date, time) = line
            .at
            .split_once(' ')
            .map(|(d, t)| (d.to_string(), t.to_string()))
            .unwrap_or_else(|| (line.at.clone(), String::new()));
        out.row(vec![
            Cell::text(short_date(&date)),
            Cell::text(short_time(&time)),
            Cell::text("Not Available"),
            Cell::text(title_case(&line.action)),
            Cell::text(window_name(&line.subject)),
            Cell::text(line.detail.clone()),
            Cell::text(""),
            Cell::text(""),
        ]);
    }
    out
}

/// `2026-12-05` as `12/5/26`.
fn short_date(date: &str) -> String {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return date.to_string();
    }
    format!(
        "{}/{}/{}",
        parts[1].trim_start_matches('0'),
        parts[2].trim_start_matches('0'),
        &parts[0][2.min(parts[0].len())..]
    )
}

/// `09:10:00` as `9:10 AM`.
fn short_time(time: &str) -> String {
    let parts: Vec<&str> = time.split(':').collect();
    if parts.len() < 2 {
        return time.to_string();
    }
    let hour: u32 = parts[0].parse().unwrap_or(0);
    let minute = parts[1];
    let suffix = if hour < 12 { "AM" } else { "PM" };
    let hour = match hour % 12 {
        0 => 12,
        other => other,
    };
    format!("{hour}:{minute} {suffix}")
}

fn title_case(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The audit subject names the table that changed; the report names the window
/// the operator was in.
fn window_name(subject: &str) -> String {
    match subject {
        "account" => "Maintain Chart of Accounts",
        "item" => "Maintain Inventory Items",
        "item_move" => "Inventory Adjustments",
        "setting" => "Default Information",
        "journal" => "General Journal Entry",
        "party" => "Maintain Customers & Vendors",
        "party_document" => "Sales/Invoicing",
        other => other,
    }
    .to_string()
}

/// One printed column of a comparison statement: which computed figure it
/// shows, given the per-source values for the line.
#[derive(Clone, Copy)]
pub enum CmpCol {
    /// The amount of that source.
    Money(usize),
    /// A source less another source, as the variances print it.
    Diff { plus: usize, minus: usize },
    /// `plus` less `minus`, as a percentage of `minus`.
    Percent { plus: usize, minus: usize },
}

type Nets = Vec<(String, String, AccountType, Cents)>;

/// A budget as signed balances, so the statement flips credits the way it does
/// for posted amounts.
fn budget_nets(chart: &Chart, budget: &std::collections::BTreeMap<String, Cents>) -> Nets {
    chart
        .accounts()
        .iter()
        .map(|account| {
            let amount = budget.get(&account.number).copied().unwrap_or(Cents::ZERO);
            let balance = if section(account.kind) == Section::Income {
                Cents::ZERO - amount
            } else {
                amount
            };
            (
                account.number.clone(),
                account.description.clone(),
                account.kind,
                balance,
            )
        })
        .collect()
}

/// Entries posted in one month of one year.
fn in_period_ym(entries: &[JournalEntry], year: i32, month: u8) -> Vec<JournalEntry> {
    entries
        .iter()
        .filter(|entry| entry.period.year.0 == year && entry.period.month == month)
        .cloned()
        .collect()
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The last day of one month, leap years included.
/// The last day of one month, leap years included.
pub fn last_day_of(year: i32, month: u8) -> u8 {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// "December 31, 2026" for the fiscal year the period closes.
fn period_end_label(period: Period) -> String {
    let month = period.month.clamp(1, 12) as usize;
    let year = period.year.0;
    let day = last_day_of(year, month as u8);
    format!("{} {day}, {year}", MONTH_NAMES[month - 1])
}

/// One body for the three comparison statements the captures show (p-526 to
/// p-529): revenues, cost of sales, gross profit, expenses, net income, with a
/// column rule per printed column.
fn comparison_statement(
    company: &str,
    titles: Vec<String>,
    columns: &[(String, usize, CmpCol)],
    extra: &[&str],
    sources: &[Nets],
) -> Report {
    let count = sources.len();
    let mut cols = vec![Column {
        title: String::new(),
        width: 28,
        align: Align::Left,
        money: false,
    }];
    for (title, width, kind) in columns {
        cols.push(Column {
            title: title.to_string(),
            width: *width,
            align: Align::Right,
            money: !matches!(kind, CmpCol::Percent { .. }),
        });
    }
    let mut report = Report::new([vec![company.to_string()], titles].concat(), cols);
    if !extra.is_empty() {
        let mut cells = vec![Cell::text("")];
        cells.extend(extra.iter().map(|title| Cell::text(*title)));
        report.extra_header.push(cells);
    }
    let totals = |want: Section, credit_side: bool| -> Vec<Cents> {
        sources
            .iter()
            .map(|net| section_rows(net, want, credit_side, true).1)
            .collect()
    };
    let income = totals(Section::Income, true);
    let cos = totals(Section::CostOfSales, false);
    let expenses = totals(Section::Expenses, false);
    let gross: Vec<Cents> = (0..count).map(|at| income[at] - cos[at]).collect();
    let net: Vec<Cents> = (0..count).map(|at| gross[at] - expenses[at]).collect();
    let render = |values: &[Cents]| -> Vec<Cell> {
        columns
            .iter()
            .map(|(_, _, kind)| match *kind {
                CmpCol::Money(at) => Cell::amount(values[at]),
                CmpCol::Diff { plus, minus } => Cell::amount(values[plus] - values[minus]),
                CmpCol::Percent { plus, minus } => {
                    Cell::text(percent(values[plus] - values[minus], values[minus]))
                }
            })
            .collect()
    };
    // One section: a heading, its account lines, then the total.
    let section =
        |label: &str, want: Section, credit_side: bool, total: &[Cents], report: &mut Report| {
            report.row(vec![Cell::text(label)]);
            let rows = section_rows(&sources[0], want, credit_side, true).0;
            for (row, (text, _)) in rows.iter().enumerate() {
                let values: Vec<Cents> = sources
                    .iter()
                    .map(|net| {
                        section_rows(net, want, credit_side, true)
                            .0
                            .get(row)
                            .map(|entry| entry.1)
                            .unwrap_or(Cents::ZERO)
                    })
                    .collect();
                let description = text
                    .trim()
                    .split_once("  ")
                    .map(|(_, rest)| rest.to_string())
                    .unwrap_or_else(|| text.trim().to_string());
                let mut cells = vec![Cell::text(format!("    {description}"))];
                cells.extend(render(&values));
                report.row(cells);
            }
            let mut cells = vec![Cell::text(format!("Total {label}"))];
            cells.extend(render(total));
            report.subtotal(cells);
            report.row(Vec::new());
        };
    section("Revenues", Section::Income, true, &income, &mut report);
    section(
        "Cost of Sales",
        Section::CostOfSales,
        false,
        &cos,
        &mut report,
    );
    let mut cells = vec![Cell::text("Gross Profit")];
    cells.extend(render(&gross));
    report.subtotal(cells);
    report.row(Vec::new());
    section("Expenses", Section::Expenses, false, &expenses, &mut report);
    let mut cells = vec![Cell::text("Net Income")];
    cells.extend(render(&net));
    report.total(cells);
    report
}
/// `<Standard> Income 2 yrs` (capture p-526).
pub fn income_statement_two_years(
    company: &str,
    year: i32,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
) -> Report {
    let sources = [
        chart_nets(chart, &in_period(entries, period)),
        chart_nets(chart, &in_period_ym(entries, year - 1, period.month)),
        chart_nets(chart, &in_year(entries, year)),
        chart_nets(chart, &in_year(entries, year - 1)),
    ];
    comparison_statement(
        company,
        vec![
            "Income Statement".to_string(),
            format!("For the Twelve Months Ending {}", period_end_label(period)),
        ],
        &[
            (String::from("Current Month"), 14, CmpCol::Money(0)),
            (String::from("Current Month"), 14, CmpCol::Money(1)),
            (String::from("Year to Date"), 14, CmpCol::Money(2)),
            (String::from("Year to Date"), 14, CmpCol::Money(3)),
        ],
        &["This Year", "Last Year", "This Year", "Last Year"],
        &sources,
    )
}

/// `<Standard> Income/2 Budget-Per` and `-YTD` (captures p-527, p-528). The
/// caller passes the monthly budgets for the period report and the yearly ones
/// for the year-to-date report.
pub fn income_statement_two_budgets(
    company: &str,
    year_to_date: bool,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
    budget1: &std::collections::BTreeMap<String, Cents>,
    budget2: &std::collections::BTreeMap<String, Cents>,
) -> Report {
    let actual = if year_to_date {
        chart_nets(chart, &in_year(entries, period.year.0))
    } else {
        chart_nets(chart, &in_period(entries, period))
    };
    let sources = [
        actual,
        budget_nets(chart, budget1),
        budget_nets(chart, budget2),
    ];
    let word = if year_to_date {
        "Current Year"
    } else {
        "Current Month"
    };
    let title = if year_to_date {
        "Year to Date Income Statement"
    } else {
        "Period Income Statement"
    };
    comparison_statement(
        company,
        vec![
            title.to_string(),
            "Compared with Budget 1  and Budget 2".to_string(),
            format!("For the Twelve Months Ending {}", period_end_label(period)),
        ],
        &[
            (word.to_string(), 13, CmpCol::Money(0)),
            (word.to_string(), 13, CmpCol::Money(1)),
            (
                String::from("Variance"),
                13,
                CmpCol::Diff { plus: 1, minus: 0 },
            ),
            (word.to_string(), 13, CmpCol::Money(2)),
            (
                String::from("Variance"),
                13,
                CmpCol::Diff { plus: 2, minus: 0 },
            ),
        ],
        &["Actual", "Budget 1", "Budget 1", "Budget 2", "Budget 2"],
        &sources,
    )
}

/// `<Standard> Income/Budget-Per` (capture p-529).
pub fn income_statement_budget_last_year(
    company: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    period: Period,
    budget: &std::collections::BTreeMap<String, Cents>,
) -> Report {
    let sources = [
        chart_nets(chart, &in_period(entries, period)),
        budget_nets(chart, budget),
        chart_nets(
            chart,
            &in_period_ym(entries, period.year.0 - 1, period.month),
        ),
    ];
    comparison_statement(
        company,
        vec![
            "Period Income Statement".to_string(),
            "Compared with Budget and Last Year".to_string(),
            format!("For the Twelve Months Ending {}", period_end_label(period)),
        ],
        &[
            (String::from("Current Month"), 13, CmpCol::Money(0)),
            (String::from("Current Month"), 13, CmpCol::Money(1)),
            (
                String::from("Variance"),
                12,
                CmpCol::Diff { plus: 1, minus: 0 },
            ),
            (
                String::from("Variance"),
                9,
                CmpCol::Percent { plus: 1, minus: 0 },
            ),
            (String::from("Current Month"), 13, CmpCol::Money(2)),
            (
                String::from("Change from"),
                12,
                CmpCol::Diff { plus: 0, minus: 2 },
            ),
            (
                String::from("Percent"),
                9,
                CmpCol::Percent { plus: 0, minus: 2 },
            ),
        ],
        &[
            "Actual",
            "Budget",
            "Amount",
            "Percent",
            "Last Year",
            "Last Year",
            "Change",
        ],
        &sources,
    )
}

/// `<Standard> Working Trial Balance` (capture p-430): last year, this year,
/// two adjustment columns, the ending balance and a reference.
pub fn working_trial_balance(
    company: &str,
    as_of: &str,
    chart: &Chart,
    entries: &[JournalEntry],
    year: i32,
) -> Report {
    let net_for = |period_year: i32| -> Nets {
        let kept: Vec<JournalEntry> = entries
            .iter()
            .filter(|entry| entry.period.year.0 == period_year)
            .cloned()
            .collect();
        chart_nets(chart, &kept)
    };
    let last = net_for(year - 1);
    let current = net_for(year);
    let mut columns = vec![Column {
        title: String::new(),
        width: 26,
        align: Align::Left,
        money: false,
    }];
    for (title, width) in [
        ("Last FY Bal", 12),
        ("Current Bal", 12),
        ("Debit Adj", 10),
        ("Credit Adj", 10),
        ("End Bal", 12),
        ("Reference", 12),
    ] {
        columns.push(Column {
            title: title.to_string(),
            width,
            align: Align::Right,
            money: !matches!(title, "Reference"),
        });
    }
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Working Trial Balance".into(),
            format!("As of {as_of}"),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by ID. Report is printed with Accounts having Zero Amounts and in Detail Format."
            .into(),
    );
    for (index, (number, description, kind, balance)) in current.iter().enumerate() {
        if !kind.is_balance_sheet() {
            continue;
        }
        let last_balance = last.get(index).map(|row| row.3).unwrap_or(Cents::ZERO);
        report.row(vec![
            Cell::text(format!("{number}  {description}")),
            Cell::amount(last_balance),
            Cell::amount(*balance),
            Cell::text(""),
            Cell::text(""),
            Cell::amount(*balance),
            Cell::text(""),
        ]);
    }
    report
}

/// `<Standard> Budget` (capture p-429): one column per period end, income
/// statement accounts only, and the reference's empty message when nothing is
/// budgeted.
pub fn budget_report(
    company: &str,
    chart: &Chart,
    period: Period,
    monthly_budget: &std::collections::BTreeMap<String, Cents>,
) -> Report {
    let mut columns = vec![Column {
        title: String::new(),
        width: 28,
        align: Align::Left,
        money: false,
    }];
    for month in 1..=12u8 {
        columns.push(Column {
            title: format!("{}/{}/{}", month, 31, period.year.0),
            width: 10,
            align: Align::Right,
            money: true,
        });
    }
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Budget".into(),
            "Budget Name:".into(),
            format!(
                "For the Period From Jan 1, {} to Dec 31, {}",
                period.year.0, period.year.0
            ),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: 1) Types: Income Statement Accounts, Budget Description.".into(),
    );
    let mut any = false;
    for account in chart.accounts() {
        if matches!(
            section(account.kind),
            Section::Assets | Section::Liabilities | Section::Equity
        ) {
            continue;
        }
        let amount = monthly_budget
            .get(&account.number)
            .copied()
            .unwrap_or(Cents::ZERO);
        if amount.is_zero() {
            continue;
        }
        any = true;
        let mut cells = vec![Cell::text(format!(
            "{}  {}",
            account.number, account.description
        ))];
        cells.extend((0..12).map(|_| Cell::amount(amount)));
        report.row(cells);
    }
    if !any {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `<Standard> Account Variance` and `-Dual Budgets` (captures p-427, p-428):
/// one line per period end with the actual, the budget, the over amount and the
/// over percent, and a sub total for each account.
pub fn account_variance(
    company: &str,
    dual: bool,
    chart: &Chart,
    entries: &[JournalEntry],
    year: i32,
    monthly_budget: &std::collections::BTreeMap<String, Cents>,
) -> Report {
    let mut columns = vec![Column {
        title: String::new(),
        width: 22,
        align: Align::Left,
        money: false,
    }];
    let mut push = |title: &str, width: usize| {
        columns.push(Column {
            title: title.to_string(),
            width,
            align: Align::Right,
            money: true,
        });
    };
    push("Period End", 12);
    push("Actual Amount", 13);
    push("Budget Amount", 13);
    push("Over Amount", 12);
    push("Over Percent", 12);
    if dual {
        push("Budget 2 Amount", 15);
        push("Over 2 Amount", 14);
        push("Over 2 Percent", 14);
    }
    let title = if dual {
        "Account Variance - Dual Budgets"
    } else {
        "Account Variance"
    };
    let mut report = Report::new(
        vec![
            company.to_string(),
            title.to_string(),
            format!("For the Period From Jan 1, {year} to Dec 31, {year}"),
        ],
        columns,
    );
    report
        .titles
        .push("Filter Criteria includes: The Variance Calculation is Actual - Budget.".into());
    let month_nets: Vec<Nets> = (1..=12u8)
        .map(|month| {
            chart_nets(
                chart,
                &entries
                    .iter()
                    .filter(|entry| entry.period.year.0 == year && entry.period.month == month)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    for (index, account) in chart.accounts().iter().enumerate() {
        let credit = section(account.kind) == Section::Income;
        let budget = monthly_budget
            .get(&account.number)
            .copied()
            .unwrap_or(Cents::ZERO);
        let mut totals = [Cents::ZERO; 5];
        let mut printed = false;
        let mut lines: Vec<Vec<Cell>> = Vec::new();
        for (month, nets) in month_nets.iter().enumerate() {
            let balance = nets.get(index).map(|row| row.3).unwrap_or(Cents::ZERO);
            let actual = if credit {
                Cents::ZERO - balance
            } else {
                balance
            };
            if actual.is_zero() && budget.is_zero() {
                continue;
            }
            printed = true;
            let over = actual - budget;
            totals[0] += actual;
            totals[1] += budget;
            totals[2] += over;
            totals[3] += budget;
            totals[4] += over;
            let month_number = month as u8 + 1;
            let day = last_day_of(year, month_number);
            let mut cells = vec![Cell::text(String::new())];
            cells.push(Cell::text(format!(
                "{month_number}/{day}/{:02}",
                year % 100
            )));
            cells.push(Cell::amount(actual));
            cells.push(Cell::amount(budget));
            cells.push(Cell::amount(over));
            cells.push(Cell::text(percent(over, budget)));
            if dual {
                cells.push(Cell::amount(budget));
                cells.push(Cell::amount(over));
                cells.push(Cell::text(percent(over, budget)));
            }
            lines.push(cells);
        }
        if !printed {
            continue;
        }
        let mut first = lines[0].clone();
        first[0] = Cell::text(format!("{}  {}", account.number, account.description));
        lines[0] = first;
        for line in lines {
            report.row(line);
        }
        let mut cells = vec![Cell::text("Sub Total")];
        cells.push(Cell::text(""));
        cells.push(Cell::amount(totals[0]));
        cells.push(Cell::amount(totals[1]));
        cells.push(Cell::amount(totals[2]));
        cells.push(Cell::text(percent(totals[2], totals[1])));
        if dual {
            cells.push(Cell::amount(totals[3]));
            cells.push(Cell::amount(totals[4]));
            cells.push(Cell::text(percent(totals[4], totals[3])));
        }
        report.subtotal(cells);
        report.row(Vec::new());
    }
    report
}

/// `<Standard> Transaction Detail Report` (capture p-431): one line per posted
/// transaction dated `from` to `to` inclusive, with its type, reference, name
/// and amount. A transaction whose date cannot be read is in no range, so it is
/// left out.
pub fn transaction_detail(
    company: &str,
    from: figtree_core::arap::Date,
    to: figtree_core::arap::Date,
    entries: &[JournalEntry],
) -> Report {
    let long = |date: figtree_core::arap::Date| {
        let month = &MONTH_NAMES[usize::from(date.month.clamp(1, 12)) - 1][..3];
        format!("{month} {}, {}", date.day, date.year)
    };
    let columns = vec![
        Column {
            title: "Date".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Transaction Type".into(),
            width: 16,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Reference".into(),
            width: 14,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "ID  Name".into(),
            width: 20,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Amount".into(),
            width: 13,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Transaction Detail Report".into(),
            format!("For the Period From {} to {}", long(from), long(to)),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: 1) All Transaction Types. Report order is by Date. Report is printed in Summary Format."
            .into(),
    );
    let mut rows: Vec<(figtree_core::arap::Date, &JournalEntry)> = entries
        .iter()
        .filter(|entry| entry.posted)
        .filter_map(|entry| Some((figtree_core::arap::Date::parse(&entry.date).ok()?, entry)))
        .filter(|(date, _)| (from..=to).contains(date))
        .collect();
    rows.sort_by(|(a_date, a), (b_date, b)| {
        (a_date, &a.reference, a.id).cmp(&(b_date, &b.reference, b.id))
    });
    let empty = rows.is_empty();
    for (date, entry) in rows {
        let (debit, _) = entry.totals();
        report.row(vec![
            Cell::text(date.us_short()),
            Cell::text("General Journal"),
            Cell::text(entry.reference.clone()),
            Cell::text(entry.description.clone()),
            Cell::amount(debit),
        ]);
    }
    if empty {
        report.note = Some("This report contains no data.".into());
    }
    report
}
