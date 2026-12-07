//! The Time and Expense reports, laid out from captures p-497 to p-506. Column
//! captions that the reference prints as a group over several columns are
//! stacked into the first column, so the printed rows line up as captured.
use crate::{Align, Cell, Column, Report};
use figtree_core::arap::Date;
use figtree_core::money::Cents;

fn text(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Left,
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

fn right(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Right,
        money: false,
    }
}

/// One ticket as the reports print it.
pub struct TicketRow {
    pub number: String,
    pub date: String,
    pub kind: String,
    pub recorded_by_id: String,
    pub recorded_by_name: String,
    pub employee_id: String,
    pub employee_name: String,
    pub employee_or_vendor: String,
    pub customer_id: String,
    pub customer_name: String,
    pub item: String,
    pub item_name: String,
    pub invoice_number: String,
    pub billing_status: String,
    pub unit_duration: String,
    pub billing_amount: Cents,
    pub reimbursable: bool,
    pub applied_to_invoice: bool,
    pub applied_to_payroll: bool,
    pub pay_method: String,
    pub pay_frequency: String,
}

fn body(company: &str, title: &str, period: &str, columns: Vec<Column>) -> Report {
    Report::new(
        vec![company.to_string(), title.to_string(), period.to_string()],
        columns,
    )
}

/// `Time Ticket Register` (capture p-506).
pub fn time_ticket_register(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Time Ticket Register",
        period,
        vec![
            text("Ticket Number", 13),
            text("Ticket Date", 11),
            text("Recorded by ID", 14),
            text("Item ID", 12),
            text("Completed for ID", 16),
            text("Billing Status", 14),
            money("Billing Amount", 14),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Ticket Number.".into());
    for row in rows.iter().filter(|row| row.kind == "Time") {
        report.row(vec![
            Cell::text(row.number.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.recorded_by_id.clone()),
            Cell::text(row.item.clone()),
            Cell::text(row.customer_id.clone()),
            Cell::text(row.billing_status.clone()),
            Cell::amount(row.billing_amount),
        ]);
    }
    if report.lines.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Expense Ticket Register` (capture p-499), the same columns for expenses.
pub fn expense_ticket_register(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Expense Ticket Register",
        period,
        vec![
            text("Ticket Number", 13),
            text("Ticket Date", 11),
            text("Recorded by ID", 14),
            text("Item ID", 12),
            text("Completed for ID", 16),
            text("Billing Status", 14),
            money("Billing Amount", 14),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Ticket Number.".into());
    for row in rows.iter().filter(|row| row.kind == "Expense") {
        report.row(vec![
            Cell::text(row.number.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.recorded_by_id.clone()),
            Cell::text(row.item.clone()),
            Cell::text(row.customer_id.clone()),
            Cell::text(row.billing_status.clone()),
            Cell::amount(row.billing_amount),
        ]);
    }
    if report.lines.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Employee Time` (capture p-498): one line per employee and billing status.
pub fn employee_time(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Employee Time",
        period,
        vec![
            text("Employee ID\nEmployee Name", 24),
            text("Billing Status", 16),
            right("Unit Duration", 14),
            money("Billing Amount", 15),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Employee ID. Report is printed Summarized By: Billing Status."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.employee_id, row.employee_name)),
            Cell::text(row.billing_status.clone()),
            Cell::text(row.unit_duration.clone()),
            Cell::amount(row.billing_amount),
        ]);
    }
    if report.lines.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Ticket Listing by Customer` (capture p-502), summarised by item.
pub fn ticket_listing_by_customer(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Ticket Listing by Customer",
        period,
        vec![
            text("For Customer ID\nFor Customer Description", 26),
            text("Item ID", 14),
            text("Item Description", 24),
            money("Billing Amount", 15),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by For Customer ID. Report is printed Summarized By: Item ID."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.customer_id, row.customer_name)),
            Cell::text(row.item.clone()),
            Cell::text(row.item_name.clone()),
            Cell::amount(row.billing_amount),
        ]);
    }
    if report.lines.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Tickets Recorded By` (capture p-503).
pub fn tickets_recorded_by(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Tickets Recorded By",
        period,
        vec![
            text("Recorded by ID\nRecorded by Name", 20),
            text("Employee/Vendor", 18),
            text("Ticket Number", 13),
            text("Ticket Date", 11),
            text("Ticket Type", 11),
            text("Item ID", 12),
            money("Billing Amount", 14),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Recorded by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.recorded_by_id, row.recorded_by_name)),
            Cell::text(row.employee_or_vendor.clone()),
            Cell::text(row.number.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.kind.clone()),
            Cell::text(row.item.clone()),
            Cell::amount(row.billing_amount),
        ]);
    }
    if report.lines.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Tickets Used in Sales Invoicing` (capture p-504).
pub fn tickets_used_in_invoicing(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Tickets Used in Sales Invoicing",
        period,
        vec![
            text("For Customer ID\nFor Customer Description", 26),
            text("Invoice Number", 14),
            text("Ticket Number", 13),
            text("Item ID\nItem Description", 22),
            money("Billing Amount", 15),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by For Customer ID.".into());
    for row in rows.iter().filter(|row| row.applied_to_invoice) {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.customer_id, row.customer_name)),
            Cell::text(row.invoice_number.clone()),
            Cell::text(row.number.clone()),
            Cell::text(format!("{}\n{}", row.item, row.item_name)),
            Cell::amount(row.billing_amount),
        ]);
    }
    if report.lines.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Tickets by Item ID` (capture p-505).
pub fn tickets_by_item(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Tickets by Item ID",
        period,
        vec![
            text("Item ID\nItem Description", 24),
            text("Ticket Number\nTicket Date", 15),
            text("Recorded by ID", 14),
            right("Unit Duration", 13),
            money("Billing Amount", 14),
            money("Total Billing", 13),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Item ID. Report is printed in Detailed Format."
            .into(),
    );
    let mut total = Cents::ZERO;
    for row in rows {
        total += row.billing_amount;
        report.row(vec![
            Cell::text(format!("{}\n{}", row.item, row.item_name)),
            Cell::text(format!("{}\n{}", row.number, row.date)),
            Cell::text(row.recorded_by_id.clone()),
            Cell::text(row.unit_duration.clone()),
            Cell::amount(row.billing_amount),
            Cell::amount(row.billing_amount),
        ]);
    }
    report.subtotal(vec![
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

/// `Payroll Time Sheet` (capture p-500).
pub fn payroll_time_sheet(company: &str, as_of: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Payroll Time Sheet",
        &format!("As of {as_of}"),
        vec![
            text("Employee ID\nEmployee Name\nPay Method\nFrequency", 22),
            text("Ticket Number", 13),
            text("Ticket Date", 11),
            text("PR-Used?", 10),
            right("Unit Duration", 13),
            right("Total Unit Duration", 18),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Employee ID.".into());
    let mut total = String::new();
    for row in rows {
        total = row.unit_duration.clone();
        report.row(vec![
            Cell::text(format!(
                "{}\n{}\n{}\n{}",
                row.employee_id, row.employee_name, row.pay_method, row.pay_frequency
            )),
            Cell::text(row.number.clone()),
            Cell::text(row.date.clone()),
            Cell::text(if row.applied_to_payroll { "Yes" } else { "No" }),
            Cell::text(row.unit_duration.clone()),
            Cell::text(row.unit_duration.clone()),
        ]);
    }
    report.subtotal(vec![
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(total),
    ]);
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Reimbursable Employee Expense` (capture p-501).
pub fn reimbursable_employee_expense(company: &str, period: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Reimbursable Employee Expense",
        period,
        vec![
            text("Employee ID\nEmployee Name", 22),
            text("AR-Used?", 10),
            text("For Customer ID", 16),
            text("Item ID\nItem Description", 24),
            money("Billing Amount", 14),
            money("Total Billing", 13),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Employee ID.".into());
    let mut total = Cents::ZERO;
    for row in rows.iter().filter(|row| row.reimbursable) {
        total += row.billing_amount;
        report.row(vec![
            Cell::text(format!("{}\n{}", row.employee_id, row.employee_name)),
            Cell::text(if row.applied_to_invoice { "Yes" } else { "No" }),
            Cell::text(row.customer_id.clone()),
            Cell::text(format!("{}\n{}", row.item, row.item_name)),
            Cell::amount(row.billing_amount),
            Cell::amount(row.billing_amount),
        ]);
    }
    report.subtotal(vec![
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

/// `Aged Tickets` (capture p-497): billing amounts by age of the ticket.
pub fn aged_tickets(company: &str, as_of: &str, rows: &[TicketRow]) -> Report {
    let mut report = body(
        company,
        "Aged Tickets",
        &format!("As of {as_of}"),
        vec![
            text("For Customer ID\nTicket Number", 22),
            money("0-30", 11),
            money("31-60", 11),
            money("61-90", 11),
            money("Over 90 days", 13),
            money("Billing Amount", 14),
            money("Total Billing", 13),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by For Customer ID. Report is printed in Detailed Format."
            .into(),
    );
    let as_of_date = Date::parse(as_of).ok();
    let mut buckets = [Cents::ZERO; 4];
    for row in rows {
        let age = match (Date::parse(&row.date).ok(), as_of_date) {
            (Some(date), Some(as_of_date)) => date.days_until(as_of_date),
            _ => 0,
        };
        let bucket = match age {
            i64::MIN..=30 => 0,
            31..=60 => 1,
            61..=90 => 2,
            _ => 3,
        };
        buckets[bucket] += row.billing_amount;
        let mut cells = vec![Cell::text(format!("{}\n{}", row.customer_id, row.number))];
        for (index, amount) in buckets.iter().enumerate() {
            cells.push(if index == bucket {
                Cell::amount(*amount)
            } else {
                Cell::text("")
            });
        }
        cells.push(Cell::amount(row.billing_amount));
        cells.push(Cell::amount(row.billing_amount));
        report.row(cells);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}
