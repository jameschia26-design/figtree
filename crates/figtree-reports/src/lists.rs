//! Party and cash lists: the Vendor List and the Cash Requirements report.
//!
//! Layouts come from captures p-230 and p-232. The Vendor List carries no period
//! line, while Cash Requirements is dated "As of" and repeats a second header
//! row holding "Vendor" under "Vendor ID".

use crate::{money_cell, money_column, Align, Cell, Report};
use figtree_core::money::Cents;

/// One row of the Vendor List.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorListRow {
    pub id: String,
    pub name: String,
    pub contact: String,
    pub telephone: String,
    pub tax_id: String,
}

pub fn vendor_list(company: &str, rows: &[VendorListRow]) -> Report {
    let columns = vec![
        money_column("Vendor ID", 20, Align::Left, false),
        money_column("Vendor", 26, Align::Left, false),
        money_column("Contact", 24, Align::Left, false),
        money_column("Telephone 1", 18, Align::Left, false),
        money_column("Tax Id No", 18, Align::Left, false),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Vendor List".to_string(),
            "Filter Criteria includes: Report order is by ID.".to_string(),
        ],
        columns,
    );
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
    out.extra_header = Some(vec![
        Cell::text("Vendor"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
    ]);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vendor_list_has_no_period_line_and_no_total() {
        let out = vendor_list(
            "SYNTHETIC PARITY FIXTURE",
            &[VendorListRow {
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
