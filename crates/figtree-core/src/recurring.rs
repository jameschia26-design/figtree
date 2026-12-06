//! Memorized (recurring) transactions: templates that generate journals on a
//! schedule, exactly as the reference's Memorized Transactions list does.
use crate::journal::{JournalEntry, JournalRow};
use crate::money::Cents;
use crate::period::Period;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Frequency {
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
}

impl Frequency {
    /// Steps the date string `MM/DD/YY` forward by one period. Month arithmetic
    /// clamps to the end of a short month (31 Jan + 1 month = 28/29 Feb).
    pub fn advance(self, date: &str) -> Option<String> {
        let (month, day, year) = parse(date)?;
        let (mut m, mut y) = (month as i32, year as i32);
        let mut d = day as i32;
        match self {
            Self::Weekly => {
                let (ny, nm, nd) = add_days(y, m as u8, d as u8, 7)?;
                return Some(format!("{:02}/{:02}/{:02}", nm, nd, ny % 100));
            }
            Self::Monthly => m += 1,
            Self::Quarterly => m += 3,
            Self::Yearly => y += 1,
        }
        while m > 12 {
            m -= 12;
            y += 1;
        }
        let last = days_in_month(y, m as u8);
        if d > last {
            d = last;
        }
        Some(format!("{:02}/{:02}/{:02}", m, d, y % 100))
    }
}

fn parse(date: &str) -> Option<(u8, u8, u16)> {
    let mut parts = date.split('/');
    let m: u8 = parts.next()?.parse().ok()?;
    let d: u8 = parts.next()?.parse().ok()?;
    let y: u16 = parts.next()?.parse().ok()?;
    (1..=12).contains(&m).then_some(())?;
    let full_year = y as i32 + if y < 70 { 2000 } else { 1900 };
    if !(1..=days_in_month(full_year, m) as u8).contains(&d) {
        return None;
    }
    Some((m, d, y))
}

fn days_in_month(year: i32, month: u8) -> i32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 30,
    }
}

fn add_days(year: i32, month: u8, day: u8, days: i32) -> Option<(i32, u8, u8)> {
    let mut y = year;
    let mut m = month as i32;
    let mut d = day as i32 + days;
    loop {
        let dim = days_in_month(y, m as u8);
        if d <= dim {
            break;
        }
        d -= dim;
        m += 1;
        if m > 12 {
            m = 1;
            y += 1;
        }
    }
    Some((y, m as u8, d as u8))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub id: Uuid,
    pub name: String,
    pub reference: String,
    pub description: String,
    pub frequency: Frequency,
    pub next_date: String,
    pub rows: Vec<JournalRow>,
    /// Number of entries made so far; the reference keeps this count on the row.
    pub generated: u32,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RecurringError {
    #[error("date {0} is not MM/DD/YY")]
    BadDate(String),
    #[error("template has no rows")]
    Empty,
    #[error("template does not balance by {0}")]
    Unbalanced(Cents),
}

impl Template {
    pub fn new(
        name: &str,
        reference: &str,
        frequency: Frequency,
        first_date: &str,
        rows: Vec<JournalRow>,
    ) -> Result<Self, RecurringError> {
        if rows.is_empty() {
            return Err(RecurringError::Empty);
        }
        let debit: Cents = rows.iter().fold(Cents::ZERO, |a, r| a + r.debit);
        let credit: Cents = rows.iter().fold(Cents::ZERO, |a, r| a + r.credit);
        if debit != credit {
            return Err(RecurringError::Unbalanced(debit - credit));
        }
        if parse(first_date).is_none() {
            return Err(RecurringError::BadDate(first_date.to_string()));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            name: name.to_string(),
            reference: reference.to_string(),
            description: name.to_string(),
            frequency,
            next_date: first_date.to_string(),
            rows,
            generated: 0,
        })
    }

    /// Builds the journal for the next due date and moves the template on.
    pub fn generate(
        &mut self,
        period_of: impl Fn(&str) -> Period,
    ) -> Result<JournalEntry, RecurringError> {
        let date = self.next_date.clone();
        let next = self
            .frequency
            .advance(&date)
            .ok_or_else(|| RecurringError::BadDate(date.clone()))?;
        let entry = JournalEntry {
            id: Uuid::new_v4(),
            date: date.clone(),
            period: period_of(&date),
            reference: self.reference.clone(),
            description: self.description.clone(),
            reversing: false,
            rows: self.rows.clone(),
            posted: true,
        };
        self.next_date = next;
        self.generated += 1;
        Ok(entry)
    }

    pub fn due_on(&self, date: &str) -> bool {
        // MM/DD/YY compares correctly as a string only when both sides are
        // zero padded, which the reference's date format guarantees.
        let (Some((m, d, y)), Some((m2, d2, y2))) = (parse(&self.next_date), parse(date)) else {
            return false;
        };
        (y, m, d) <= (y2, m2, d2)
    }

    /// Every entry due up to `until`, which is what "Generate" does in bulk.
    pub fn generate_until(
        &mut self,
        until: &str,
        period_of: impl Fn(&str) -> Period,
    ) -> Result<Vec<JournalEntry>, RecurringError> {
        let mut out = Vec::new();
        let mut guard = 0;
        while self.due_on(until) {
            out.push(self.generate(&period_of)?);
            guard += 1;
            if guard > 1_000 {
                return Err(RecurringError::BadDate(until.to_string()));
            }
        }
        Ok(out)
    }
}
