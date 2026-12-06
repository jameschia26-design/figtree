//! Accounting domain: money, chart, periods, journals, posting, audit.
//!
//! Rules follow Peachtree 2010 behaviour as observed in the reference VM and
//! documented in its help (`spec/behaviour/`). Amounts are integer cents.
pub mod account;
pub mod arap;
pub mod banking;
pub mod bankrec;
pub mod budget;
pub mod close;
pub mod inventory;
pub mod jobs;
pub mod journal;
pub mod money;
pub mod period;
pub mod posting;
pub mod recurring;
pub mod sales_tax;
