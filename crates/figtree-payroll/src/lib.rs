//! Singapore statutory payroll: CPF, SDL, SHG, the s.32 deduction cap,
//! proration, overtime and IR8A totals.
//!
//! Rules come from `spec/payroll-sg.md`. Amounts are integer cents and rates
//! are basis points, so no float ever touches money. Age bands follow the
//! reference app: `pay period year - birth year`, birthday ignored
//! (`spec/payroll-sg.md` §10 question 1).
pub mod cpf;
pub mod dates;
pub mod deductions;
pub mod ir8a;
pub mod journal;
pub mod overtime;
pub mod proration;
pub mod rates;
pub mod round;
pub mod sdl;
pub mod shg;

pub use rates::{AgeBand, CpfRate, CpfTable, Residency};
