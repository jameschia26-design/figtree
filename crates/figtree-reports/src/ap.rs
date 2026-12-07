//! Accounts Payable reports that read the stored orders and vendors: the
//! Purchase Order Journal (capture p-457) and the 1099 Vendor Report
//! (capture p-449).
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

fn money(title: &str, width: usize) -> Column {
    Column {
        title: title.into(),
        width,
        align: Align::Right,
        money: true,
    }
}

/// One line of the Purchase Order Journal.
pub struct PoLine {
    pub date: String,
    pub account: String,
    pub account_description: String,
    pub po_number: String,
    pub description: String,
    pub debit: Cents,
    pub credit: Cents,
}

/// `Purchase Order Journal`: each ordered line against its account, balanced by
/// the payable.
pub fn purchase_order_journal(company: &str, period: &str, rows: &[PoLine]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Purchase Orders Journal".into(),
            period.to_string(),
        ],
        vec![
            text("Date", 11),
            text("Account ID\nAccount Description", 26),
            text("PO No", 12),
            text("Line Description", 26),
            money("Debit Amount", 14),
            money("Credit Amount", 14),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Date. Report is printed in Detail Format."
            .into(),
    );
    let mut debit = Cents::ZERO;
    let mut credit = Cents::ZERO;
    for row in rows {
        debit += row.debit;
        credit += row.credit;
        report.row(vec![
            Cell::text(row.date.clone()),
            Cell::text(format!("{}\n{}", row.account, row.account_description)),
            Cell::text(row.po_number.clone()),
            Cell::text(row.description.clone()),
            Cell::amount(row.debit),
            Cell::amount(row.credit),
        ]);
    }
    report.subtotal(vec![
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(debit),
        Cell::amount(credit),
    ]);
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One 1099 payment made to a vendor.
pub struct VendorPayment {
    pub vendor_id: String,
    pub vendor: String,
    pub kind: String,
    pub box_number: String,
    pub box_description: String,
    pub date: String,
    pub transaction: String,
    pub amount: Cents,
    pub limit: Cents,
}

/// `1099 Vendor Report`: what was paid to each 1099 vendor this year, and
/// whether the reporting limit was met.
pub fn vendor_1099(company: &str, year: i64, rows: &[VendorPayment]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "1099 Vendor Report".into(),
            format!("For the Year {year}"),
        ],
        vec![
            text("Vendor ID\nVendor", 22),
            text("1099 Type", 11),
            text("1099 Box\nBox Desc.", 16),
            text("Date", 11),
            text("Trans No", 12),
            money("Trans Amount", 14),
            text("Limit Met?", 11),
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Vendor ID. Report is printed in Detail Format."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.vendor_id, row.vendor)),
            Cell::text(row.kind.clone()),
            Cell::text(format!("{}\n{}", row.box_number, row.box_description)),
            Cell::text(row.date.clone()),
            Cell::text(row.transaction.clone()),
            Cell::amount(row.amount),
            Cell::text(if row.amount >= row.limit { "Yes" } else { "No" }),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One transmitted electronic payment (capture p-454).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ElectronicPaymentRow {
    pub check: String,
    #[serde(default)]
    pub send_by: String,
    #[serde(default)]
    pub pay_on: String,
    #[serde(default)]
    pub payee: String,
    #[serde(default)]
    pub cash_account: String,
    #[serde(default)]
    pub amount: Cents,
    #[serde(default)]
    pub status: String,
}

/// `Electronic Payment Register` (capture p-454).
pub fn electronic_payment_register(
    company: &str,
    period: &str,
    rows: &[ElectronicPaymentRow],
) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Electronic Payment Register".into(),
            period.to_string(),
        ],
        vec![
            text("Check Number", 15),
            text("Send By", 10),
            text("Pay On", 10),
            text("Payee", 30),
            text("Cash Account", 14),
            money("Amount", 11),
            text("Check Status", 13),
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Pay On Date.".into());
    for row in rows {
        report.row(vec![
            Cell::text(row.check.clone()),
            Cell::text(row.send_by.clone()),
            Cell::text(row.pay_on.clone()),
            Cell::text(row.payee.clone()),
            Cell::text(row.cash_account.clone()),
            Cell::amount(row.amount),
            Cell::text(row.status.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}
