//! Party and cash lists: the Vendor List and the Cash Requirements report.
//!
//! Layouts come from captures p-230 and p-232. The Vendor List carries no period
//! line, while Cash Requirements is dated "As of" and repeats a second header
//! row holding "Vendor" under "Vendor ID".

use crate::{money_cell, money_column, Align, Cell, Report};
use figtree_core::money::Cents;

/// One row of the Vendor List or the Customer List.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyListRow {
    pub id: String,
    pub name: String,
    pub contact: String,
    pub telephone: String,
    pub tax_id: String,
}

/// Builds the Vendor List or the Customer List. The two differ only in their
/// headings and filter sentence (captures p-230 and p-234).
pub fn party_list(
    company: &str,
    title: &str,
    filter: &str,
    headings: [&str; 5],
    rows: &[PartyListRow],
) -> Report {
    let columns = vec![
        money_column(headings[0], 20, Align::Left, false),
        money_column(headings[1], 26, Align::Left, false),
        money_column(headings[2], 24, Align::Left, false),
        money_column(headings[3], 18, Align::Left, false),
        money_column(headings[4], 18, Align::Left, false),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            title.to_string(),
            format!("Filter Criteria includes: {filter}"),
        ],
        columns,
    );
    if rows.is_empty() {
        // Both lists print the reference's own sentence when there is nobody to
        // list (capture p-234).
        out.note = Some("This report contains no data.".to_string());
        return out;
    }
    for row in rows {
        out.row(vec![
            Cell::text(row.id.clone()),
            Cell::text(row.name.clone()),
            Cell::text(row.contact.clone()),
            Cell::text(row.telephone.clone()),
            Cell::text(row.tax_id.clone()),
        ]);
    }
    out
}

/// One unpaid bill as Cash Requirements shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashRequirementRow {
    pub vendor_id: String,
    pub vendor_name: String,
    pub number: String,
    pub date: String,
    pub due: String,
    pub amount: Cents,
    pub discount: Cents,
    pub age: String,
}

pub fn cash_requirements(company: &str, as_of: &str, rows: &[CashRequirementRow]) -> Report {
    let columns = vec![
        money_column("Vendor ID", 20, Align::Left, false),
        money_column("Invoice/CM #", 14, Align::Left, false),
        money_column("Date", 10, Align::Left, false),
        money_column("Date Due", 10, Align::Left, false),
        money_column("Amount Due", 12, Align::Right, true),
        money_column("Disc Amt", 10, Align::Right, true),
        money_column("Age", 6, Align::Left, false),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Cash Requirements".to_string(),
            as_of.to_string(),
            "Filter Criteria includes: 1) Invoices Due (no discount available). Report order is by ID. \
             Report is printed in Detail Format."
                .to_string(),
        ],
        columns,
    );
    // The reference's second header row: "Vendor" sits under "Vendor ID".
    out.extra_header = vec![vec![
        Cell::text("Vendor"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
    ]];
    let mut amount = Cents::ZERO;
    let mut discount = Cents::ZERO;
    for row in rows {
        out.row(vec![
            Cell::text(row.vendor_id.clone()),
            Cell::text(row.number.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.due.clone()),
            money_cell(row.amount),
            money_cell(row.discount),
            Cell::text(row.age.clone()),
        ]);
        out.row(vec![
            Cell::text(row.vendor_name.clone()),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
            Cell::text(""),
        ]);
        amount += row.amount;
        discount += row.discount;
    }
    out.total(vec![
        Cell::text("Report Total"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        money_cell(amount),
        money_cell(discount),
        Cell::text(""),
    ]);
    out
}

pub fn vendor_list(company: &str, rows: &[PartyListRow]) -> Report {
    party_list(
        company,
        "Vendor List",
        "Report order is by ID.",
        ["Vendor ID", "Vendor", "Contact", "Telephone 1", "Tax Id No"],
        rows,
    )
}

pub fn customer_list(company: &str, rows: &[PartyListRow]) -> Report {
    party_list(
        company,
        "Customer List",
        "1) Customers only. Report order is by ID.",
        [
            "Customer ID",
            "Customer",
            "Bill To Contact",
            "Telephone 1",
            "Resale No",
        ],
        rows,
    )
}

/// One line of the Invoice Register (capture p-243).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceRegisterRow {
    pub number: String,
    pub date: String,
    pub quote: String,
    pub name: String,
    pub amount: Cents,
}

pub fn invoice_register(company: &str, period: &str, rows: &[InvoiceRegisterRow]) -> Report {
    let columns = vec![
        money_column("Invoice/CM #", 14, Align::Left, false),
        money_column("Date", 10, Align::Left, false),
        money_column("Quote No", 12, Align::Left, false),
        money_column("Name", 30, Align::Left, false),
        money_column("Amount", 14, Align::Right, true),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Invoice Register".to_string(),
            period.to_string(),
            "Filter Criteria includes: Report order is by Invoice/CM Number.".to_string(),
        ],
        columns,
    );
    if rows.is_empty() {
        out.note = Some("This report contains no data.".to_string());
        return out;
    }
    let mut total = Cents::ZERO;
    for row in rows {
        out.row(vec![
            Cell::text(row.number.clone()),
            Cell::text(row.date.clone()),
            Cell::text(row.quote.clone()),
            Cell::text(row.name.clone()),
            money_cell(row.amount),
        ]);
        total += row.amount;
    }
    // The reference labels this one "Total", not "Report Total".
    out.total(vec![
        Cell::text("Total"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        money_cell(total),
    ]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vendor_list_has_no_period_line_and_no_total() {
        let out = vendor_list(
            "SYNTHETIC PARITY FIXTURE",
            &[PartyListRow {
                id: "SYN-V1".into(),
                name: "Synthetic Vendor One".into(),
                contact: String::new(),
                telephone: String::new(),
                tax_id: String::new(),
            }],
        );
        // No period line: the reference goes straight to the filter sentence.
        assert_eq!(out.titles.len(), 3);
        assert_eq!(out.titles[0], "SYNTHETIC PARITY FIXTURE");
        assert_eq!(out.titles[1], "Vendor List");
        assert!(out.titles[2].starts_with("Filter Criteria includes:"));
        let text = out.render_text().lines.join("\n");
        assert!(text.contains("SYN-V1"), "{text}");
        assert!(!text.contains("Report Total"), "{text}");
    }

    #[test]
    fn the_customer_list_uses_its_own_headings_and_filter() {
        let out = customer_list("SYNTHETIC PARITY FIXTURE", &[]);
        let heads: Vec<&str> = out.columns.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(
            heads,
            [
                "Customer ID",
                "Customer",
                "Bill To Contact",
                "Telephone 1",
                "Resale No"
            ]
        );
        assert_eq!(
            out.titles[2],
            "Filter Criteria includes: 1) Customers only. Report order is by ID."
        );
        assert_eq!(out.note.as_deref(), Some("This report contains no data."));
    }

    #[test]
    fn the_invoice_register_labels_its_footer_total_not_report_total() {
        let out = invoice_register(
            "SYNTHETIC PARITY FIXTURE",
            "For the Period From Dec 1, 2026 to Dec 31, 2026",
            &[InvoiceRegisterRow {
                number: "INV-1".into(),
                date: "12/6/26".into(),
                quote: String::new(),
                name: "Synthetic Customer One".into(),
                amount: Cents::from_cents(100_000),
            }],
        );
        let text = out.render_text().lines.join("\n");
        assert!(text.contains("INV-1"), "{text}");
        assert!(text.contains("1,000.00"), "{text}");
        assert!(text.contains("Total"), "{text}");
        assert!(!text.contains("Report Total"), "{text}");
    }

    #[test]
    fn cash_requirements_is_dated_as_of_and_totals_the_money_columns() {
        let out = cash_requirements(
            "SYNTHETIC PARITY FIXTURE",
            "As of Dec 31, 2026",
            &[CashRequirementRow {
                vendor_id: "SYN-V1".into(),
                vendor_name: "Synthetic Vendor One".into(),
                number: "B-1".into(),
                date: "12/12/26".into(),
                due: "1/11/27".into(),
                amount: Cents::from_cents(50_000),
                discount: Cents::ZERO,
                age: "0".into(),
            }],
        );
        let text = out.render_text().lines.join("\n");
        assert!(text.contains("As of Dec 31, 2026"), "{text}");
        assert!(text.contains("500.00"), "{text}");
        assert!(text.contains("Report Total"), "{text}");
        let header = text
            .lines()
            .position(|l| l.starts_with("Vendor ID"))
            .unwrap();
        assert!(text.lines().nth(header + 1).unwrap().trim() == "Vendor");
    }
}
