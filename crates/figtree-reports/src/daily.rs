//! Daily Register.
//!
//! One row per transaction type with a count and an amount for the chosen day
//! and for the whole period, exactly as the window lists them (capture p-308).

use figtree_core::arap::Date;
use figtree_core::journal::JournalEntry;
use figtree_core::money::Cents;

/// The row labels, in the reference's order.
pub const TYPES: [&str; 15] = [
    "Quotes",
    "Sales Orders",
    "Proposals",
    "Invoices & Credits",
    "Cash Receipts",
    "Purchase Orders",
    "Purchases & Credits",
    "Payments",
    "Payroll Checks",
    "Expense Tickets",
    "Payroll Checks (direct deposit)",
    "Journal Entries",
    "Inventory Adjustments",
    "Assembly Adjustments",
    "Job Register",
];

pub const COLUMNS: [&str; 5] = [
    "Type",
    "Total Transactions",
    "Amount",
    "Total Transactions",
    "Amount",
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
    pub kind: &'static str,
    pub day_count: usize,
    pub day_amount: Cents,
    pub period_count: usize,
    pub period_amount: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Register {
    pub rows: Vec<Row>,
    pub day_count: usize,
    pub day_amount: Cents,
    pub period_count: usize,
    pub period_amount: Cents,
}

/// Which row a journal belongs to. Figtree names its journals by reference, so
/// the register reads the same prefixes it writes.
pub fn classify(entry: &JournalEntry) -> &'static str {
    let reference = entry.reference.to_ascii_uppercase();
    let description = entry.description.to_ascii_lowercase();
    if description.contains("payroll") || description.contains("net pay") {
        "Payroll Checks"
    } else if reference.starts_with("GJ") {
        "Journal Entries"
    } else if reference.starts_with("INV") || reference.starts_with('I') {
        "Invoices & Credits"
    } else if reference.starts_with("R") || description.contains("receipt") {
        "Cash Receipts"
    } else if reference.starts_with("B") || description.contains("bill") {
        "Purchases & Credits"
    } else if reference.starts_with('P') || description.contains("payment") {
        "Payments"
    } else {
        "Journal Entries"
    }
}

/// The amount a journal stands for: its debit total, so a credit memo counts as
/// its own value rather than a negative.
pub fn amount(entry: &JournalEntry) -> Cents {
    let (debit, _) = entry.totals();
    debit
}

pub fn daily_register(day: Date, period: (i32, u8), entries: &[JournalEntry]) -> Register {
    let mut register = Register {
        day_count: 0,
        day_amount: Cents::ZERO,
        period_count: 0,
        period_amount: Cents::ZERO,
        rows: TYPES
            .iter()
            .map(|kind| Row {
                kind,
                ..Row::default()
            })
            .collect(),
    };
    for entry in entries {
        let Some(entry_date) = Date::parse(&entry.date).ok() else {
            continue;
        };
        let in_period = entry_date.year == period.0 && entry_date.month == period.1;
        let value = amount(entry);
        let kind = classify(entry);
        let Some(row) = register.rows.iter_mut().find(|row| row.kind == kind) else {
            continue;
        };
        if in_period {
            row.period_count += 1;
            row.period_amount += value;
            register.period_count += 1;
            register.period_amount += value;
        }
        if entry_date == day {
            row.day_count += 1;
            row.day_amount += value;
            register.day_count += 1;
            register.day_amount += value;
        }
    }
    register
}

/// The window's heading line: "Sunday, December 06, 2026".
pub fn heading(day: Date) -> String {
    const WEEKDAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    const MONTHS: [&str; 12] = [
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
    format!(
        "{}, {} {:02}, {}",
        WEEKDAYS[day.weekday_sun0() as usize],
        MONTHS[(day.month as usize).clamp(1, 12) - 1],
        day.day,
        day.year
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::journal::JournalRow;
    use figtree_core::period::Period;
    use uuid::Uuid;

    fn entry(reference: &str, date: &str, cents: i64) -> JournalEntry {
        let day = Date::parse(date).expect("date");
        JournalEntry {
            id: Uuid::new_v4(),
            date: date.to_string(),
            period: Period::new(day.year, day.month),
            reference: reference.to_string(),
            description: String::new(),
            reversing: false,
            rows: vec![
                JournalRow::debit("1010", "cash", Cents::from_cents(cents)),
                JournalRow::credit("4000", "sales", Cents::from_cents(cents)),
            ],
            posted: true,
        }
    }

    #[test]
    fn the_register_counts_the_day_and_the_period_separately() {
        let day = Date::parse("12/6/26").expect("date");
        let entries = vec![
            entry("INV-1", "12/6/26", 100_000),
            entry("R-1", "12/2/26", 100_000),
            entry("B-1", "12/3/26", 50_000),
            entry("GJ1", "12/6/26", 825_000),
        ];
        let register = daily_register(day, (2026, 12), &entries);
        assert_eq!(register.day_count, 2);
        assert_eq!(register.day_amount, Cents::from_cents(925_000));
        assert_eq!(register.period_count, 4);
        assert_eq!(register.period_amount, Cents::from_cents(1_075_000));
        let invoices = register
            .rows
            .iter()
            .find(|row| row.kind == "Invoices & Credits")
            .expect("row");
        assert_eq!(invoices.day_count, 1);
        assert_eq!(invoices.day_amount, Cents::from_cents(100_000));
        let receipts = register
            .rows
            .iter()
            .find(|row| row.kind == "Cash Receipts")
            .expect("row");
        assert_eq!(receipts.period_count, 1);
        assert_eq!(receipts.period_amount, Cents::from_cents(100_000));
    }

    #[test]
    fn the_heading_reads_sunday_december_06_2026() {
        assert_eq!(
            heading(Date::parse("12/6/26").expect("date")),
            "Sunday, December 06, 2026"
        );
    }
}
