//! Job reports, laid out from captures p-507 to p-518. The reference prints its
//! group captions stacked over their columns, which the engine renders as a
//! multi-line column title.
use crate::lists::qty_text;
use crate::{Align, Cell, Column, Report};
use figtree_core::money::Cents;

fn text(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Left,
        money: false,
    }
}

fn right(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Right,
        money: false,
    }
}

fn money(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Right,
        money: true,
    }
}

fn titled(company: &str, title: &str, extra: Option<&str>, columns: Vec<Column>) -> Report {
    let mut titles = vec![company.to_string(), title.to_string()];
    if let Some(extra) = extra {
        titles.push(extra.to_string());
    }
    Report::new(titles, columns)
}

/// One job on the job lists and the master file list.
#[derive(Default)]
pub struct JobRow {
    pub code: String,
    pub description: String,
    pub supervisor: String,
    pub for_customer: String,
    pub job_type: String,
    pub address1: String,
    pub address2: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub second_contact: String,
    pub special: String,
    pub site_phone: String,
    pub contract_date: String,
    pub work_phone: String,
    pub starting: String,
    pub ending: String,
    pub active: bool,
    pub est_revenue: Cents,
    pub est_expense: Cents,
    pub po_number: String,
    pub percent_complete: String,
}

/// `Job List` (capture p-513).
pub fn job_list(company: &str, rows: &[JobRow]) -> Report {
    let mut report = titled(
        company,
        "Job List",
        None,
        vec![
            text("Job ID", 12),
            text("Job Description", 24),
            text("Starting", 11),
            text("Ending", 11),
            text("For Customer", 20),
            text("PO Number", 12),
            right("% Complete", 11),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Description.".into());
    for row in rows {
        report.row(vec![
            Cell::text(row.code.clone()),
            Cell::text(row.description.clone()),
            Cell::text(row.starting.clone()),
            Cell::text(row.ending.clone()),
            Cell::text(row.for_customer.clone()),
            Cell::text(row.po_number.clone()),
            Cell::text(row.percent_complete.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Job Master File List` (capture p-514): every stored field.
pub fn job_master_file(company: &str, rows: &[JobRow]) -> Report {
    let mut report = titled(
        company,
        "Job Master File List",
        None,
        vec![
            text(
                "Job ID\nJob Description\nSupervisor\nFor Customer\nJob Type",
                26,
            ),
            text(
                "Address Line 1\nAddress Line 2\nCity\nState\nZip\nCountry",
                26,
            ),
            text(
                "Second Contact\nSpecial Instruct\nSite Phone #\nContract Date\nWork Phone #\nStarting\nEnding",
                22,
            ),
            text("Active?", 9),
            money("Est Revenue", 13),
            money("Est Expense", 13),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Description.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!(
                "{}\n{}\n{}\n{}\n{}",
                row.code, row.description, row.supervisor, row.for_customer, row.job_type
            )),
            Cell::text(format!(
                "{}\n{}\n{}\n{}\n{}\n{}",
                row.address1, row.address2, row.city, row.state, row.zip, row.country
            )),
            Cell::text(format!(
                "{}\n{}\n{}\n{}\n{}\n{}\n{}",
                row.second_contact,
                row.special,
                row.site_phone,
                row.contract_date,
                row.work_phone,
                row.starting,
                row.ending
            )),
            Cell::text(if row.active { "Yes" } else { "No" }),
            Cell::amount(row.est_revenue),
            Cell::amount(row.est_expense),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One phase on the Phase List (capture p-517).
pub struct PhaseRow {
    pub id: String,
    pub description: String,
    pub cost_type: String,
    pub cost_codes: String,
    pub active: bool,
}

/// `Phase List` (capture p-517).
pub fn phase_list(company: &str, rows: &[PhaseRow]) -> Report {
    let mut report = titled(
        company,
        "Phase List",
        None,
        vec![
            text("Phase ID", 14),
            text("Phase Description", 30),
            text("Cost Type", 16),
            text("Cost Codes", 12),
            text("Active?", 9),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: 1) Types. Report order is by Description.".into());
    for row in rows {
        report.row(vec![
            Cell::text(row.id.clone()),
            Cell::text(row.description.clone()),
            Cell::text(row.cost_type.clone()),
            Cell::text(row.cost_codes.clone()),
            Cell::text(if row.active { "Yes" } else { "No" }),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One cost code on the Cost Code List (capture p-507).
pub struct CostCodeRow {
    pub id: String,
    pub description: String,
    pub cost_type: String,
    pub active: bool,
}

/// `Cost Code List` (capture p-507).
pub fn cost_code_list(company: &str, rows: &[CostCodeRow]) -> Report {
    let mut report = titled(
        company,
        "Cost Code List",
        None,
        vec![
            text("Cost Code ID", 14),
            text("Cost Code Description", 30),
            text("Cost Type", 18),
            text("Active?", 9),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: 1) Types. Report order is by Description.".into());
    for row in rows {
        report.row(vec![
            Cell::text(row.id.clone()),
            Cell::text(row.description.clone()),
            Cell::text(row.cost_type.clone()),
            Cell::text(if row.active { "Yes" } else { "No" }),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One posted journal row tagged with a job.
pub struct LedgerRow {
    pub job: String,
    pub phase: String,
    pub cost_code: String,
    pub account: String,
    pub date: String,
    pub description: String,
    pub journal: String,
    pub reference: String,
    pub debit: Cents,
    pub credit: Cents,
    pub net: Cents,
}

/// `Job Ledger` (capture p-512).
pub fn job_ledger(company: &str, period: &str, rows: &[LedgerRow]) -> Report {
    let mut report = titled(
        company,
        "Job Ledger Report",
        Some(period),
        vec![
            text("Job ID", 10),
            text("Phase ID", 9),
            text("Cost Code ID", 11),
            text("GL Acct ID", 10),
            text("Trx Date", 10),
            text("Trans Description", 28),
            text("Jrnl", 6),
            text("Trans Ref", 10),
            money("Debit Amt", 12),
            money("Credit Amt", 12),
            money("Net Dr/(Cr)", 12),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by ID. Report is printed including Balance Forward."
            .into(),
    );
    let mut debit = Cents::ZERO;
    let mut credit = Cents::ZERO;
    for row in rows {
        debit += row.debit;
        credit += row.credit;
        report.row(vec![
            Cell::text(row.job.clone()),
            Cell::text(row.phase.clone()),
            Cell::text(row.cost_code.clone()),
            Cell::text(row.account.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.description.clone()),
            Cell::text(row.journal.clone()),
            Cell::text(row.reference.clone()),
            Cell::amount(row.debit),
            Cell::amount(row.credit),
            Cell::amount(row.net),
        ]);
    }
    report.subtotal(vec![
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(debit),
        Cell::amount(credit),
        Cell::amount(debit - credit),
    ]);
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One job and cost type on the Job Costs by Type report (capture p-510).
pub struct TypeRow {
    pub job: String,
    pub cost_type: String,
    pub est_units: String,
    pub act_units: String,
    pub est_expense: Cents,
    pub act_expense: Cents,
}

/// `Job Costs by Type` (capture p-510).
pub fn job_costs_by_type(company: &str, as_of: &str, rows: &[TypeRow]) -> Report {
    let mut report = titled(
        company,
        "Job Costs by Type",
        Some(as_of),
        vec![
            text("Job ID", 12),
            text("Cost Type", 14),
            right("Est. Exp. Units", 14),
            right("Act. Exp. Units", 14),
            right("Diff. Exp. Units", 14),
            money("Est. Expenses", 15),
            money("Act. Expenses", 15),
            money("Diff. Expenses", 15),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(row.job.clone()),
            Cell::text(row.cost_type.clone()),
            Cell::text(row.est_units.clone()),
            Cell::text(row.act_units.clone()),
            Cell::text(row.act_units.clone()),
            Cell::amount(row.est_expense),
            Cell::amount(row.act_expense),
            Cell::amount(row.act_expense - row.est_expense),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One line of the Job Register (capture p-516).
pub struct RegisterRow {
    pub job: String,
    pub description: String,
    pub for_customer: String,
    pub phase: String,
    pub cost_code: String,
    pub account: String,
    pub progress: String,
    pub amount: Cents,
}

/// `Job Register` (capture p-516).
pub fn job_register(company: &str, period: &str, rows: &[RegisterRow]) -> Report {
    let mut report = titled(
        company,
        "Job Register",
        Some(period),
        vec![
            text("Job ID\nJob Description\nFor Customer", 24),
            text("Phase ID", 10),
            text("Cost Code ID", 12),
            text("GL Acct ID", 11),
            text("Progress Status", 15),
            money("Amount", 12),
            money("Totals", 12),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by ID. Report is printed including Balance Forward."
            .into(),
    );
    let mut total = Cents::ZERO;
    for row in rows {
        total += row.amount;
        report.row(vec![
            Cell::text(format!(
                "{}\n{}\n{}",
                row.job, row.description, row.for_customer
            )),
            Cell::text(row.phase.clone()),
            Cell::text(row.cost_code.clone()),
            Cell::text(row.account.clone()),
            Cell::text(row.progress.clone()),
            Cell::amount(row.amount),
            Cell::amount(row.amount),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Totals"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(total),
    ]);
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One line of the Job Profitability Report (capture p-515).
pub struct ProfitRow {
    pub job: String,
    pub phase: String,
    pub cost_code: String,
    pub account: String,
    pub revenue: Cents,
    pub expense: Cents,
}

/// `Job Profitability Report` (capture p-515).
pub fn job_profitability(company: &str, period: &str, rows: &[ProfitRow]) -> Report {
    let mut report = titled(
        company,
        "Job Profitability Report",
        Some(period),
        vec![
            text("Job ID", 12),
            text("Phase ID", 10),
            text("Cost Code ID", 12),
            text("GL Acct ID", 11),
            money("Actual Rev.", 13),
            money("Actual Exp.", 13),
            money("Profit $", 12),
            right("Profit %", 10),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by ID. Report is printed including Balance Forward."
            .into(),
    );
    let mut revenue = Cents::ZERO;
    let mut expense = Cents::ZERO;
    for row in rows {
        revenue += row.revenue;
        expense += row.expense;
        let profit = row.revenue - row.expense;
        report.row(vec![
            Cell::text(row.job.clone()),
            Cell::text(row.phase.clone()),
            Cell::text(row.cost_code.clone()),
            Cell::text(row.account.clone()),
            Cell::amount(row.revenue),
            Cell::amount(row.expense),
            Cell::amount(profit),
            Cell::text(crate::percent(profit, row.revenue)),
        ]);
    }
    let profit = revenue - expense;
    report.subtotal(vec![
        Cell::text("Totals"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(revenue),
        Cell::amount(expense),
        Cell::amount(profit),
        Cell::text(crate::percent(profit, revenue)),
    ]);
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One expense line on the Unbilled Job Expense report (capture p-518).
pub struct UnbilledRow {
    pub job: String,
    pub for_customer: String,
    pub account: String,
    pub phase: String,
    pub cost_code: String,
    pub journal: String,
    pub reference: String,
    pub date: String,
    pub description: String,
    pub activity: String,
}

/// `Unbilled Job Expense` (capture p-518).
pub fn unbilled_job_expense(company: &str, period: &str, rows: &[UnbilledRow]) -> Report {
    let mut report = titled(
        company,
        "Unbilled Job Expense",
        Some(period),
        vec![
            text("Job ID\nFor Customer", 20),
            text("GL Acct ID", 10),
            text("Phase ID", 9),
            text("Cost Code ID", 11),
            text("Jrnl", 6),
            text("Trans Ref", 10),
            text("Trx Date", 10),
            text("Trans Description", 24),
            text("Activity", 10),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.job, row.for_customer)),
            Cell::text(row.account.clone()),
            Cell::text(row.phase.clone()),
            Cell::text(row.cost_code.clone()),
            Cell::text(row.journal.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.description.clone()),
            Cell::text(row.activity.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One estimate line kept against a job (captures p-508, p-509, p-511).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct EstimateRow {
    pub job: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub customer: String,
    #[serde(default)]
    pub phase: String,
    #[serde(default)]
    pub cost_code: String,
    #[serde(default)]
    pub est_units: String,
    #[serde(default)]
    pub act_units: String,
    #[serde(default)]
    pub est_amount: Cents,
    #[serde(default)]
    pub act_amount: Cents,
}

fn estimate_columns(trailing: &[&str]) -> Vec<Column> {
    let mut columns = vec![
        Column {
            title: "Job ID\nJob Description\nFor Customer".into(),
            width: 18,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Phase ID".into(),
            width: 8,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Cost Code ID".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
    ];
    for title in trailing {
        let money = title.contains("Expense") || title.contains("Revenue");
        columns.push(Column {
            title: (*title).to_string(),
            width: if title.ends_with("Units") { 15 } else { 14 },
            align: Align::Right,
            money,
        });
    }
    columns
}

fn units(text: &str) -> String {
    if text.is_empty() {
        String::new()
    } else {
        qty_text(text.parse::<i64>().unwrap_or(0))
    }
}

fn diff(est: &str, act: &str) -> String {
    let est: i64 = est.parse().unwrap_or(0);
    let act: i64 = act.parse().unwrap_or(0);
    qty_text(act - est)
}

/// `Job Estimates` (capture p-511).
pub fn job_estimates(company: &str, as_of: &str, rows: &[EstimateRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Job Estimates".into(),
            format!("As of {as_of}"),
        ],
        estimate_columns(&["Est. Exp. Units", "Est. Expenses"]),
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!(
                "{}\n{}\n{}",
                row.job, row.description, row.customer
            )),
            Cell::text(row.phase.clone()),
            Cell::text(row.cost_code.clone()),
            Cell::text(units(&row.est_units)),
            Cell::amount(row.est_amount),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Estimated Job Expenses` (capture p-508).
pub fn estimated_job_expenses(company: &str, as_of: &str, rows: &[EstimateRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Estimated Job Expenses".into(),
            format!("As of {as_of}"),
        ],
        estimate_columns(&[
            "Est. Exp. Units",
            "Act. Exp. Units",
            "Diff. Exp. Units",
            "Est. Expense",
            "Act. Expense",
            "Diff. Expenses",
        ]),
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!(
                "{}\n{}\n{}",
                row.job, row.description, row.customer
            )),
            Cell::text(row.phase.clone()),
            Cell::text(row.cost_code.clone()),
            Cell::text(units(&row.est_units)),
            Cell::text(units(&row.act_units)),
            Cell::text(diff(&row.est_units, &row.act_units)),
            Cell::amount(row.est_amount),
            Cell::amount(row.act_amount),
            Cell::amount(row.act_amount - row.est_amount),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Estimated Job Revenue` (capture p-509).
pub fn estimated_job_revenue(company: &str, as_of: &str, rows: &[EstimateRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Estimated Job Revenue".into(),
            format!("As of {as_of}"),
        ],
        estimate_columns(&["Est. Revenue", "Act. Revenue", "Diff. Revenue"]),
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!(
                "{}\n{}\n{}",
                row.job, row.description, row.customer
            )),
            Cell::text(row.phase.clone()),
            Cell::text(row.cost_code.clone()),
            Cell::amount(row.est_amount),
            Cell::amount(row.act_amount),
            Cell::amount(row.act_amount - row.est_amount),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}
