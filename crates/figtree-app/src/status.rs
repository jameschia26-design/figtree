//! Business Status page: the balances, revenue and aging the reference shows
//! on its first navigation centre.
//!
//! Layout and wording come from capture `p-115-hub-business-status.png`; the
//! numbers come from the company file, so the page is live rather than a mock.
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::{aging, AgingBuckets, Date, Document, Party};
use figtree_core::journal::JournalEntry;
use figtree_core::money::Cents;

/// One row of the Account Balances panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balance {
    pub description: String,
    pub account: String,
    pub balance: Cents,
}

/// Totals for the Revenue: Year to Date panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RevenueLines {
    pub total_revenue: Cents,
    pub cost_of_sales: Cents,
    pub gross_profit: Cents,
    pub expenses: Cents,
    pub net_income: Cents,
}

/// A party with an open balance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwedRow {
    /// The customer or vendor ID the page prints.
    pub code: String,
    pub name: String,
    pub amount: Cents,
    pub due: String,
}

/// Everything the page shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BusinessStatus {
    pub balances: Vec<Balance>,
    pub revenue: RevenueLines,
    pub customers_who_owe: Vec<OwedRow>,
    pub vendors_to_pay: Vec<OwedRow>,
    pub aged_receivables: AgingBuckets,
    pub aged_payables: AgingBuckets,
}

/// The reference's five Account Balances rows, in its order.
const BALANCE_ROWS: [(AccountType, &str); 5] = [
    (AccountType::Cash, "Cash on Hand"),
    (AccountType::Cash, "Checking Account"),
    (AccountType::AccountsReceivable, "Accounts Receivable"),
    (
        AccountType::OtherCurrentAssets,
        "Allowance for Doubtful Account",
    ),
    (AccountType::AccountsPayable, "Accounts Payable"),
];

/// Builds the page. Documents are matched to parties by id; a document whose
/// party is missing is still counted in the totals but not shown by name.
pub fn build(
    chart: &Chart,
    entries: &[JournalEntry],
    receivables: &[Document],
    payables: &[Document],
    parties: &[Party],
    as_of: Date,
) -> BusinessStatus {
    let nets = nets_by_account(chart, entries);
    let mut balances = Vec::new();
    let mut used: Vec<String> = Vec::new();
    for (kind, wanted) in BALANCE_ROWS {
        let mut matching: Vec<_> = chart
            .accounts()
            .iter()
            .filter(|a| a.kind == kind)
            .filter(|a| !a.inactive)
            .collect();
        matching.sort_by(|a, b| a.number.cmp(&b.number));
        // Prefer the account the reference labels, else the next one of the
        // same type, so a company with its own numbering still fills the row.
        let chosen = matching
            .iter()
            .find(|a| a.description.eq_ignore_ascii_case(wanted) && !used.contains(&a.number))
            .or_else(|| matching.iter().find(|a| !used.contains(&a.number)));
        let Some(account) = chosen else { continue };
        used.push(account.number.clone());
        balances.push(Balance {
            description: account.description.clone(),
            account: account.number.clone(),
            balance: nets
                .iter()
                .find(|(number, _)| *number == account.number)
                .map(|(_, net)| normal_sign(account.kind, *net))
                .unwrap_or(Cents::ZERO),
        });
    }

    let sum = |kind: AccountType| -> Cents {
        chart
            .accounts()
            .iter()
            .filter(|a| a.kind == kind)
            .map(|a| {
                nets.iter()
                    .find(|(number, _)| *number == a.number)
                    .map(|(_, net)| *net)
                    .unwrap_or(Cents::ZERO)
            })
            .fold(Cents::ZERO, |acc, v| acc + v)
    };
    let total_revenue = normal_sign(AccountType::Income, sum(AccountType::Income));
    let cost_of_sales = normal_sign(AccountType::CostOfSales, sum(AccountType::CostOfSales));
    let expenses = normal_sign(AccountType::Expenses, sum(AccountType::Expenses));
    let revenue = RevenueLines {
        total_revenue,
        cost_of_sales,
        gross_profit: total_revenue - cost_of_sales,
        expenses,
        net_income: total_revenue - cost_of_sales - expenses,
    };

    let receivable_docs: Vec<Document> = receivables
        .iter()
        .filter(|d| outstanding(d) > Cents::ZERO)
        .cloned()
        .collect();
    let payable_docs: Vec<Document> = payables
        .iter()
        .filter(|d| outstanding(d) > Cents::ZERO)
        .cloned()
        .collect();
    let receivable_report = aging(&receivable_docs, parties, as_of);
    let customer_rows = owed_rows(&receivable_report.rows, receivables);
    let payable_report = aging(&payable_docs, parties, as_of);

    BusinessStatus {
        balances,
        revenue,
        customers_who_owe: customer_rows,
        vendors_to_pay: owed_rows(&payable_report.rows, payables),
        aged_receivables: receivable_report.totals,
        aged_payables: payable_report.totals,
    }
}

fn outstanding(document: &Document) -> Cents {
    document.amount - document.paid
}

fn owed_rows(rows: &[figtree_core::arap::AgingRow], documents: &[Document]) -> Vec<OwedRow> {
    let mut out: Vec<OwedRow> = rows
        .iter()
        .filter(|r| r.total > Cents::ZERO)
        .map(|r| OwedRow {
            code: String::new(),
            name: r.name.clone(),
            amount: r.total,
            // The page prints the due date of the party's earliest open item.
            due: documents
                .iter()
                .filter(|d| d.party == r.party && outstanding(d) > Cents::ZERO)
                .map(|d| d.due_date)
                .min_by_key(|d| (d.year, d.month, d.day))
                .map(|d| d.us_short())
                .unwrap_or_default(),
        })
        .collect();
    out.sort_by(|a, b| b.amount.cmp(&a.amount).then_with(|| a.name.cmp(&b.name)));
    out.truncate(5);
    out
}

/// Signed net as the account's own side: debit-normal accounts keep their
/// debit balance, credit-normal accounts show a credit as positive.
fn normal_sign(kind: AccountType, net: Cents) -> Cents {
    match kind {
        AccountType::Cash
        | AccountType::AccountsReceivable
        | AccountType::OtherCurrentAssets
        | AccountType::Inventory
        | AccountType::FixedAssets
        | AccountType::OtherAssets
        | AccountType::CostOfSales
        | AccountType::Expenses => net,
        _ => Cents::ZERO - net,
    }
}

/// Signed net per account number: debits positive, credits negative.
fn nets_by_account(chart: &Chart, entries: &[JournalEntry]) -> Vec<(String, Cents)> {
    let mut nets: Vec<(String, Cents)> = chart
        .accounts()
        .iter()
        .map(|a| (a.number.clone(), Cents::ZERO))
        .collect();
    for entry in entries {
        if !entry.posted {
            continue;
        }
        for row in &entry.rows {
            if let Some(slot) = nets.iter_mut().find(|(n, _)| *n == row.account) {
                slot.1 += row.debit - row.credit;
            }
        }
    }
    nets
}
