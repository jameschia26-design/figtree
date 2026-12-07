//! Accounts receivable and payable subledgers: customers, vendors, invoices,
//! bills, receipts and aging. Amounts are integer cents.
use crate::money::Cents;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Civil date. Stored dates elsewhere are display strings; subledger dates
/// need real day arithmetic (terms, aging), so they use this type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Date {
    /// Parses a date the way the reference's fields accept one: `YYYY-MM-DD`,
    /// `M/D/YY` or `M/D/YYYY`, the last two being what a user types.
    pub fn parse(s: &str) -> Result<Self, ArapError> {
        let bad = || ArapError::BadDate(s.to_string());
        if s.contains('/') {
            let parts: Vec<&str> = s.split('/').collect();
            if parts.len() != 3 {
                return Err(bad());
            }
            let month: u8 = parts[0].trim().parse().map_err(|_| bad())?;
            let day: u8 = parts[1].trim().parse().map_err(|_| bad())?;
            let raw: i32 = parts[2].trim().parse().map_err(|_| bad())?;
            let year = if raw < 100 { 2000 + raw } else { raw };
            if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
                return Err(bad());
            }
            return Ok(Self { year, month, day });
        }
        // "Dec 6, 2026" and "December 6, 2026": the month is spelled, as several
        // reference windows print it.
        if let Some(date) = parse_month_name(s) {
            return Ok(date);
        }
        let mut parts = s.split('-');
        let (Some(y), Some(m), Some(d), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(bad());
        };
        let year: i32 = y.parse().map_err(|_| bad())?;
        let month: u8 = m.parse().map_err(|_| bad())?;
        let day: u8 = d.parse().map_err(|_| bad())?;
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return Err(bad());
        }
        Ok(Self { year, month, day })
    }

    /// The machine's own date, so a window can start on today as the reference
    /// does. Change System Date moves it, as it does in the reference.
    pub fn today() -> Self {
        if let Some(date) = system_date_override() {
            return date;
        }
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        // Howard Hinnant's civil-from-days, valid for every year since 1970.
        let days = seconds.div_euclid(86_400);
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        Self {
            year: (y + i64::from(m <= 2)) as i32,
            month: m as u8,
            day: d as u8,
        }
    }

    /// The reference's short form in the journal window: `M/D/YY`.
    pub fn us_short(self) -> String {
        format!("{}/{}/{:02}", self.month, self.day, self.year % 100)
    }

    /// The reference's long form in the invoice windows: `M/D/YYYY`.
    pub fn us_long(self) -> String {
        format!("{}/{}/{}", self.month, self.day, self.year)
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_day_number(self.day_number() + days)
    }

    /// The weekday with Sunday as 0, as the timesheet grid counts it.
    pub fn weekday_sun0(self) -> u8 {
        // 1970-01-01 was a Thursday, which is 4 when Sunday is 0.
        (self.day_number() + 4).rem_euclid(7) as u8
    }

    /// Whole days from `self` to `later`; negative when `later` is earlier.
    pub fn days_until(self, later: Self) -> i64 {
        later.day_number() - self.day_number()
    }

    // Howard Hinnant's civil-date algorithms; day 0 is 1970-01-01.
    fn day_number(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    fn from_day_number(n: i64) -> Self {
        let z = n + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = mp + if mp < 10 { 3 } else { -9 };
        Self {
            year: (y + i64::from(month <= 2)) as i32,
            month: month as u8,
            day: day as u8,
        }
    }
}

/// The date the operator set with Change System Date, held as days since the
/// Unix epoch so it can live in one atomic; `i64::MIN` means "not set".
static SYSTEM_DATE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(i64::MIN);

/// Sets the date every window starts on, or clears it back to the machine's own.
pub fn set_system_date(date: Option<Date>) {
    let days = date
        .map(|date| days_from_civil(date.year, date.month, date.day))
        .unwrap_or(i64::MIN);
    SYSTEM_DATE.store(days, std::sync::atomic::Ordering::Relaxed);
}

fn system_date_override() -> Option<Date> {
    let days = SYSTEM_DATE.load(std::sync::atomic::Ordering::Relaxed);
    if days == i64::MIN {
        return None;
    }
    Some(civil_from_days(days))
}

/// Howard Hinnant's days-from-civil, the inverse of the civil-from-days above.
fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> Date {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    Date {
        year: (y + i64::from(m <= 2)) as i32,
        month: m as u8,
        day: d as u8,
    }
}

/// Reads a spelled month: "Dec 6, 2026" or "December 6, 2026".
fn parse_month_name(s: &str) -> Option<Date> {
    let cleaned = s.replace(',', " ");
    let mut parts = cleaned.split_whitespace();
    let (month_word, day, year) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    let month = match month_word.to_ascii_lowercase().as_str() {
        "jan" | "january" => 1,
        "feb" | "february" => 2,
        "mar" | "march" => 3,
        "apr" | "april" => 4,
        "may" => 5,
        "jun" | "june" => 6,
        "jul" | "july" => 7,
        "aug" | "august" => 8,
        "sep" | "september" => 9,
        "oct" | "october" => 10,
        "nov" | "november" => 11,
        "dec" | "december" => 12,
        _ => return None,
    };
    let day: u8 = day.trim_end_matches(',').parse().ok()?;
    let year: i32 = year.parse().ok()?;
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return None;
    }
    Some(Date { year, month, day })
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        _ => 28,
    }
}

/// Payment terms, e.g. `2/10 net 30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Terms {
    pub net_days: i64,
    pub discount_days: i64,
    /// Whole percent; 0 means the terms carry no discount.
    pub discount_percent: i64,
}

impl Terms {
    pub const fn net(net_days: i64) -> Self {
        Self {
            net_days,
            discount_days: 0,
            discount_percent: 0,
        }
    }

    pub const fn with_discount(discount_days: i64, discount_percent: i64, net_days: i64) -> Self {
        Self {
            net_days,
            discount_days,
            discount_percent,
        }
    }

    pub fn due_date(&self, date: Date) -> Date {
        date.add_days(self.net_days)
    }

    /// Discount available when paid on or before the discount day, rounded
    /// half away from zero.
    pub fn discount(&self, amount: Cents, date: Date, paid_on: Date) -> Cents {
        if self.discount_percent == 0 || paid_on > date.add_days(self.discount_days) {
            return Cents::ZERO;
        }
        percent_of(amount, self.discount_percent)
    }
}

fn percent_of(amount: Cents, percent: i64) -> Cents {
    let scaled = i128::from(amount.cents()) * i128::from(percent);
    let whole = scaled / 100;
    let rest = scaled % 100;
    let rounded = if rest.abs() * 2 >= 100 {
        whole + scaled.signum()
    } else {
        whole
    };
    Cents::from_cents(rounded as i64)
}

/// A customer (AR) or vendor (AP); both sides carry the same record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Party {
    pub id: Uuid,
    pub name: String,
    pub terms: Terms,
    pub credit_limit: Option<Cents>,
    pub open_balance: Cents,
}

impl Party {
    pub fn new(name: &str, terms: Terms) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.trim().to_string(),
            terms,
            credit_limit: None,
            open_balance: Cents::ZERO,
        }
    }
}

pub type Customer = Party;
pub type Vendor = Party;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Applied {
    pub payment: Uuid,
    pub amount: Cents,
}

/// An AR invoice or AP bill; the two sides share one record shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    pub id: Uuid,
    pub party: Uuid,
    pub date: Date,
    pub due_date: Date,
    pub amount: Cents,
    pub paid: Cents,
    pub applied: Vec<Applied>,
}

impl Document {
    pub fn new(party: Uuid, date: Date, terms: &Terms, amount: Cents) -> Self {
        Self {
            id: Uuid::new_v4(),
            party,
            date,
            due_date: terms.due_date(date),
            amount,
            paid: Cents::ZERO,
            applied: Vec::new(),
        }
    }

    pub fn outstanding(&self) -> Cents {
        self.amount - self.paid
    }
}

pub type Invoice = Document;
pub type Bill = Document;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Application {
    pub document: Uuid,
    pub amount: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    pub id: Uuid,
    pub party: Uuid,
    pub date: Date,
    pub amount: Cents,
    pub applications: Vec<Application>,
}

impl Payment {
    pub fn new(party: Uuid, date: Date, amount: Cents) -> Self {
        Self {
            id: Uuid::new_v4(),
            party,
            date,
            amount,
            applications: Vec::new(),
        }
    }

    pub fn apply_to(&mut self, document: Uuid, amount: Cents) {
        self.applications.push(Application { document, amount });
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ArapError {
    #[error("{0:?} is not a valid YYYY-MM-DD date")]
    BadDate(String),
    #[error("document {0} does not exist")]
    UnknownDocument(Uuid),
    #[error("document {0} belongs to another party")]
    MismatchedParty(Uuid),
    #[error("document {0} is not open for a positive amount")]
    NonPositiveApplication(Uuid),
    #[error("payment applies {applied} in total but is only {amount}")]
    ExceedsPayment { amount: Cents, applied: Cents },
    #[error("document {document} has {outstanding} open, not {requested}")]
    OverApplication {
        document: Uuid,
        outstanding: Cents,
        requested: Cents,
    },
}

/// Applies a payment to its open documents. Nothing is written unless every
/// application validates, so a rejected payment leaves the subledger untouched.
pub fn apply_payment(payment: &Payment, documents: &mut [Document]) -> Result<(), ArapError> {
    let mut planned: Vec<(usize, Cents)> = Vec::new();
    for application in &payment.applications {
        if application.amount <= Cents::ZERO {
            return Err(ArapError::NonPositiveApplication(application.document));
        }
        let index = documents
            .iter()
            .position(|d| d.id == application.document)
            .ok_or(ArapError::UnknownDocument(application.document))?;
        if documents[index].party != payment.party {
            return Err(ArapError::MismatchedParty(application.document));
        }
        match planned.iter_mut().find(|(i, _)| *i == index) {
            Some((_, total)) => *total += application.amount,
            None => planned.push((index, application.amount)),
        }
    }

    let applied = planned.iter().fold(Cents::ZERO, |sum, (_, a)| sum + *a);
    if applied > payment.amount {
        return Err(ArapError::ExceedsPayment {
            amount: payment.amount,
            applied,
        });
    }
    for &(index, amount) in &planned {
        let outstanding = documents[index].outstanding();
        if amount > outstanding {
            return Err(ArapError::OverApplication {
                document: documents[index].id,
                outstanding,
                requested: amount,
            });
        }
    }

    for (index, amount) in planned {
        documents[index].paid += amount;
        documents[index].applied.push(Applied {
            payment: payment.id,
            amount,
        });
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgingBuckets {
    /// 0-30 days past due, including anything not yet due.
    pub current: Cents,
    pub days_31_60: Cents,
    pub days_61_90: Cents,
    pub days_91_120: Cents,
    pub over_120: Cents,
}

impl AgingBuckets {
    pub fn total(&self) -> Cents {
        self.current + self.days_31_60 + self.days_61_90 + self.days_91_120 + self.over_120
    }

    fn add(&mut self, days_past_due: i64, amount: Cents) {
        match days_past_due {
            ..=30 => self.current += amount,
            31..=60 => self.days_31_60 += amount,
            61..=90 => self.days_61_90 += amount,
            91..=120 => self.days_91_120 += amount,
            _ => self.over_120 += amount,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgingRow {
    pub party: Uuid,
    pub name: String,
    pub buckets: AgingBuckets,
    pub total: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgingReport {
    pub rows: Vec<AgingRow>,
    pub totals: AgingBuckets,
    pub total: Cents,
}

/// Ages the open documents of the given parties as at `as_of`. Documents with
/// no outstanding balance are left out, as are parties with none.
/// Puts one open amount into the bucket its due date falls in. The reference's
/// reports show four columns: 0-30, 31-60, 61-90 and everything past 90.
pub fn bucket_for(due: Date, as_of: Date, amount: Cents) -> AgingBuckets {
    let late = due.days_until(as_of).max(0);
    let mut buckets = AgingBuckets::default();
    match late {
        0..=30 => buckets.current = amount,
        31..=60 => buckets.days_31_60 = amount,
        61..=90 => buckets.days_61_90 = amount,
        91..=120 => buckets.days_91_120 = amount,
        _ => buckets.over_120 = amount,
    }
    buckets
}

pub fn aging(documents: &[Document], parties: &[Party], as_of: Date) -> AgingReport {
    let mut report = AgingReport {
        rows: Vec::new(),
        totals: AgingBuckets::default(),
        total: Cents::ZERO,
    };
    for party in parties {
        let mut buckets = AgingBuckets::default();
        for document in documents.iter().filter(|d| d.party == party.id) {
            let outstanding = document.outstanding();
            if outstanding <= Cents::ZERO {
                continue;
            }
            buckets.add(document.due_date.days_until(as_of), outstanding);
        }
        let total = buckets.total();
        if total.is_zero() {
            continue;
        }
        report.totals.current += buckets.current;
        report.totals.days_31_60 += buckets.days_31_60;
        report.totals.days_61_90 += buckets.days_61_90;
        report.totals.days_91_120 += buckets.days_91_120;
        report.totals.over_120 += buckets.over_120;
        report.total += total;
        report.rows.push(AgingRow {
            party: party.id,
            name: party.name.clone(),
            buckets,
            total,
        });
    }
    report
}

#[cfg(test)]
mod month_name_tests {
    use super::*;

    #[test]
    fn the_weekday_runs_sunday_first() {
        // 2026-12-06 was a Sunday, 2026-12-07 a Monday.
        assert_eq!(Date::parse("12/6/26").unwrap().weekday_sun0(), 0);
        assert_eq!(Date::parse("12/7/26").unwrap().weekday_sun0(), 1);
    }

    #[test]
    fn a_spelled_month_reads_as_a_date() {
        let long = Date::parse("December 6, 2026").expect("long");
        assert_eq!((long.year, long.month, long.day), (2026, 12, 6));
        let short = Date::parse("Dec 6, 2026").expect("short");
        assert_eq!((short.year, short.month, short.day), (2026, 12, 6));
    }

    #[test]
    fn a_spelled_month_that_is_not_a_date_is_refused() {
        assert!(Date::parse("Snack 6, 2026").is_err());
        assert!(Date::parse("December 32, 2026").is_err());
        assert!(Date::parse("December 2026").is_err());
    }
}

#[cfg(test)]
mod system_date_tests {
    use super::*;

    #[test]
    fn the_system_date_can_be_moved_and_cleared() {
        let machine = Date::today();
        let moved = Date {
            year: 2026,
            month: 12,
            day: 6,
        };
        set_system_date(Some(moved));
        assert_eq!(Date::today(), moved);
        set_system_date(None);
        assert_eq!(Date::today(), machine);
    }

    #[test]
    fn the_day_count_round_trips_for_any_date_in_the_open_years() {
        for (year, month, day) in [(2026, 1, 1), (2026, 12, 31), (2027, 2, 28), (2024, 2, 29)] {
            let days = days_from_civil(year, month, day);
            let back = civil_from_days(days);
            assert_eq!((back.year, back.month, back.day), (year, month, day));
        }
    }
}
