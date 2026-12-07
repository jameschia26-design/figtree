//! Party and cash lists: the Vendor List and the Cash Requirements report.
//!
//! Layouts come from captures p-230 and p-232. The Vendor List carries no period
//! line, while Cash Requirements is dated "As of" and repeats a second header
//! row holding "Vendor" under "Vendor ID".

use crate::{money_cell, money_column, Align, Cell, Column, Report};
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

/// A plain list: a title, a filter line and as many text columns as the caller
/// wants. The reference's own pages for these lists were never captured, so the
/// column sets are help-derived and named in each caller.
pub fn text_list(
    company: &str,
    title: &str,
    filter: &str,
    headings: &[&str],
    rows: &[Vec<String>],
) -> Report {
    let columns = headings
        .iter()
        .map(|heading| money_column(heading, 20, Align::Left, false))
        .collect();
    let mut out = Report::new(
        vec![
            company.to_string(),
            title.to_string(),
            format!("Filter Criteria includes: {filter}"),
        ],
        columns,
    );
    if rows.is_empty() {
        out.note = Some("This report contains no data.".to_string());
        return out;
    }
    for row in rows {
        out.row(row.iter().cloned().map(Cell::text).collect());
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
    fn the_chart_of_accounts_prints_the_reference_account_type_wording() {
        use figtree_core::account::{AccountType, Chart};
        let mut chart = Chart::default();
        chart
            .add(Chart::new_account(
                "1010",
                "Cash on Hand",
                AccountType::Cash,
            ))
            .expect("account");
        chart
            .add(Chart::new_account(
                "3920",
                "Paid-In Capital",
                AccountType::EquityDoesntClose,
            ))
            .expect("account");
        let out = chart_of_accounts("SYNTHETIC PARITY FIXTURE", "Dec 31, 2026", &chart);
        let text = out.render_text().lines.join("\n");
        assert!(text.contains("Cash on Hand"), "{text}");
        assert!(text.contains("Equity-doesn't close"), "{text}");
        assert!(text.contains("As of Dec 31, 2026"), "{text}");
    }

    #[test]
    fn the_cash_register_totals_payments_and_receipts_separately() {
        let out = cash_account_register(
            "SYNTHETIC PARITY FIXTURE",
            "For the Period From Dec 1, 2026 to Dec 31, 2026",
            "1010 - Cash on Hand",
            &[
                CashRegisterRow {
                    date: "12/5/26".into(),
                    reference: "GJ1".into(),
                    kind: "Gen. Jml.".into(),
                    payee: String::new(),
                    memo: String::new(),
                    payment: Cents::ZERO,
                    receipt: Cents::from_cents(500_000),
                    balance: Cents::from_cents(500_000),
                },
                CashRegisterRow {
                    date: "12/15/26".into(),
                    reference: "GJ3".into(),
                    kind: "Gen. Jml.".into(),
                    payee: String::new(),
                    memo: String::new(),
                    payment: Cents::from_cents(200_000),
                    receipt: Cents::ZERO,
                    balance: Cents::from_cents(300_000),
                },
            ],
        );
        let text = out.render_text().lines.join("\n");
        assert!(text.contains("1010 - Cash on Hand"), "{text}");
        assert!(text.contains("2,000.00"), "{text}");
        assert!(text.contains("5,000.00"), "{text}");
        assert!(text.contains("3,000.00"), "{text}");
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

/// The Chart of Accounts report (capture p-248): one line per account with its
/// active flag and the reference's own account-type wording.
pub fn chart_of_accounts(
    company: &str,
    as_of: &str,
    chart: &figtree_core::account::Chart,
) -> Report {
    let columns = vec![
        money_column("Account ID", 12, Align::Left, false),
        money_column("Account Description", 34, Align::Left, false),
        money_column("Active?", 8, Align::Left, false),
        money_column("Account Type", 26, Align::Left, false),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Chart of Accounts".to_string(),
            format!("As of {as_of}"),
            "Filter Criteria includes: Report order is by ID. Report is printed with Accounts having \
             Zero Amounts and in Detail Format."
                .to_string(),
        ],
        columns,
    );
    if chart.accounts().is_empty() {
        out.note = Some("This report contains no data.".to_string());
        return out;
    }
    for account in chart.accounts() {
        out.row(vec![
            Cell::text(account.number.clone()),
            Cell::text(account.description.clone()),
            Cell::text(if account.inactive { "No" } else { "Yes" }),
            Cell::text(kind_label(account.kind)),
        ]);
    }
    out
}

/// The reference's account-type wording, read off capture p-248.
pub fn kind_label(kind: figtree_core::account::AccountType) -> &'static str {
    use figtree_core::account::AccountType as T;
    match kind {
        T::Cash => "Cash",
        T::AccountsReceivable => "Accounts Receivable",
        T::ReceivableRetainage => "Receivable Retainage",
        T::OtherAssets => "Other Assets",
        T::PayableRetainage => "Payable Retainage",
        T::Inventory => "Inventory",
        T::OtherCurrentAssets => "Other Current Assets",
        T::FixedAssets => "Fixed Assets",
        T::AccumulatedDepreciation => "Accumulated Depreciation",
        T::AccountsPayable => "Accounts Payable",
        T::OtherCurrentLiabilities => "Other Current Liabilities",
        T::LongTermLiabilities => "Long Term Liabilities",
        T::EquityRetainedEarnings => "Equity-Retained Earnings",
        T::EquityDoesntClose => "Equity-doesn't close",
        T::EquityGetsClosed => "Equity-gets closed",
        T::Income => "Income",
        T::CostOfSales => "Cost of Sales",
        T::Expenses => "Expenses",
    }
}

/// One line of the Cash Account Register (capture p-249).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashRegisterRow {
    pub date: String,
    pub reference: String,
    /// "Gen. Jml." for a general journal entry, as the reference prints it.
    pub kind: String,
    pub payee: String,
    pub memo: String,
    pub payment: Cents,
    pub receipt: Cents,
    pub balance: Cents,
}

pub fn cash_account_register(
    company: &str,
    period_label: &str,
    account_label: &str,
    rows: &[CashRegisterRow],
) -> Report {
    let columns = vec![
        money_column("Date", 10, Align::Left, false),
        money_column("Reference", 12, Align::Left, false),
        money_column("Type", 10, Align::Left, false),
        money_column("Payee/Paid By", 18, Align::Left, false),
        money_column("Memo", 30, Align::Left, false),
        money_column("Payment Amt", 13, Align::Right, true),
        money_column("Receipt Amt", 13, Align::Right, true),
        money_column("Balance", 13, Align::Right, true),
    ];
    let mut out = Report::new(
        vec![
            company.to_string(),
            "Cash Account Register".to_string(),
            period_label.to_string(),
            account_label.to_string(),
            "Filter Criteria includes: Report order is by Transaction Date.".to_string(),
        ],
        columns,
    );
    let mut payments = Cents::ZERO;
    let mut receipts = Cents::ZERO;
    for row in rows {
        out.row(vec![
            Cell::text(row.date.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.kind.clone()),
            Cell::text(row.payee.clone()),
            Cell::text(row.memo.clone()),
            money_cell(row.payment),
            money_cell(row.receipt),
            money_cell(row.balance),
        ]);
        payments += row.payment;
        receipts += row.receipt;
    }
    // The reference's footer is "Total" for this report too.
    out.total(vec![
        Cell::text("Total"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        money_cell(payments),
        money_cell(receipts),
        Cell::text(""),
    ]);
    out
}

/// One open document on a Management Detail report (captures p-437, p-494).
pub struct ManagementRow {
    pub id: String,
    pub name: String,
    pub extra: String,
    pub balance: Cents,
    pub credit_limit: Option<Cents>,
    pub number: String,
    pub terms: String,
    pub due: String,
    pub remaining: Cents,
}

/// `Vendor Management Detail` or `Customer Management Detail`: the parties with
/// their open documents and the remaining amount of each.
pub fn management_detail(
    company: &str,
    period: &str,
    customer: bool,
    rows: &[ManagementRow],
) -> Report {
    let mut columns = vec![Column {
        title: String::new(),
        width: 24,
        align: Align::Left,
        money: false,
    }];
    let mut push = |title: &str, width: usize, money: bool| {
        columns.push(Column {
            title: title.to_string(),
            width,
            align: if money { Align::Right } else { Align::Left },
            money,
        });
    };
    if customer {
        push("Credit Limit", 12, true);
        push("Current Balance", 15, true);
    } else {
        push("Current Balance", 15, true);
    }
    push("Invoice No.", 12, false);
    if customer {
        push("Date Due", 11, false);
    } else {
        push("Terms", 14, false);
        push("Date Due", 11, false);
    }
    push(
        if customer {
            "Amount Remaining"
        } else {
            "Net to Pay"
        },
        16,
        true,
    );
    push("Days to Pay", 12, false);
    let (title, filtered) = if customer {
        (
            "Customer Management Detail",
            "Filter Criteria includes: Report order is by Customer ID. Report is printed in Summary Format.",
        )
    } else {
        (
            "Vendor Management Detail",
            "Filter Criteria includes: Report order is by Vendor ID. Report is printed in Summary Format.",
        )
    };
    let mut report = Report::new(
        vec![company.to_string(), title.into(), period.to_string()],
        columns,
    );
    report.titles.push(filtered.to_string());
    let mut total = Cents::ZERO;
    let mut last_id = String::new();
    for row in rows {
        if row.id != last_id {
            report.row(vec![Cell::text(row.id.clone())]);
            last_id = row.id.clone();
        }
        let mut cells = vec![Cell::text(format!(
            "{}  {}\n{}",
            row.id, row.name, row.extra
        ))];
        if customer {
            cells.push(Cell::amount(row.credit_limit.unwrap_or(Cents::ZERO)));
            cells.push(Cell::amount(row.balance));
        } else {
            cells.push(Cell::amount(row.balance));
        }
        cells.push(Cell::text(row.number.clone()));
        if !customer {
            cells.push(Cell::text(row.terms.clone()));
        }
        cells.push(Cell::text(row.due.clone()));
        cells.push(Cell::amount(row.remaining));
        cells.push(Cell::text(if row.remaining.is_zero() {
            "0".to_string()
        } else {
            "Unpaid".to_string()
        }));
        total += row.remaining;
        report.row(cells);
    }
    report.total(vec![
        Cell::text("Report Total"),
        Cell::text(""),
        Cell::text(""),
        Cell::text(""),
        Cell::amount(total),
    ]);
    report
}

/// One document line on a Transaction History report (captures p-440, p-496).
pub struct HistoryRow {
    pub id: String,
    pub name: String,
    pub number: String,
    pub transaction: String,
    pub trans_no: String,
    pub date: String,
    pub amount: Cents,
}

/// `Vendor Transaction History` or `Customer Transaction History`: each party
/// followed by its transactions and a party sub total, then the report total.
pub fn transaction_history(
    company: &str,
    period: &str,
    customer: bool,
    rows: &[HistoryRow],
) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Invoice No.".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Transaction".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Trans No.".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Date".into(),
            width: 11,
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
    let (title, filtered) = if customer {
        (
            "Customer Transaction History",
            "Filter Criteria includes: Report order is by Customer ID. Report is printed in Detail Format.",
        )
    } else {
        (
            "Vendor Transaction History",
            "Filter Criteria includes: Report order is by Vendor ID. Report is printed in Detail Format.",
        )
    };
    let mut report = Report::new(
        vec![company.to_string(), title.into(), period.to_string()],
        columns,
    );
    report.titles.push(filtered.to_string());
    let mut total = Cents::ZERO;
    let mut party_total = Cents::ZERO;
    let mut current = String::new();
    let mut party_name = String::new();
    for row in rows {
        if row.id != current {
            if !current.is_empty() {
                report.subtotal(vec![Cell::text(""), Cell::amount(party_total)]);
                report.row(Vec::new());
            }
            current = row.id.clone();
            party_name = row.name.clone();
            party_total = Cents::ZERO;
            report.row(vec![
                Cell::text(format!("{}  {}", row.id, row.name)),
                Cell::text(String::new()),
            ]);
        }
        let _ = &party_name;
        party_total += row.amount;
        total += row.amount;
        report.row(vec![
            Cell::text(String::new()),
            Cell::text(row.number.clone()),
            Cell::text(row.transaction.clone()),
            Cell::text(row.trans_no.clone()),
            Cell::text(row.date.clone()),
            Cell::amount(row.amount),
        ]);
    }
    if !current.is_empty() {
        report.subtotal(vec![Cell::text(""), Cell::amount(party_total)]);
    }
    report.total(vec![Cell::text("Report Total"), Cell::amount(total)]);
    report
}

/// A quantity as the reference prints it: whole units, and up to three decimals
/// when the item is stocked in fractions.
pub fn qty_text(thousandths: i64) -> String {
    let sign = if thousandths < 0 { "-" } else { "" };
    let value = thousandths.unsigned_abs();
    let whole = value / 1000;
    let fraction = value % 1000;
    if fraction == 0 {
        format!("{sign}{whole}.00")
    } else {
        format!("{sign}{whole}.{fraction:03}")
    }
}

/// One stocked item on the Inventory Valuation Report (capture p-489).
pub struct ValuationRow {
    pub id: String,
    pub description: String,
    pub method: String,
    pub qty: i64,
    pub value: Cents,
    pub unit_cost: Cents,
}

/// `Inventory Valuation Report`: what each item is worth, and its share of the
/// whole stock value.
pub fn inventory_valuation(company: &str, as_of: &str, rows: &[ValuationRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Item Description".into(),
            width: 26,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Stocking UM".into(),
            width: 13,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Cost Method".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Qty on Hand".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Item Value".into(),
            width: 13,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Avg Cost".into(),
            width: 12,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "% of Inv Value".into(),
            width: 15,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Inventory Valuation Report".into(),
            format!("As of {as_of}"),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: 1) Stock/Assembly/Serialized. Report order is by ID. Report is printed with shortened descriptions."
            .into(),
    );
    let total: Cents = rows.iter().fold(Cents::ZERO, |sum, row| sum + row.value);
    for row in rows {
        report.row(vec![
            Cell::text(row.id.clone()),
            Cell::text(row.description.clone()),
            Cell::text("Each"),
            Cell::text(row.method.clone()),
            Cell::text(qty_text(row.qty)),
            Cell::amount(row.value),
            Cell::amount(row.unit_cost),
            Cell::text(crate::percent(row.value, total)),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One movement on the Item Costing Report (capture p-490).
pub struct CostingRow {
    pub id: String,
    pub description: String,
    pub date: String,
    pub qty_received: i64,
    pub item_cost: Cents,
    pub actual_cost: Cents,
    pub qty_sold: i64,
    pub remaining: i64,
}

/// `Item Costing Report`: the receipts and sales per item with the cost of each.
pub fn item_costing(company: &str, period: &str, rows: &[CostingRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 20,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Date".into(),
            width: 11,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Qty Received".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Item Cost".into(),
            width: 12,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Actual Cost".into(),
            width: 12,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Quantity Sold".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Remaining Qty".into(),
            width: 14,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Item Costing Report".into(),
            period.to_string(),
        ],
        columns,
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}  {}", row.id, row.description)),
            Cell::text(row.date.clone()),
            Cell::text(qty_text(row.qty_received)),
            Cell::amount(row.item_cost),
            Cell::amount(row.actual_cost),
            Cell::text(qty_text(row.qty_sold)),
            Cell::text(qty_text(row.remaining)),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One employee line on a payroll report. The columns follow the reference's
/// layout, with the Singapore statutory columns in place of its US taxes.
pub struct PayrollLine {
    pub employee_id: String,
    pub employee: String,
    pub masked: String,
    pub reference: String,
    pub date: String,
    pub pay_type: String,
    pub hours: String,
    pub pay_amount: Cents,
    pub amount: Cents,
    pub gross: Cents,
    pub cpf_employee: Cents,
    pub cpf_employer: Cents,
    pub sdl: Cents,
    pub shg_employee: Cents,
    pub net: Cents,
}

fn payroll_tax_columns(columns: &mut Vec<Column>) {
    for (title, width) in [
        ("CPF_Employee", 13),
        ("CPF_Employer", 13),
        ("SDL", 9),
        ("SHG_Employee", 13),
        ("Net_Pay", 12),
    ] {
        columns.push(Column {
            title: title.to_string(),
            width,
            align: Align::Right,
            money: true,
        });
    }
}

fn payroll_tax_cells(line: &PayrollLine) -> Vec<Cell> {
    vec![
        Cell::amount(line.cpf_employee),
        Cell::amount(line.cpf_employer),
        Cell::amount(line.sdl),
        Cell::amount(line.shg_employee),
        Cell::amount(line.net),
    ]
}

/// `Payroll Register` (capture p-471): one line per pay check with the pay
/// detail and the statutory amounts.
pub fn payroll_register(company: &str, period: &str, rows: &[PayrollLine]) -> Report {
    let mut columns = vec![
        Column {
            title: String::new(),
            width: 20,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Pay Type".into(),
            width: 10,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Pay Hr".into(),
            width: 8,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Pay Amt".into(),
            width: 10,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Amount".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Gross".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
    ];
    payroll_tax_columns(&mut columns);
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Payroll Register".into(),
            period.to_string(),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Check Date. Report is printed in Detail Format."
            .into(),
    );
    for line in rows {
        let mut cells = vec![
            Cell::text(format!(
                "{}\n{}\n{}\n{}\n{}",
                line.employee_id, line.employee, line.masked, line.reference, line.date
            )),
            Cell::text(line.pay_type.clone()),
            Cell::text(line.hours.clone()),
            Cell::amount(line.pay_amount),
            Cell::amount(line.amount),
            Cell::amount(line.gross),
        ];
        cells.extend(payroll_tax_cells(line));
        report.row(cells);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Current Earnings Report` and `Yearly Earnings Report` (captures p-465,
/// p-477): the employee, the check, the gross and the statutory amounts.
pub fn payroll_earnings(company: &str, title: &str, period: &str, rows: &[PayrollLine]) -> Report {
    let mut columns = vec![
        Column {
            title: String::new(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Date".into(),
            width: 11,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Amount".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Gross".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
    ];
    payroll_tax_columns(&mut columns);
    let mut report = Report::new(
        vec![company.to_string(), title.to_string(), period.to_string()],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Employee ID. Report is printed in Detail Format."
            .into(),
    );
    for line in rows {
        let mut cells = vec![
            Cell::text(format!(
                "{}\n{}\n{}",
                line.employee_id, line.employee, line.masked
            )),
            Cell::text(format!("{}\n{}", line.date, line.reference)),
            Cell::amount(line.amount),
            Cell::amount(line.gross),
        ];
        cells.extend(payroll_tax_cells(line));
        report.row(cells);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Payroll Check Register` (capture p-469): reference, date, employee and the
/// net amount of each check.
pub fn payroll_check_register(company: &str, period: &str, rows: &[PayrollLine]) -> Report {
    let columns = vec![
        Column {
            title: "Reference".into(),
            width: 16,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Date".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Employee".into(),
            width: 28,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Amount".into(),
            width: 14,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Payroll Check Register".into(),
            period.to_string(),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Check Date. Report is printed in Detail Format."
            .into(),
    );
    for line in rows {
        report.row(vec![
            Cell::text(line.reference.clone()),
            Cell::text(line.date.clone()),
            Cell::text(format!("{}  {}", line.employee_id, line.employee)),
            Cell::amount(line.net),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// A payroll report the reference prints as empty until its own data exists
/// (Employee Compensation, Vacation and Sick Time, Exception). The captures
/// (p-466, p-468, p-476) show the heading and this message.
pub fn payroll_empty(company: &str, title: &str, filter: &str) -> Report {
    let columns = vec![Column {
        title: String::new(),
        width: 40,
        align: Align::Left,
        money: false,
    }];
    let mut report = Report::new(vec![company.to_string(), title.to_string()], columns);
    report.titles.push(filter.to_string());
    report.note = Some("This report contains no data.".into());
    report
}

/// One item on the Inventory Unit Activity Report (capture p-488).
pub struct ActivityRow {
    pub id: String,
    pub description: String,
    pub begin: i64,
    pub sold: i64,
    pub purchased: i64,
    pub adjust: i64,
    pub assembly: i64,
    pub on_hand: i64,
}

/// `Inventory Unit Activity Report`: the movements behind the quantity on hand.
pub fn inventory_unit_activity(company: &str, period: &str, rows: &[ActivityRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 24,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Beg Qty".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Units Sold".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Units Purc".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Adjust Qty".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Assembly Qty".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Qty on Hand".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Inventory Unit Activity Report".into(),
            period.to_string(),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: 1) Stock/Assembly/Serialized. Report order is by ID. Report is printed with shortened descriptions."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}  {}", row.id, row.description)),
            Cell::text(qty_text(row.begin)),
            Cell::text(qty_text(row.sold)),
            Cell::text(qty_text(row.purchased)),
            Cell::text(qty_text(row.adjust)),
            Cell::text(qty_text(row.assembly)),
            Cell::text(qty_text(row.on_hand)),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One customer on the Customer Sales History report (capture p-439).
pub struct SalesRow {
    pub id: String,
    pub name: String,
    pub amount: Cents,
    pub cost: Cents,
}

/// `Customer Sales History`: sales per customer with the cost of sales, gross
/// profit and gross margin, then the report totals.
pub fn customer_sales_history(company: &str, period: &str, rows: &[SalesRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Name".into(),
            width: 26,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Amount".into(),
            width: 12,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Cost of Sales".into(),
            width: 14,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Gross Profit".into(),
            width: 13,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Gross Margin".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Customer Sales History".into(),
            period.to_string(),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Customer ID. Report is printed in Summary Format."
            .into(),
    );
    let mut totals = [Cents::ZERO; 3];
    for row in rows {
        let profit = row.amount - row.cost;
        totals[0] += row.amount;
        totals[1] += row.cost;
        totals[2] += profit;
        report.row(vec![
            Cell::text(row.id.clone()),
            Cell::text(row.name.clone()),
            Cell::amount(row.amount),
            Cell::amount(row.cost),
            Cell::amount(profit),
            Cell::text(crate::percent(profit, row.amount)),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Report Totals"),
        Cell::text(""),
        Cell::amount(totals[0]),
        Cell::amount(totals[1]),
        Cell::amount(totals[2]),
        Cell::text(crate::percent(totals[2], totals[0])),
    ]);
    report
}

/// A register of saved order documents (captures p-444, p-447, p-458): one line
/// per document with the columns the reference prints for that kind.
pub fn order_register(
    company: &str,
    title: &str,
    period: &str,
    filter: &str,
    headers: &[(&str, usize, Align)],
    rows: &[Vec<Cell>],
) -> Report {
    let mut columns = Vec::new();
    for (title, width, align) in headers.iter() {
        columns.push(Column {
            title: title.to_string(),
            width: *width,
            align: align.clone(),
            money: *align == Align::Right,
        });
    }
    let mut report = Report::new(
        vec![company.to_string(), title.to_string(), period.to_string()],
        columns,
    );
    report.titles.push(filter.to_string());
    for row in rows {
        report.row(row.clone());
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One item line on the Items Sold or Items Purchased report (captures p-442
/// and p-455).
pub struct ItemLineRow {
    pub party_id: String,
    pub party_name: String,
    pub item: String,
    pub description: String,
    pub quantity: i64,
    pub amount: Cents,
    pub cost: Cents,
}

/// `Items Sold to Customers`: quantity, amount, cost, profit and margin per
/// customer item line, then the report totals.
pub fn items_sold(company: &str, period: &str, rows: &[ItemLineRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Item ID".into(),
            width: 20,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Qty".into(),
            width: 9,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Amount".into(),
            width: 12,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Cost of Sales".into(),
            width: 14,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Gross Profit".into(),
            width: 13,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Gross Margin".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Items Sold to Customers".into(),
            period.to_string(),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Customer ID, Item ID. Report is printed in Detail Format."
            .into(),
    );
    let mut totals = [Cents::ZERO; 3];
    for row in rows {
        let profit = row.amount - row.cost;
        totals[0] += row.amount;
        totals[1] += row.cost;
        totals[2] += profit;
        report.row(vec![
            Cell::text(format!("{}\n{}", row.party_id, row.party_name)),
            Cell::text(format!("{}\n{}", row.item, row.description)),
            Cell::text(qty_text(row.quantity)),
            Cell::amount(row.amount),
            Cell::amount(row.cost),
            Cell::amount(profit),
            Cell::text(crate::percent(profit, row.amount)),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Report Totals"),
        Cell::text(""),
        Cell::text(qty_text(rows.iter().map(|row| row.quantity).sum::<i64>())),
        Cell::amount(totals[0]),
        Cell::amount(totals[1]),
        Cell::amount(totals[2]),
        Cell::text(crate::percent(totals[2], totals[0])),
    ]);
    report
}

/// `Items Purchased from Vendors`: quantity and amount per vendor item line.
pub fn items_purchased(company: &str, period: &str, rows: &[ItemLineRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Item ID".into(),
            width: 24,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Qty".into(),
            width: 10,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Amount".into(),
            width: 14,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Items Purchased from Vendors".into(),
            period.to_string(),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Vendor ID, Item ID. Report is printed in Detail Format."
            .into(),
    );
    let mut total = Cents::ZERO;
    for row in rows {
        total += row.amount;
        report.row(vec![
            Cell::text(format!("{}\n{}", row.party_id, row.party_name)),
            Cell::text(format!("{}\n{}", row.item, row.description)),
            Cell::text(qty_text(row.quantity)),
            Cell::amount(row.amount),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Report Totals"),
        Cell::text(""),
        Cell::text(qty_text(rows.iter().map(|row| row.quantity).sum::<i64>())),
        Cell::amount(total),
    ]);
    report
}

/// One item on the Inventory Stock Status Report (capture p-487).
pub struct StockStatusRow {
    pub id: String,
    pub description: String,
    pub class: String,
    pub stocking_unit: String,
    pub on_hand: i64,
    pub minimum: i64,
    pub reorder: i64,
    pub location: String,
}

/// `Inventory Stock Status Report`: what is on hand beside the minimum and the
/// reorder quantity.
pub fn inventory_stock_status(company: &str, as_of: &str, rows: &[StockStatusRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 24,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Item Class".into(),
            width: 14,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Stocking UM".into(),
            width: 13,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Qty on Hand".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Min Stock".into(),
            width: 11,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Reorder Qty".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Location".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Inventory Stock Status Report".into(),
            format!("As of {as_of}"),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: 1) Stock/Assembly/Serialized. Report order is by ID. Report is printed with shortened descriptions."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.id, row.description)),
            Cell::text(row.class.clone()),
            Cell::text(row.stocking_unit.clone()),
            Cell::text(qty_text(row.on_hand)),
            Cell::text(qty_text(row.minimum)),
            Cell::text(qty_text(row.reorder)),
            Cell::text(row.location.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One item on the Inventory Reorder Worksheet (capture p-486).
pub struct ReorderRow {
    pub id: String,
    pub description: String,
    pub purchase_description: String,
    pub vendor_id: String,
    pub vendor_name: String,
    pub on_hand: i64,
    pub on_order: i64,
    pub sales_backorders: i64,
    pub minimum: i64,
    pub reorder: i64,
    pub to_order: i64,
}

/// `Inventory Reorder Worksheet`: what to buy, and how much.
pub fn inventory_reorder(company: &str, as_of: &str, rows: &[ReorderRow]) -> Report {
    let columns = vec![
        Column {
            title: String::new(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Pref Vendor ID".into(),
            width: 14,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Qty on Hand".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Qty on Order".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Sales BOs".into(),
            width: 10,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Min Stock".into(),
            width: 10,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Reorder Qty".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
        Column {
            title: "Qty to Order".into(),
            width: 13,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Inventory Reorder Worksheet".into(),
            format!("As of {as_of}"),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: 1) Stock/Assembly/Serialized; 2) Below Minimum. Report order is by Item ID. Report is printed with shortened descriptions."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(format!(
                "{}\n{}\n{}",
                row.id, row.description, row.purchase_description
            )),
            Cell::text(format!("{}\n{}", row.vendor_id, row.vendor_name)),
            Cell::text(qty_text(row.on_hand)),
            Cell::text(qty_text(row.on_order)),
            Cell::text(qty_text(row.sales_backorders)),
            Cell::text(qty_text(row.minimum)),
            Cell::text(qty_text(row.reorder)),
            Cell::text(qty_text(row.to_order)),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One item on the Buyer Report (capture p-481).
pub struct BuyerRow {
    pub id: String,
    pub description: String,
    pub buyer: String,
    pub vendor_id: String,
    pub vendor_name: String,
}

/// `Buyer Report`: which buyer and preferred vendor each stock item belongs to.
pub fn buyer_report(company: &str, rows: &[BuyerRow]) -> Report {
    let columns = vec![
        Column {
            title: "Item ID".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Item Description".into(),
            width: 16,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Buyer ID".into(),
            width: 8,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Preferred Vendor ID".into(),
            width: 20,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Preferred Vendor Name".into(),
            width: 22,
            align: Align::Left,
            money: false,
        },
    ];
    let mut report = Report::new(vec![company.to_string(), "Buyer Report".into()], columns);
    report.titles.push(
        "Filter Criteria includes: 1) Active items; 2) Stock Item. Report order is by ID.".into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(row.id.clone()),
            Cell::text(row.description.clone()),
            Cell::text(row.buyer.clone()),
            Cell::text(row.vendor_id.clone()),
            Cell::text(row.vendor_name.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One item on the Item Price List (capture p-493).
pub struct PriceRow {
    pub id: String,
    pub description: String,
    pub tax_type: String,
    pub commission: String,
    pub stocking: String,
    pub prices: [Cents; 10],
    pub on_hand: i64,
}

/// `Item Price List`: the ten price levels and what is on hand.
pub fn item_price_list(company: &str, rows: &[PriceRow]) -> Report {
    let columns = vec![
        Column {
            title: "Item ID".into(),
            width: 12,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Item Description".into(),
            width: 18,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Tax Type\nCommission".into(),
            width: 11,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Stocking".into(),
            width: 10,
            align: Align::Left,
            money: false,
        },
        Column {
            title: (1..=10)
                .map(|level| format!("Price Level {level}"))
                .collect::<Vec<_>>()
                .join("\n"),
            width: 15,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Qty on Hand".into(),
            width: 12,
            align: Align::Right,
            money: false,
        },
    ];
    let mut report = Report::new(vec![company.to_string(), "Item Price List".into()], columns);
    report.titles.push(
        "Filter Criteria includes: Report order is by ID. Report is printed with shortened descriptions."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(row.id.clone()),
            Cell::text(row.description.clone()),
            Cell::text(format!("{}\n{}", row.tax_type, row.commission)),
            Cell::text(row.stocking.clone()),
            Cell::text(
                row.prices
                    .iter()
                    .map(|price| price.display())
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            Cell::text(qty_text(row.on_hand)),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One posted inventory adjustment (capture p-484).
pub struct AdjustmentLine {
    pub date: String,
    pub account: String,
    pub reference: String,
    pub quantity: String,
    pub description: String,
    pub debit: Cents,
    pub credit: Cents,
}

/// `Inventory Adjustment Journal`: each adjustment against its account.
pub fn inventory_adjustment_journal(
    company: &str,
    period: &str,
    rows: &[AdjustmentLine],
) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Inventory Adjustment Journal".into(),
            period.to_string(),
        ],
        vec![
            Column {
                title: "Date".into(),
                width: 11,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "GL Acct ID".into(),
                width: 11,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Reference".into(),
                width: 12,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Qty".into(),
                width: 11,
                align: Align::Right,
                money: false,
            },
            Column {
                title: "Line Description".into(),
                width: 24,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Debit Amount".into(),
                width: 13,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Credit Amount".into(),
                width: 13,
                align: Align::Right,
                money: true,
            },
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Date. Report is printed in Detail Format and with shortened descriptions."
            .into(),
    );
    let mut debit = Cents::ZERO;
    let mut credit = Cents::ZERO;
    for row in rows {
        debit += row.debit;
        credit += row.credit;
        report.row(vec![
            Cell::text(row.date.clone()),
            Cell::text(row.account.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.quantity.clone()),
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
        Cell::text(""),
        Cell::amount(debit),
        Cell::amount(credit),
    ]);
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One item on the Inventory Profitability Report (capture p-485).
pub struct ProfitabilityRow {
    pub item: String,
    pub description: String,
    pub units_sold: i64,
    pub sales: Cents,
    pub cost: Cents,
}

/// `Inventory Profitability Report`: sales, cost, gross profit and the item's
/// share of the whole, as the reference prints it.
pub fn inventory_profitability(company: &str, period: &str, rows: &[ProfitabilityRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Inventory Profitability Report".into(),
            period.to_string(),
        ],
        vec![
            Column {
                title: "Item ID\nItem Description".into(),
                width: 22,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Units Sold".into(),
                width: 10,
                align: Align::Right,
                money: false,
            },
            Column {
                title: "Sales($)".into(),
                width: 11,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Cost($)".into(),
                width: 11,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Gross Profit($)".into(),
                width: 16,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Gross Profit(%)".into(),
                width: 16,
                align: Align::Right,
                money: false,
            },
            Column {
                title: "% of Total".into(),
                width: 11,
                align: Align::Right,
                money: false,
            },
        ],
    );
    report.titles.push(
        "Filter Criteria includes: 1) Stock/Assembly/Serialized. Report order is by ID. Report is printed with shortened descriptions."
            .into(),
    );
    let sales_total: Cents = rows.iter().fold(Cents::ZERO, |sum, row| sum + row.sales);
    let mut sales = Cents::ZERO;
    let mut cost = Cents::ZERO;
    let mut units = 0;
    for row in rows {
        sales += row.sales;
        cost += row.cost;
        units += row.units_sold;
        let profit = row.sales - row.cost;
        report.row(vec![
            Cell::text(format!("{}\n{}", row.item, row.description)),
            Cell::text(qty_text(row.units_sold)),
            Cell::amount(row.sales),
            Cell::amount(row.cost),
            Cell::amount(profit),
            Cell::text(crate::percent(profit, row.sales)),
            Cell::text(crate::percent(row.sales, sales_total)),
        ]);
    }
    let profit = sales - cost;
    report.subtotal(vec![
        Cell::text("Report Totals"),
        Cell::text(qty_text(units)),
        Cell::amount(sales),
        Cell::amount(cost),
        Cell::amount(profit),
        Cell::text(crate::percent(profit, sales)),
        Cell::text(crate::percent(sales, sales_total)),
    ]);
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Cost of Goods Sold Journal` (capture p-483): the cost side of each sale.
pub fn cost_of_goods_journal(company: &str, period: &str, rows: &[AdjustmentLine]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Cost of Goods Sold Journal".into(),
            period.to_string(),
        ],
        vec![
            Column {
                title: "Date".into(),
                width: 11,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "GL Acct ID".into(),
                width: 11,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Reference".into(),
                width: 12,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Qty".into(),
                width: 11,
                align: Align::Right,
                money: false,
            },
            Column {
                title: "Line Description".into(),
                width: 24,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Debit Amount".into(),
                width: 13,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Credit Amount".into(),
                width: 13,
                align: Align::Right,
                money: true,
            },
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Date. Report is printed in Detail Format and with shortened descriptions."
            .into(),
    );
    let mut debit = Cents::ZERO;
    let mut credit = Cents::ZERO;
    for row in rows {
        debit += row.debit;
        credit += row.credit;
        report.row(vec![
            Cell::text(row.date.clone()),
            Cell::text(row.account.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.quantity.clone()),
            Cell::text(row.description.clone()),
            Cell::amount(row.debit),
            Cell::amount(row.credit),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Total"),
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

/// One transaction on the Find Transactions Report (capture p-525).
pub struct FoundRow {
    pub date: String,
    pub kind: String,
    pub reference: String,
    pub id: String,
    pub name: String,
    pub amount: Cents,
}

/// `Find Transactions Report`: the transactions a search found.
pub fn find_transactions(company: &str, period: &str, rows: &[FoundRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Find Transactions Report".into(),
            period.to_string(),
        ],
        vec![
            Column {
                title: "Date".into(),
                width: 11,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Type".into(),
                width: 22,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Reference".into(),
                width: 12,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "ID".into(),
                width: 10,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Name".into(),
                width: 24,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Amount".into(),
                width: 13,
                align: Align::Right,
                money: true,
            },
        ],
    );
    report.titles.push(
        "Filter Criteria includes: 1) All Transaction Types. Report order is by Date.".into(),
    );
    let mut total = Cents::ZERO;
    for row in rows {
        total += row.amount;
        report.row(vec![
            Cell::text(row.date.clone()),
            Cell::text(row.kind.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.id.clone()),
            Cell::text(row.name.clone()),
            Cell::amount(row.amount),
        ]);
    }
    report.subtotal(vec![
        Cell::text("Total"),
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

/// One component line of an assembly (captures p-479, p-480, p-482).
pub struct BomLine {
    pub assembly: String,
    pub assembly_description: String,
    pub item: String,
    pub description: String,
    pub quantity_needed: i64,
    pub on_hand: i64,
    pub cost: Cents,
}

/// `Assembly List` (capture p-479): each assembly and its components.
pub fn assembly_list(company: &str, rows: &[BomLine]) -> Report {
    let mut report = Report::new(
        vec![company.to_string(), "Assembly List".into()],
        vec![
            Column {
                title: "Item ID".into(),
                width: 14,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Item Description".into(),
                width: 24,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Component ID".into(),
                width: 14,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Component Description".into(),
                width: 26,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Qty Needed".into(),
                width: 12,
                align: Align::Right,
                money: false,
            },
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(row.assembly.clone()),
            Cell::text(row.assembly_description.clone()),
            Cell::text(row.item.clone()),
            Cell::text(row.description.clone()),
            Cell::text(qty_text(row.quantity_needed)),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Bill of Materials Report` (capture p-480): quantities and the estimate.
pub fn bill_of_materials(company: &str, as_of: &str, rows: &[BomLine]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Bill of Materials Report".into(),
            format!("As of {as_of}"),
        ],
        vec![
            Column {
                title: "Item ID".into(),
                width: 16,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Item Description".into(),
                width: 26,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Qty Needed".into(),
                width: 12,
                align: Align::Right,
                money: false,
            },
            Column {
                title: "Qty on Hand".into(),
                width: 12,
                align: Align::Right,
                money: false,
            },
            Column {
                title: "Est Cost".into(),
                width: 12,
                align: Align::Right,
                money: true,
            },
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Item ID. Report is printed in Detail Format with shortened descriptions."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(row.item.clone()),
            Cell::text(row.description.clone()),
            Cell::text(qty_text(row.quantity_needed)),
            Cell::text(qty_text(row.on_hand)),
            Cell::amount(row.cost),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// `Component Use List` (capture p-482): each component and where it is used.
pub fn component_use_list(company: &str, rows: &[BomLine]) -> Report {
    let mut report = Report::new(
        vec![company.to_string(), "Component Use List".into()],
        vec![
            Column {
                title: "Component ID\nComponent Description".into(),
                width: 26,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Assembly ID\nAssembly Description".into(),
                width: 26,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Qty Required".into(),
                width: 13,
                align: Align::Right,
                money: false,
            },
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Component ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.item, row.description)),
            Cell::text(format!("{}\n{}", row.assembly, row.assembly_description)),
            Cell::text(qty_text(row.quantity_needed)),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One row of the Assemblies Adjustment Journal (capture p-478).
pub struct BuildRow {
    pub date: String,
    pub account: String,
    pub reference: String,
    pub description: String,
    pub debit: Cents,
    pub credit: Cents,
    pub action: String,
    pub assembly_qty: String,
}

/// `Assemblies Adjustment Journal` (capture p-478).
pub fn assemblies_adjustment_journal(company: &str, period: &str, rows: &[BuildRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Assemblies Adjustment Journal".into(),
            period.to_string(),
        ],
        vec![
            Column {
                title: "Date".into(),
                width: 10,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "GL Acct ID".into(),
                width: 10,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Reference".into(),
                width: 11,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Line Description".into(),
                width: 22,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Debit Amount".into(),
                width: 12,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Credit Amount".into(),
                width: 12,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Action".into(),
                width: 9,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Assembly Qty".into(),
                width: 12,
                align: Align::Right,
                money: false,
            },
        ],
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Date. Report is printed in Detail Format."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(row.date.clone()),
            Cell::text(row.account.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.description.clone()),
            Cell::amount(row.debit),
            Cell::amount(row.credit),
            Cell::text(row.action.clone()),
            Cell::text(row.assembly_qty.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One counted item on the Physical Inventory List (capture p-494).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct CountRow {
    pub item: String,
    pub description: String,
    pub stocking_unit: String,
    pub location: String,
    pub count: i64,
    pub by: String,
}

/// `Physical Inventory List` (capture p-494).
pub fn physical_inventory_list(company: &str, as_of: &str, rows: &[CountRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Physical Inventory List".into(),
            format!("As of {as_of}"),
        ],
        vec![
            Column {
                title: "Item ID".into(),
                width: 24,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Item Description".into(),
                width: 27,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Stocking UM".into(),
                width: 14,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Location".into(),
                width: 13,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Count".into(),
                width: 13,
                align: Align::Right,
                money: false,
            },
            Column {
                title: "By".into(),
                width: 13,
                align: Align::Left,
                money: false,
            },
        ],
    );
    report.titles.push(
        "Filter Criteria includes: 1) Stock/Assembly/Serialized. Report order is by ID. Report is printed with shortened descriptions."
            .into(),
    );
    report.left_titles = vec![3];
    for row in rows {
        report.row(vec![
            Cell::text(row.item.clone()),
            Cell::text(row.description.clone()),
            Cell::text(row.stocking_unit.clone()),
            Cell::text(row.location.clone()),
            Cell::text(qty_text(row.count)),
            Cell::text(row.by.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One serial number movement (capture p-495).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct SerialRow {
    pub item: String,
    pub description: String,
    pub serial: String,
    pub status: String,
    pub cost: Cents,
    pub transaction: String,
    pub reference: String,
    pub date: String,
}

/// `Serial Number History Report` (capture p-495).
pub fn serial_number_history(company: &str, rows: &[SerialRow]) -> Report {
    let mut report = Report::new(
        vec![company.to_string(), "Serial Number History Report".into()],
        vec![
            Column {
                title: "Item ID\nItem Description".into(),
                width: 18,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Serial Number".into(),
                width: 15,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Serial Number Status".into(),
                width: 20,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Item Cost".into(),
                width: 12,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Transaction".into(),
                width: 14,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Transaction Reference Number".into(),
                width: 28,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Transaction Date".into(),
                width: 16,
                align: Align::Left,
                money: false,
            },
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Item ID.".into());
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.item, row.description)),
            Cell::text(row.serial.clone()),
            Cell::text(row.status.clone()),
            Cell::amount(row.cost),
            Cell::text(row.transaction.clone()),
            Cell::text(row.reference.clone()),
            Cell::text(row.date.clone()),
        ]);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}

/// One shipped order (capture p-496).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ShipmentRow {
    pub number: String,
    pub shipped_date: String,
    pub status: String,
    pub ship_to: String,
    pub total: Cents,
    pub shipping_only: Cents,
}

/// `Shipment Register` (capture p-496). It prints no empty notice.
pub fn shipment_register(company: &str, period: &str, rows: &[ShipmentRow]) -> Report {
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Shipment Register".into(),
            period.to_string(),
        ],
        vec![
            Column {
                title: "Shipment No.".into(),
                width: 15,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Shipped Date".into(),
                width: 14,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Shipment Status".into(),
                width: 16,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Ship To Name".into(),
                width: 26,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Total".into(),
                width: 13,
                align: Align::Right,
                money: true,
            },
            Column {
                title: "Shipping Only Total".into(),
                width: 15,
                align: Align::Right,
                money: true,
            },
        ],
    );
    report
        .titles
        .push("Filter Criteria includes: Report order is by Shipment Number.".into());
    for row in rows {
        report.row(vec![
            Cell::text(row.number.clone()),
            Cell::text(row.shipped_date.clone()),
            Cell::text(row.status.clone()),
            Cell::text(row.ship_to.clone()),
            Cell::amount(row.total),
            Cell::amount(row.shipping_only),
        ]);
    }
    report
}
