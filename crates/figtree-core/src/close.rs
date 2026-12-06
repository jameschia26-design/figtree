//! Year-end close: income, cost of sales, expenses and "Equity-gets closed"
//! roll into Equity-Retained Earnings with one dated closing entry.
//!
//! Peachtree refuses to close a year when the chart has no retained-earnings
//! account, and closing is a no-op when there is nothing left to close.
use crate::account::{AccountType, Chart};
use crate::journal::{net, JournalEntry, JournalRow};
use crate::money::Cents;
use crate::period::FiscalYear;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CloseError {
    #[error("the chart has no {0} account")]
    MissingAccount(&'static str),
    #[error("the closing entry does not balance: {0}")]
    Unbalanced(Cents),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearClose {
    pub year: FiscalYear,
    /// Closing entry, absent when every closing account was already zero.
    pub entry: Option<JournalEntry>,
    /// Amount credited to retained earnings (negative when the year lost money).
    pub retained_delta: Cents,
    /// Accounts that were zeroed, with the amount each carried.
    pub closed: Vec<(String, Cents)>,
}

impl AccountType {
    /// Types that year-end close into retained earnings.
    pub fn closes_at_year_end(self) -> bool {
        matches!(
            self,
            Self::Income | Self::CostOfSales | Self::Expenses | Self::EquityGetsClosed
        )
    }
}

/// Builds the closing entry for `year` from the posted journals.
///
/// A missing retained-earnings account or several of them is an error; the
/// caller is expected to show the reference's prompt instead of guessing.
pub fn close_year(
    chart: &Chart,
    posted: &[JournalEntry],
    year: FiscalYear,
) -> Result<YearClose, CloseError> {
    let retained = match chart.retained_earnings() {
        Some(one) => one.number.clone(),
        None => return Err(CloseError::MissingAccount("Equity-Retained Earnings")),
    };

    let mut closed = Vec::new();
    let mut total = Cents::ZERO;
    for account in chart
        .accounts()
        .iter()
        .filter(|a| a.kind.closes_at_year_end())
    {
        let mut balance = Cents::ZERO;
        for entry in posted.iter().filter(|e| e.period.year == year && e.posted) {
            for row in entry.rows.iter().filter(|r| r.account == account.number) {
                balance = balance + net(row);
            }
        }
        if balance != Cents::ZERO {
            closed.push((account.number.clone(), balance));
            total = total + balance;
        }
    }

    if closed.is_empty() {
        return Ok(YearClose {
            year,
            entry: None,
            retained_delta: Cents::ZERO,
            closed,
        });
    }

    // Each closing account is posted on the side that zeroes it; retained
    // earnings takes the opposite of their combined net.
    let mut rows = Vec::new();
    for (number, balance) in &closed {
        let row = if *balance > Cents::ZERO {
            JournalRow::credit(number, "Close year", *balance)
        } else {
            JournalRow::debit(number, "Close year", Cents::ZERO - *balance)
        };
        rows.push(row);
    }
    let retained_row = if total > Cents::ZERO {
        JournalRow::debit(&retained, "Close year", total)
    } else {
        JournalRow::credit(&retained, "Close year", Cents::ZERO - total)
    };
    rows.push(retained_row);

    let entry = JournalEntry {
        id: uuid::Uuid::nil(),
        date: format!("{:04}-12-31", year.0),
        period: crate::period::Period::new(year.0, 12),
        reference: "CLOSE".to_string(),
        description: format!("Year-end close {}", year.0),
        reversing: false,
        rows,
        posted: true,
    };
    let (debit, credit) = entry.totals();
    if debit != credit {
        return Err(CloseError::Unbalanced(debit - credit));
    }
    Ok(YearClose {
        year,
        entry: Some(entry),
        retained_delta: Cents::ZERO - total,
        closed,
    })
}
