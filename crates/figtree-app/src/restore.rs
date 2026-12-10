//! Restore Wizard: four steps, matching the reference's 8000-8003 dialogs.
//!
//! The wizard never writes to the backup it opens: the source file is opened
//! read-only and the restored company is written to a new file, so a failed or
//! partial restore cannot damage the customer's archive.
use serde::{Deserialize, Serialize};

/// One company found inside a backup file.
/// Asked before the wizard closes on its last step (capture p-566).
pub const CANCEL_PROMPT: &str = "Are you sure you want to cancel the Restore Wizard?";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupCompany {
    pub name: String,
    pub period: String,
    /// Number of tables the reader could decode; 0 means "listed only".
    pub tables: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    SelectFile,
    SelectCompany,
    Options,
    Confirm,
}

impl Step {
    pub fn title(self) -> &'static str {
        match self {
            Self::SelectFile => "Restore Wizard - Select Backup File",
            Self::SelectCompany => "Restore Wizard - Select Company",
            Self::Options => "Restore Wizard - Restore Options",
            Self::Confirm => "Restore Wizard - Confirmation",
        }
    }

    fn next(self) -> Option<Self> {
        match self {
            Self::SelectFile => Some(Self::SelectCompany),
            Self::SelectCompany => Some(Self::Options),
            Self::Options => Some(Self::Confirm),
            Self::Confirm => None,
        }
    }

    fn back(self) -> Option<Self> {
        match self {
            Self::SelectFile => None,
            Self::SelectCompany => Some(Self::SelectFile),
            Self::Options => Some(Self::SelectCompany),
            Self::Confirm => Some(Self::Options),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreMode {
    /// Data is copied out and opened; the archive stays untouched.
    CopyToNewCompany,
    /// Only decode and show, never write anything.
    InspectOnly,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WizardError {
    NoFile,
    NoCompany,
    EmptyBackup,
    Unreadable(String),
}

impl std::fmt::Display for WizardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoFile => "choose a backup file first",
            Self::NoCompany => "choose a company from the backup",
            Self::EmptyBackup => "the backup contains no companies",
            Self::Unreadable(why) => return write!(f, "the backup cannot be read: {why}"),
        })
    }
}

impl std::error::Error for WizardError {}

#[derive(Debug, Clone)]
pub struct RestoreWizard {
    pub step: Step,
    pub path: String,
    companies: Vec<BackupCompany>,
    selected: Option<usize>,
    pub mode: RestoreMode,
    pub error: Option<String>,
    /// Cancel was answered and the wizard should close.
    pub closed: bool,
}

impl Default for RestoreWizard {
    fn default() -> Self {
        Self {
            step: Step::SelectFile,
            path: String::new(),
            companies: Vec::new(),
            selected: None,
            mode: RestoreMode::CopyToNewCompany,
            closed: false,
            error: None,
        }
    }
}

impl RestoreWizard {
    /// Records the chosen backup file and the companies the reader found.
    /// Everything is validated here so the UI only has to show the message.
    pub fn set_backup(&mut self, path: &str, companies: Vec<BackupCompany>) {
        self.path = path.to_string();
        self.selected = None;
        self.error = if companies.is_empty() {
            Some(WizardError::EmptyBackup.to_string())
        } else {
            None
        };
        self.companies = companies;
    }

    /// The step the wizard is showing.
    pub fn step(&self) -> Step {
        self.step
    }

    pub fn companies(&self) -> &[BackupCompany] {
        &self.companies
    }

    pub fn selected(&self) -> Option<&BackupCompany> {
        self.selected.and_then(|i| self.companies.get(i))
    }

    pub fn select(&mut self, index: usize) {
        if index < self.companies.len() {
            self.selected = Some(index);
            self.error = None;
        }
    }

    /// Advances one step, returning the error the reference would show instead
    /// of moving on with a missing choice.
    pub fn advance(&mut self) -> Result<Step, WizardError> {
        let problem = match self.step {
            Step::SelectFile if self.path.trim().is_empty() => Some(WizardError::NoFile),
            Step::SelectFile if self.companies.is_empty() => Some(WizardError::EmptyBackup),
            Step::SelectCompany if self.selected.is_none() => Some(WizardError::NoCompany),
            _ => None,
        };
        if let Some(e) = problem {
            self.error = Some(e.to_string());
            return Err(e);
        }
        if let Some(next) = self.step.next() {
            self.step = next;
            self.error = None;
        }
        Ok(self.step)
    }

    /// Whether Cancel must ask first. Only the Confirmation step was captured
    /// asking (p-566), so earlier steps close without a question.
    pub fn cancel_asks(&self) -> bool {
        matches!(self.step(), Step::Confirm)
    }

    /// Closes the wizard, as Cancel does once it has been answered.
    pub fn cancel(&mut self) {
        self.closed = true;
    }

    pub fn back(&mut self) {
        if let Some(prev) = self.step.back() {
            self.step = prev;
            self.error = None;
        }
    }

    /// Text for the confirmation step: what will be restored and from where.
    pub fn summary(&self) -> String {
        let company = self
            .selected()
            .map(|c| c.name.as_str())
            .unwrap_or("(no company selected)");
        let action = match self.mode {
            RestoreMode::CopyToNewCompany => "will be restored into a new company file",
            RestoreMode::InspectOnly => "will be opened read-only; nothing is written",
        };
        format!(
            "{company} {action}.\nBackup: {}\nThe backup file itself is never modified.",
            self.path
        )
    }
}

/// Reads a `.ptb` backup without touching it and returns what the reader
/// proved: one entry per company file and the tables it could page through.
pub fn read_backup(path: &std::path::Path) -> Result<Vec<BackupCompany>, WizardError> {
    let backup =
        figtree_ptb::Ptb::open(path).map_err(|e| WizardError::Unreadable(e.to_string()))?;
    let summary = backup.summary();
    let readable = summary.iter().filter(|t| t.records > 0).count();
    // The archive holds one company; its name lives in COMPANY.DAT, which the
    // decoder does not prove yet, so the file name stands in for it.
    let name = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Backup".to_string());
    Ok(vec![BackupCompany {
        name,
        period: format!("{} tables", summary.len()),
        tables: readable,
    }])
}

/// What a backup says, in the shape the compatibility harness compares.
///
/// This reads the backup as it stands: the chart, and every row whose account
/// and figure the decoder proves. It does not refuse on undecoded documents —
/// a reader comparing two programs wants to see the gap, not a silence — but it
/// never invents a figure: an account or an amount the file does not state is
/// simply absent from the totals.
pub fn backup_comparison(path: &std::path::Path) -> Result<serde_json::Value, WizardError> {
    use serde_json::json;
    let backup =
        figtree_ptb::Ptb::open(path).map_err(|e| WizardError::Unreadable(e.to_string()))?;
    let accounts = backup
        .accounts()
        .map_err(|e| WizardError::Unreadable(e.to_string()))?;
    let rows = backup
        .journal_rows()
        .map_err(|e| WizardError::Unreadable(e.to_string()))?;

    let mut totals: std::collections::BTreeMap<String, (i64, i64)> = Default::default();
    for row in &rows {
        let Some(account) = row.account.as_ref() else {
            continue;
        };
        let total = totals.entry(account.clone()).or_default();
        if row.credit {
            total.1 += row.cents;
        } else {
            total.0 += row.cents;
        }
    }

    let mut chart = Vec::with_capacity(accounts.len());
    for account in &accounts {
        let Some(kind) = figtree_core::account::AccountType::from_reference_number(account.kind)
        else {
            return Err(WizardError::Unreadable(format!(
                "account {} has an account type this build does not know ({})",
                account.number, account.kind
            )));
        };
        let (debit, credit) = totals.get(&account.number).copied().unwrap_or((0, 0));
        chart.push(json!({
            "number": account.number,
            "description": account.description,
            "type": kind.label(),
            "normal_balance": if kind.is_credit_balance() { "credit" } else { "debit" },
            "debit": amount(debit),
            "credit": amount(credit),
        }));
    }

    // One line per decoded row, grouped by the entry the row belongs to. A
    // document whose rows the decoder cannot read contributes nothing here,
    // and the totals above show that as a gap rather than a zero.
    let mut entries: Vec<serde_json::Value> = Vec::new();
    for journal in backup
        .journals()
        .map_err(|e| WizardError::Unreadable(e.to_string()))?
    {
        if journal.rows.is_empty() {
            continue;
        }
        let lines: Vec<serde_json::Value> = journal
            .rows
            .iter()
            .map(|row| {
                json!({
                    "account": row.account,
                    "description": row.description,
                    "debit": amount(if row.credit { 0 } else { row.cents }),
                    "credit": amount(if row.credit { row.cents } else { 0 }),
                })
            })
            .collect();
        entries.push(json!({
            "date": journal.date,
            "reference": journal.reference,
            "lines": lines,
        }));
    }

    let debit: i64 = rows.iter().filter(|r| !r.credit).map(|r| r.cents).sum();
    let credit: i64 = rows.iter().filter(|r| r.credit).map(|r| r.cents).sum();
    Ok(json!({
        "format": 1,
        "company": path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Backup".to_string()),
        "accounts": chart,
        "journals": entries,
        "journal_totals": { "debit": amount(debit), "credit": amount(credit) },
        "rows_without_account": rows.iter().filter(|r| r.account.is_none()).count(),
    }))
}

/// Cents as decimal text, never a float.
fn amount(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.abs();
    format!("{sign}{}.{:02}", cents / 100, cents % 100)
}

/// Build a company from a backup's chart.
///
/// The company is built in memory and only handed back once every account has
/// been written, so a refused backup leaves the caller with nothing to adopt -
/// no half company, no partially written chart.
pub fn company_from_backup(
    path: &std::path::Path,
    name: &str,
    periods: &figtree_core::period::PeriodSettings,
) -> Result<(figtree_store::CompanyDb, usize), WizardError> {
    let backup =
        figtree_ptb::Ptb::open(path).map_err(|e| WizardError::Unreadable(e.to_string()))?;
    let company = backup
        .read_company()
        .map_err(|e| WizardError::Unreadable(e.to_string()))?;
    let rows: Vec<(String, String, u16)> = company
        .accounts
        .iter()
        .map(|a| (a.number.clone(), a.description.clone(), a.kind))
        .collect();
    let mut db = figtree_store::CompanyDb::open_memory()
        .map_err(|e| WizardError::Unreadable(e.to_string()))?;
    db.create_company(name, periods, true, true)
        .map_err(|e| WizardError::Unreadable(e.to_string()))?;
    let written = db
        .import_chart(&rows)
        .map_err(|e| WizardError::Unreadable(e.to_string()))?;
    Ok((db, written))
}

#[cfg(test)]
mod tests {
    #[test]
    fn cancelling_on_the_confirmation_step_asks_first() {
        let mut wizard = super::RestoreWizard::default();
        wizard.set_backup(
            "C:\\backup.ptb",
            vec![super::BackupCompany {
                name: "SYNTHETIC PARITY FIXTURE".into(),
                period: "Dec 2026".into(),
                tables: 0,
            }],
        );
        wizard.select(0);
        assert!(
            !wizard.cancel_asks(),
            "the first step closes without a question"
        );
        for _ in 0..3 {
            wizard.advance().expect("step");
        }
        assert!(wizard.cancel_asks());
        assert_eq!(
            super::CANCEL_PROMPT,
            "Are you sure you want to cancel the Restore Wizard?"
        );
    }

    use super::*;

    fn companies() -> Vec<BackupCompany> {
        vec![
            BackupCompany {
                name: "Synthetic A".into(),
                period: "Period 12, 2026".into(),
                tables: 94,
            },
            BackupCompany {
                name: "Synthetic B".into(),
                period: "Period 3, 2025".into(),
                tables: 12,
            },
        ]
    }

    #[test]
    fn cannot_advance_without_a_file() {
        let mut w = RestoreWizard::default();
        assert_eq!(w.advance(), Err(WizardError::NoFile));
        assert_eq!(w.step, Step::SelectFile);
    }

    #[test]
    fn empty_backup_is_refused() {
        let mut w = RestoreWizard::default();
        w.set_backup("/tmp/empty.ptb", vec![]);
        assert_eq!(w.advance(), Err(WizardError::EmptyBackup));
        assert!(w.error.is_some());
    }

    #[test]
    fn cannot_advance_without_a_company() {
        let mut w = RestoreWizard::default();
        w.set_backup("/tmp/synthetic.ptb", companies());
        w.advance().unwrap();
        assert_eq!(w.step, Step::SelectCompany);
        assert_eq!(w.advance(), Err(WizardError::NoCompany));
        w.select(1);
        w.advance().unwrap();
        assert_eq!(w.step, Step::Options);
    }

    #[test]
    fn back_keeps_the_selected_company() {
        let mut w = RestoreWizard::default();
        w.set_backup("/tmp/synthetic.ptb", companies());
        w.advance().unwrap();
        w.select(0);
        w.advance().unwrap();
        w.back();
        assert_eq!(w.step, Step::SelectCompany);
        assert_eq!(w.selected().unwrap().name, "Synthetic A");
    }

    #[test]
    fn summary_names_the_company_and_promises_no_modification() {
        let mut w = RestoreWizard::default();
        w.set_backup("/tmp/synthetic.ptb", companies());
        w.advance().unwrap();
        w.select(0);
        let text = w.summary();
        assert!(text.contains("Synthetic A"));
        assert!(text.contains("/tmp/synthetic.ptb"));
        assert!(text.contains("never modified"));
    }

    #[test]
    fn inspect_only_says_read_only() {
        let mut w = RestoreWizard::default();
        w.set_backup("/tmp/synthetic.ptb", companies());
        w.mode = RestoreMode::InspectOnly;
        w.advance().unwrap();
        w.select(0);
        assert!(w.summary().contains("read-only"));
    }
}
