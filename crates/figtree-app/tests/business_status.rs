//! Business Status figures come from the ledger, not from a mock.
use figtree_app::status;
use figtree_core::account::{Account, AccountType, Chart};
use figtree_core::arap::{Date, Document, Party, Terms};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

fn entry(rows: Vec<JournalRow>) -> JournalEntry {
    JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: "12/31/26".into(),
        period: Period::new(2026, 12),
        reference: "T1".into(),
        description: "Synthetic".into(),
        reversing: false,
        rows,
        posted: true,
    }
}

fn row(account: &str, debit: i64, credit: i64) -> JournalRow {
    JournalRow {
        account: account.into(),
        description: String::new(),
        debit: cents(debit),
        credit: cents(credit),
        job: None,
    }
}

fn chart() -> Chart {
    let mut chart = Chart::default();
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("4000", "Sales Income", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
        ("6000", "Rent Expense", AccountType::Expenses),
    ] {
        chart
            .add(Account {
                id: uuid::Uuid::new_v4(),
                number: number.into(),
                description: description.into(),
                kind,
                inactive: false,
            })
            .expect("account");
    }
    chart
}

#[test]
fn revenue_lines_follow_the_posted_ledger() {
    let entries = vec![entry(vec![
        row("1100", 50_000, 0),
        row("4000", 0, 50_000),
        row("5000", 20_000, 0),
        row("1010", 0, 20_000),
        row("6000", 5_000, 0),
        row("1010", 0, 5_000),
    ])];
    let status = status::build(
        &chart(),
        &entries,
        &[],
        &[],
        &[],
        Date::parse("2026-12-31").unwrap(),
    );
    assert_eq!(status.revenue.total_revenue, cents(50_000));
    assert_eq!(status.revenue.cost_of_sales, cents(20_000));
    assert_eq!(status.revenue.gross_profit, cents(30_000));
    assert_eq!(status.revenue.expenses, cents(5_000));
    assert_eq!(status.revenue.net_income, cents(25_000));
}

#[test]
fn unposted_entries_are_left_out() {
    let mut draft = entry(vec![row("1100", 90_000, 0), row("4000", 0, 90_000)]);
    draft.posted = false;
    let status = status::build(
        &chart(),
        &[draft],
        &[],
        &[],
        &[],
        Date::parse("2026-12-31").unwrap(),
    );
    assert_eq!(status.revenue.total_revenue, Cents::ZERO);
    assert_eq!(status.balances[0].balance, Cents::ZERO);
}

#[test]
fn balances_fill_the_reference_rows_in_order() {
    let entries = vec![entry(vec![row("1010", 12_345, 0)])];
    let status = status::build(
        &chart(),
        &entries,
        &[],
        &[],
        &[],
        Date::parse("2026-12-31").unwrap(),
    );
    assert_eq!(status.balances[0].description, "Cash on Hand");
    assert_eq!(status.balances[0].balance, cents(12_345));
    assert_eq!(status.balances[1].description, "Accounts Receivable");
}

#[test]
fn open_documents_appear_under_who_owes_what() {
    let customer = Party::new("Synthetic Buyer", Terms::net(30));
    let mut party = customer.clone();
    party.id = customer.id;
    let document = Document::new(
        customer.id,
        Date::parse("2026-12-01").unwrap(),
        &Terms::net(30),
        cents(77_700),
    );
    let status = status::build(
        &chart(),
        &[],
        &[document],
        &[],
        &[party],
        Date::parse("2026-12-31").unwrap(),
    );
    assert_eq!(status.customers_who_owe.len(), 1);
    assert_eq!(status.customers_who_owe[0].amount, cents(77_700));
    assert_eq!(status.aged_receivables.current, cents(77_700));
}
