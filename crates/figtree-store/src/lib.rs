//! Company file persistence: one SQLite database per company.
//!
//! Every write runs inside a transaction and appends to the audit trail and the
//! change log. The change log is the hook for the later Tidal Ledger sync.
use figtree_core::account::{Account, AccountType, Chart};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use rusqlite::{params, Connection};
use uuid::Uuid;

pub mod exchange;
pub mod exchange_csv;
pub mod payroll;
pub mod subledger;
pub use subledger::{DocumentKind, DocumentRecord, ItemMove, MoveKind, PartyKind, PartyRecord};

const SCHEMA_VERSION: i64 = 11;

pub const MIGRATIONS: &[&str] = &[
    // v1
    "CREATE TABLE company (
       id TEXT PRIMARY KEY,
       name TEXT NOT NULL,
       fiscal_start_month INTEGER NOT NULL,
       current_year INTEGER NOT NULL,
       current_month INTEGER NOT NULL,
       accrual INTEGER NOT NULL,
       posting_method TEXT NOT NULL
     );
     CREATE TABLE account (
       id TEXT PRIMARY KEY,
       number TEXT NOT NULL UNIQUE,
       description TEXT NOT NULL,
       kind INTEGER NOT NULL,
       inactive INTEGER NOT NULL DEFAULT 0
     );
     CREATE TABLE journal (
       id TEXT PRIMARY KEY,
       date TEXT NOT NULL,
       year INTEGER NOT NULL,
       month INTEGER NOT NULL,
       reference TEXT NOT NULL,
       description TEXT NOT NULL,
       reversing INTEGER NOT NULL DEFAULT 0,
       posted INTEGER NOT NULL DEFAULT 0
     );
     CREATE TABLE journal_row (
       journal_id TEXT NOT NULL REFERENCES journal(id) ON DELETE CASCADE,
       line INTEGER NOT NULL,
       account TEXT NOT NULL,
       description TEXT NOT NULL,
       debit INTEGER NOT NULL,
       credit INTEGER NOT NULL,
       job TEXT,
       PRIMARY KEY (journal_id, line)
     );
     CREATE TABLE audit (
       id INTEGER PRIMARY KEY AUTOINCREMENT,
       at TEXT NOT NULL DEFAULT (datetime('now')),
       action TEXT NOT NULL,
       subject TEXT NOT NULL,
       detail TEXT
     );
     CREATE TABLE change_log (
       seq INTEGER PRIMARY KEY AUTOINCREMENT,
       entity TEXT NOT NULL,
       entity_id TEXT NOT NULL,
       op TEXT NOT NULL,
       at TEXT NOT NULL DEFAULT (datetime('now'))
     );
     CREATE INDEX change_log_entity ON change_log(entity, entity_id);",
    // v2
    "CREATE TABLE party (
       id TEXT PRIMARY KEY,
       name TEXT NOT NULL,
       kind TEXT NOT NULL,
       net_days INTEGER NOT NULL,
       discount_days INTEGER NOT NULL,
       discount_percent INTEGER NOT NULL,
       credit_limit INTEGER,
       inactive INTEGER NOT NULL DEFAULT 0
     );
     CREATE TABLE party_document (
       id TEXT PRIMARY KEY,
       party_id TEXT NOT NULL REFERENCES party(id),
       kind TEXT NOT NULL,
       date TEXT NOT NULL,
       due_date TEXT NOT NULL,
       amount INTEGER NOT NULL,
       paid INTEGER NOT NULL DEFAULT 0,
       net_days INTEGER NOT NULL,
       discount_days INTEGER NOT NULL,
       discount_percent INTEGER NOT NULL
     );
     CREATE TABLE payment (
       id TEXT PRIMARY KEY,
       party_id TEXT NOT NULL REFERENCES party(id),
       date TEXT NOT NULL,
       amount INTEGER NOT NULL
     );
     CREATE TABLE party_application (
       payment_id TEXT NOT NULL REFERENCES payment(id) ON DELETE CASCADE,
       document_id TEXT NOT NULL REFERENCES party_document(id) ON DELETE CASCADE,
       amount INTEGER NOT NULL,
       PRIMARY KEY (payment_id, document_id)
     );
     CREATE TABLE item (
       id TEXT PRIMARY KEY,
       description TEXT NOT NULL,
       method TEXT NOT NULL,
       on_hand INTEGER NOT NULL,
       value INTEGER NOT NULL
     );
     CREATE TABLE item_move (
       id INTEGER PRIMARY KEY AUTOINCREMENT,
       item_id TEXT NOT NULL REFERENCES item(id) ON DELETE CASCADE,
       date TEXT NOT NULL,
       kind TEXT NOT NULL,
       qty INTEGER NOT NULL,
       cost INTEGER NOT NULL,
       lot INTEGER
     );",
    // v3
    "CREATE TABLE employee (
       id TEXT PRIMARY KEY,
       code TEXT NOT NULL UNIQUE,
       name TEXT NOT NULL,
       birth_year INTEGER NOT NULL,
       residency TEXT NOT NULL,
       base_wage INTEGER NOT NULL,
       active INTEGER NOT NULL DEFAULT 1
     );
     CREATE TABLE payslip (
       id TEXT PRIMARY KEY,
       employee_id TEXT NOT NULL REFERENCES employee(id),
       run_date TEXT NOT NULL,
       gross INTEGER NOT NULL,
       employee_cpf INTEGER NOT NULL,
       employer_cpf INTEGER NOT NULL,
       sdl INTEGER NOT NULL,
       employee_shg INTEGER NOT NULL,
       employer_shg INTEGER NOT NULL,
       other_deductions INTEGER NOT NULL,
       net_pay INTEGER NOT NULL,
       journal_id TEXT
     );
     CREATE INDEX payslip_run ON payslip(run_date, employee_id);",
    // v4 — every typed field of the maintain windows, kept as the label the
    // reference uses so a later schema change can migrate on wording.
    "CREATE TABLE party_field (
       party_id TEXT NOT NULL REFERENCES party(id) ON DELETE CASCADE,
       label TEXT NOT NULL,
       value TEXT NOT NULL,
       PRIMARY KEY (party_id, label)
     );",
    // v5: the reference prints an invoice or bill number on its aged reports
    "ALTER TABLE party_document ADD COLUMN number TEXT NOT NULL DEFAULT ''",
    // v6: SHG routing needs the employee's race and religion, and any explicit
    // fund choice the reference stores as an override.
    "ALTER TABLE employee ADD COLUMN race TEXT NOT NULL DEFAULT '';
     ALTER TABLE employee ADD COLUMN religion TEXT NOT NULL DEFAULT '';
     ALTER TABLE employee ADD COLUMN shg_override TEXT NOT NULL DEFAULT '';",
    // v7: the item lines of an invoice or bill, so the item reports can print
    // what was sold and bought, line by line.
    "CREATE TABLE document_line (
       document_id TEXT NOT NULL,
       line_no INTEGER NOT NULL,
       item TEXT NOT NULL DEFAULT '',
       description TEXT NOT NULL DEFAULT '',
       quantity TEXT NOT NULL DEFAULT '',
       unit_price TEXT NOT NULL DEFAULT '',
       amount_cents INTEGER NOT NULL,
       account TEXT NOT NULL DEFAULT '',
       PRIMARY KEY (document_id, line_no)
     );",
    // v8: the item's own cost on each line, so the reports can print cost of
    // sales and gross profit instead of zero.
    "ALTER TABLE document_line ADD COLUMN cost_cents INTEGER NOT NULL DEFAULT 0",
    // v9: the columns the Payment List and Check Register print (p-559).
    "ALTER TABLE payment ADD COLUMN kind TEXT NOT NULL DEFAULT 'payment';
     ALTER TABLE payment ADD COLUMN number TEXT NOT NULL DEFAULT '';
     ALTER TABLE payment ADD COLUMN period INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE payment ADD COLUMN cash_account TEXT NOT NULL DEFAULT '';
     ALTER TABLE payment ADD COLUMN memo TEXT NOT NULL DEFAULT ''",
    // v10: a party restored from a backup whose terms this build does not read
    // yet must say so, rather than pass off zero days as the company's terms.
    "ALTER TABLE party ADD COLUMN terms_known INTEGER NOT NULL DEFAULT 1",
    // v11: which window posted a cash journal, linked by id, so the cash
    // journals and the Check Register never guess from amounts and dates. A
    // check to a payee with no vendor record has no payment row.
    "CREATE TABLE cash_transaction (
       id INTEGER PRIMARY KEY AUTOINCREMENT,
       journal_id TEXT NOT NULL UNIQUE REFERENCES journal(id) ON DELETE CASCADE,
       payment_id TEXT UNIQUE REFERENCES payment(id) ON DELETE SET NULL,
       source TEXT NOT NULL,
       number TEXT NOT NULL,
       date TEXT NOT NULL,
       payee TEXT NOT NULL,
       cash_account TEXT NOT NULL
     )",
];

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error("unknown account type {0}")]
    AccountType(i64),
    #[error("account {0} not found")]
    NoAccount(String),
    #[error("schema version {found} is newer than this build ({expected})")]
    SchemaTooNew { found: i64, expected: i64 },
    #[error(transparent)]
    Close(#[from] figtree_core::close::CloseError),
    #[error(transparent)]
    Posting(#[from] figtree_core::posting::PostingError),
    #[error(transparent)]
    Arap(#[from] figtree_core::arap::ArapError),
    #[error(transparent)]
    Inventory(#[from] figtree_core::inventory::InventoryError),
    #[error("{0} value {1:?} is not recognised")]
    BadValue(&'static str, String),
    #[error("party {0} not found")]
    NoParty(Uuid),
    #[error("item {0} not found")]
    NoItem(String),
    #[error("{0}")]
    Exchange(String),
}

/// One row of the audit log, as the Audit Trail Report prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRow {
    pub at: String,
    pub action: String,
    pub subject: String,
    pub detail: String,
}

/// Identity and settings of the company stored in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanyInfo {
    pub id: Uuid,
    pub name: String,
    pub fiscal_start_month: u8,
    pub current_year: i32,
    pub current_month: u8,
    pub accrual: bool,
    pub realtime_posting: bool,
}

/// One company file.
pub struct CompanyDb {
    conn: Connection,
    /// Where the company file lives, so exports land beside it.
    path: Option<std::path::PathBuf>,
}

impl CompanyDb {
    /// Writes a consistent copy of the company file to `target`.
    pub fn save_copy(&self, target: impl AsRef<std::path::Path>) -> Result<(), StoreError> {
        let path = target.as_ref().to_string_lossy().replace('\'', "''");
        self.conn.execute_batch(&format!("VACUUM INTO '{path}'"))?;
        Ok(())
    }

    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        let conn = Connection::open(&path)?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self {
            conn,
            path: Some(path),
        };
        db.migrate()?;
        Ok(db)
    }

    /// The company file's path, when it was opened from one.
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// Opens an archived company read-only: SQLite itself refuses every write,
    /// so an archived company can be read and printed but never changed.
    pub fn open_read_only(path: impl AsRef<std::path::Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        let conn = Connection::open(&path)?;
        conn.pragma_update(None, "query_only", "ON")?;
        Ok(Self {
            conn,
            path: Some(path),
        })
    }

    pub fn open_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self { conn, path: None };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )?;
        let found: i64 = self
            .conn
            .query_row(
                "SELECT value FROM meta WHERE key='schema_version'",
                [],
                |r| r.get::<_, String>(0),
            )
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if found > SCHEMA_VERSION {
            return Err(StoreError::SchemaTooNew {
                found,
                expected: SCHEMA_VERSION,
            });
        }
        if found < SCHEMA_VERSION {
            let tx = self.conn.unchecked_transaction()?;
            for (i, sql) in MIGRATIONS.iter().enumerate() {
                if i as i64 >= found {
                    tx.execute_batch(sql)?;
                }
            }
            tx.execute(
                "INSERT INTO meta(key,value) VALUES('schema_version',?1)
                 ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![SCHEMA_VERSION.to_string()],
            )?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn create_company(
        &mut self,
        name: &str,
        periods: &PeriodSettings,
        accrual: bool,
        realtime_posting: bool,
    ) -> Result<Uuid, StoreError> {
        let tx = self.conn.transaction()?;
        let id = create_company_in(&tx, name, periods, accrual, realtime_posting)?;
        tx.commit()?;
        Ok(id)
    }

    /// Starts a transaction on the company file, for the store's own
    /// transaction-aware writers.
    pub(crate) fn begin(&mut self) -> Result<rusqlite::Transaction<'_>, StoreError> {
        Ok(self.conn.transaction()?)
    }

    /// Write a whole chart in one transaction, or nothing at all.
    ///
    /// Each row is the reference's own tuple: number, description, and its
    /// account-type number. A type number that has no proven meaning refuses
    /// the whole import before a single account is written.
    pub fn import_chart(&mut self, rows: &[(String, String, u16)]) -> Result<usize, StoreError> {
        if rows.is_empty() {
            return Err(StoreError::AccountType(-1));
        }
        let mut prepared = Vec::with_capacity(rows.len());
        for (number, description, kind) in rows {
            let kind = figtree_core::account::AccountType::from_reference_number(*kind)
                .ok_or(StoreError::AccountType(*kind as i64))?;
            prepared.push((number.clone(), description.clone(), kind));
        }
        let tx = self.conn.transaction()?;
        for (number, description, kind) in &prepared {
            let id = uuid::Uuid::new_v4();
            tx.execute(
                "INSERT INTO account(id,number,description,kind,inactive) VALUES(?1,?2,?3,?4,0)",
                params![id.to_string(), number, description, *kind as i64],
            )?;
            audit(&tx, "create", "account", number)?;
            tx.execute(
                "INSERT INTO change_log(entity,entity_id,op) VALUES('account',?1,'create')",
                params![id.to_string()],
            )?;
        }
        tx.commit()?;
        Ok(prepared.len())
    }

    pub fn company_name(&self) -> Result<String, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT name FROM company LIMIT 1", [], |r| r.get(0))?)
    }

    pub fn add_account(&mut self, account: &Account) -> Result<(), StoreError> {
        self.add_accounts(std::slice::from_ref(account))
    }

    /// Writes every account in one transaction, or none of them.
    pub fn add_accounts(&mut self, accounts: &[Account]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        for account in accounts {
            insert_account_in(&tx, account)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn chart(&self) -> Result<Chart, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id,number,description,kind,inactive FROM account ORDER BY number")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
            ))
        })?;
        let mut chart = Chart::default();
        for row in rows {
            let (id, number, description, kind, inactive) = row?;
            let kind = AccountType::ALL
                .get(kind as usize)
                .copied()
                .ok_or(StoreError::AccountType(kind))?;
            chart
                .add(Account {
                    id: Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4()),
                    number,
                    description,
                    kind,
                    inactive: inactive != 0,
                })
                .map_err(|_e| StoreError::NoAccount(id))?;
        }
        Ok(chart)
    }

    pub fn save_journal(&mut self, entry: &JournalEntry) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        insert_journal(&tx, entry)?;
        tx.commit()?;
        Ok(())
    }

    /// Company identity and accounting settings, for the status bar and the
    /// period checks.
    /// Company settings that are not part of the company row, kept as text in
    /// the same store so the payroll wizard and any future screen can add their
    /// own keys without a schema change.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO meta(key,value) VALUES(?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![format!("setting.{key}"), value],
        )?;
        audit(&tx, "save", "setting", key)?;
        tx.commit()?;
        Ok(())
    }

    /// One stored setting, if the company has it.
    pub fn setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT value FROM meta WHERE key=?1",
                params![format!("setting.{key}")],
                |r| r.get::<_, String>(0),
            )
            .ok())
    }

    /// Every stored setting whose key starts with the prefix, in key order.
    pub fn settings_with_prefix(&self, prefix: &str) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT key, value FROM meta WHERE key LIKE ?1 ORDER BY key")?;
        let rows = stmt.query_map(params![format!("setting.{prefix}%")], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Updates the few company details Maintain Company Information can change
    /// on the company row itself.
    pub fn set_company_details(
        &mut self,
        name: &str,
        accrual: bool,
        realtime: bool,
    ) -> Result<(), StoreError> {
        if name.trim().is_empty() {
            return Err(StoreError::BadValue("company.name", name.into()));
        }
        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE company SET name=?1, accrual=?2, posting_method=?3",
            params![
                name.trim(),
                accrual as i64,
                if realtime { "realtime" } else { "batch" }
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Moves the company into another open period, as Change Accounting
    /// Period does. A period that is not open is refused.
    pub fn set_current_period(
        &mut self,
        period: figtree_core::period::Period,
    ) -> Result<(), StoreError> {
        let settings = self.period_settings()?;
        if !settings.open_years.contains(&period.year) || !(1..=12).contains(&period.month) {
            return Err(StoreError::BadValue(
                "company.current_period",
                format!("{}-{:02}", period.year.0, period.month),
            ));
        }
        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE company SET current_year=?1, current_month=?2",
            params![period.year.0, period.month],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn info(&self) -> Result<CompanyInfo, StoreError> {
        let row = self.conn.query_row(
            "SELECT id,name,fiscal_start_month,current_year,current_month,accrual,posting_method
             FROM company LIMIT 1",
            [],
            |r| {
                Ok(CompanyInfo {
                    id: Uuid::parse_str(&r.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                    name: r.get(1)?,
                    fiscal_start_month: r.get(2)?,
                    current_year: r.get(3)?,
                    current_month: r.get(4)?,
                    accrual: r.get::<_, i64>(5)? != 0,
                    realtime_posting: r.get::<_, String>(6)? == "real-time",
                })
            },
        )?;
        Ok(row)
    }

    /// Period settings rebuilt from the stored company row.
    pub fn period_settings(&self) -> Result<PeriodSettings, StoreError> {
        let info = self.info()?;
        Ok(PeriodSettings::new(
            info.fiscal_start_month,
            Period::new(info.current_year, info.current_month),
        ))
    }

    /// Runs the year-end close and moves the company into the first period of
    /// the next fiscal year. Returns the closing journal when one was needed.
    ///
    /// The whole operation is one transaction: a failure leaves the company in
    /// the old year with no closing entry.
    pub fn close_year(
        &mut self,
        year: figtree_core::period::FiscalYear,
    ) -> Result<Option<Uuid>, StoreError> {
        let chart = self.chart()?;
        let entries = self.journals()?;
        let close = figtree_core::close::close_year(&chart, &entries, year)?;
        let info = self.info()?;
        let tx = self.conn.transaction()?;
        let mut closing_id = None;
        if let Some(entry) = &close.entry {
            insert_journal(&tx, entry)?;
            audit(&tx, "close", "year", &year.0.to_string())?;
            closing_id = Some(entry.id);
        }
        // Peachtree starts the new year in its first fiscal month.
        let next = if info.current_month == 12 {
            (info.current_year + 1, info.fiscal_start_month)
        } else {
            (info.current_year, info.current_month + 1)
        };
        tx.execute(
            "UPDATE company SET current_year=?1, current_month=?2",
            params![next.0, next.1],
        )?;
        tx.execute(
            "INSERT INTO change_log(entity,entity_id,op) VALUES('company','current','update')",
            [],
        )?;
        tx.commit()?;
        Ok(closing_id)
    }

    /// Removes every journal dated before `year`, as the purge does once that
    /// year is closed. One transaction, and one audit row per purged journal.
    pub fn purge_before(
        &mut self,
        year: figtree_core::period::FiscalYear,
    ) -> Result<usize, StoreError> {
        let doomed: Vec<(String, String)> = {
            let mut stmt = self
                .conn
                .prepare("SELECT id, reference FROM journal WHERE year < ?1")?;
            let rows = stmt.query_map(params![year.0], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let tx = self.conn.transaction()?;
        for (id, reference) in &doomed {
            tx.execute("DELETE FROM journal_row WHERE journal_id=?1", params![id])?;
            tx.execute("DELETE FROM journal WHERE id=?1", params![id])?;
            audit(&tx, "purge", "journal", reference)?;
        }
        if !doomed.is_empty() {
            tx.execute(
                "INSERT INTO change_log(entity,entity_id,op) VALUES('journal','purge','delete')",
                [],
            )?;
        }
        tx.commit()?;
        Ok(doomed.len())
    }

    pub fn journals(&self) -> Result<Vec<JournalEntry>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id,date,year,month,reference,description,reversing,posted FROM journal ORDER BY date, id",
        )?;
        type Head = (String, String, i32, u8, String, String, bool, bool);
        let heads: Vec<Head> = stmt
            .query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get::<_, i64>(6)? != 0,
                    r.get::<_, i64>(7)? != 0,
                ))
            })?
            .collect::<Result<_, _>>()?;
        let mut out = Vec::new();
        let mut rstmt = self.conn.prepare(
            "SELECT account,description,debit,credit,job FROM journal_row
             WHERE journal_id=?1 ORDER BY line",
        )?;
        for (id, date, year, month, reference, description, reversing, posted) in heads {
            let rows = rstmt
                .query_map(params![id], |r| {
                    Ok(JournalRow {
                        account: r.get(0)?,
                        description: r.get(1)?,
                        debit: Cents::from_cents(r.get(2)?),
                        credit: Cents::from_cents(r.get(3)?),
                        job: r.get(4)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            out.push(JournalEntry {
                id: Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4()),
                date,
                period: Period::new(year, month),
                reference,
                description,
                reversing,
                rows,
                posted,
            });
        }
        Ok(out)
    }

    /// One audit row, for something worth recording that is not a write of its
    /// own — a restored document the file carried no ledger line for.
    pub fn record_note(
        &mut self,
        action: &str,
        subject: &str,
        detail: &str,
    ) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        audit(&tx, action, subject, detail)?;
        tx.commit()?;
        Ok(())
    }

    /// Every audit row, oldest first. `at` is SQLite's `datetime('now')` text.
    pub fn audit_rows(&self) -> Result<Vec<AuditRow>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT at, action, subject, detail FROM audit ORDER BY id")?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(AuditRow {
                at: row.get(0)?,
                action: row.get(1)?,
                subject: row.get(2)?,
                detail: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            });
        }
        Ok(out)
    }

    pub fn audit_count(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT count(*) FROM audit", [], |r| r.get(0))?)
    }

    pub fn change_count(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT count(*) FROM change_log", [], |r| r.get(0))?)
    }
}

/// Writes one company row and its audit/change-log rows inside the caller's
/// transaction.
fn create_company_in(
    tx: &Connection,
    name: &str,
    periods: &PeriodSettings,
    accrual: bool,
    realtime_posting: bool,
) -> Result<Uuid, StoreError> {
    let id = Uuid::new_v4();
    tx.execute(
        "INSERT INTO company(id,name,fiscal_start_month,current_year,current_month,accrual,posting_method)
         VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![
            id.to_string(),
            name,
            periods.fiscal_start_month,
            periods.current.year.0,
            periods.current.month,
            accrual as i64,
            if realtime_posting { "real-time" } else { "batch" }
        ],
    )?;
    tx.execute(
        "INSERT INTO audit(action,subject,detail) VALUES('create','company',?1)",
        params![name],
    )?;
    tx.execute(
        "INSERT INTO change_log(entity,entity_id,op) VALUES('company',?1,'create')",
        params![id.to_string()],
    )?;
    Ok(id)
}

/// Writes one account and its audit/change-log rows inside the caller's
/// transaction.
fn insert_account_in(tx: &Connection, account: &Account) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO account(id,number,description,kind,inactive) VALUES(?1,?2,?3,?4,?5)",
        params![
            account.id.to_string(),
            account.number,
            account.description,
            account.kind as i64,
            account.inactive as i64
        ],
    )?;
    audit(tx, "create", "account", &account.number)?;
    tx.execute(
        "INSERT INTO change_log(entity,entity_id,op) VALUES('account',?1,'create')",
        params![account.id.to_string()],
    )?;
    Ok(())
}

/// Writes one journal and its audit/change-log rows inside the caller's
/// transaction, so a caller can add its own rows atomically.
fn insert_journal(conn: &Connection, entry: &JournalEntry) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO journal(id,date,year,month,reference,description,reversing,posted)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            entry.id.to_string(),
            entry.date,
            entry.period.year.0,
            entry.period.month,
            entry.reference,
            entry.description,
            entry.reversing as i64,
            entry.posted as i64
        ],
    )?;
    for (line, row) in entry.rows.iter().enumerate() {
        conn.execute(
            "INSERT INTO journal_row(journal_id,line,account,description,debit,credit,job)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![
                entry.id.to_string(),
                line as i64,
                row.account,
                row.description,
                row.debit.cents(),
                row.credit.cents(),
                row.job
            ],
        )?;
    }
    audit(conn, "create", "journal", &entry.id.to_string())?;
    conn.execute(
        "INSERT INTO change_log(entity,entity_id,op) VALUES('journal',?1,'create')",
        params![entry.id.to_string()],
    )?;
    Ok(())
}

fn audit(tx: &Connection, action: &str, subject: &str, detail: &str) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO audit(action,subject,detail) VALUES(?1,?2,?3)",
        params![action, subject, detail],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::journal::{validate, JournalRow};

    fn company() -> CompanyDb {
        let mut db = CompanyDb::open_memory().unwrap();
        db.create_company(
            "SYNTHETIC PARITY FIXTURE",
            &PeriodSettings::new(1, Period::new(2026, 12)),
            true,
            true,
        )
        .unwrap();
        for (n, d, k) in [
            ("1000", "Synthetic Cash", AccountType::Cash),
            ("3000", "Synthetic Capital", AccountType::EquityDoesntClose),
            (
                "3100",
                "Synthetic Retained Earnings",
                AccountType::EquityRetainedEarnings,
            ),
        ] {
            db.add_account(&Chart::new_account(n, d, k)).unwrap();
        }
        db
    }

    #[test]
    fn round_trips_a_journal_and_keeps_the_audit_trail() {
        let mut db = company();
        let entry = JournalEntry {
            id: Uuid::new_v4(),
            date: "12/05/26".into(),
            period: Period::new(2026, 12),
            reference: String::new(),
            description: "Synthetic funding".into(),
            reversing: false,
            rows: vec![
                JournalRow::debit(
                    "1000",
                    "Synthetic funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
                JournalRow::credit(
                    "3000",
                    "Synthetic funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
            ],
            posted: true,
        };
        validate(
            &entry,
            &db.chart().unwrap(),
            &PeriodSettings::new(1, Period::new(2026, 12)),
        )
        .unwrap();
        db.save_journal(&entry).unwrap();
        let loaded = db.journals().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].rows, entry.rows);
        assert!(db.audit_count().unwrap() >= 2);
        assert!(db.change_count().unwrap() >= 2);
    }

    #[test]
    fn a_too_new_schema_is_refused() {
        let db = CompanyDb::open_memory().unwrap();
        db.conn
            .execute(
                "INSERT INTO meta(key,value) VALUES('schema_version','99')
                 ON CONFLICT(key) DO UPDATE SET value='99'",
                [],
            )
            .unwrap();
        match db.migrate() {
            Err(StoreError::SchemaTooNew { found, .. }) => assert_eq!(found, 99),
            other => panic!("expected SchemaTooNew, got {other:?}"),
        }
    }
}
