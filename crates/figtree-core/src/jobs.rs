//! Job costing: jobs carry phases and cost codes, and the posted journals
//! tagged with a job id accumulate against them.
use crate::journal::{JournalEntry, JournalRow};
use crate::money::Cents;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobStatus {
    Open,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase {
    pub name: String,
    /// Budget for this phase; zero means "no budget set".
    pub budget: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub id: Uuid,
    /// The id the reference prints on reports, e.g. `JOB-001`.
    pub code: String,
    pub name: String,
    pub status: JobStatus,
    pub phases: Vec<Phase>,
}

impl Job {
    pub fn new(code: &str, name: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            code: code.to_string(),
            name: name.to_string(),
            status: JobStatus::Open,
            phases: Vec::new(),
        }
    }

    pub fn add_phase(&mut self, name: &str, budget: Cents) {
        self.phases.push(Phase {
            name: name.to_string(),
            budget,
        });
    }

    pub fn budget(&self) -> Cents {
        self.phases
            .iter()
            .fold(Cents::ZERO, |acc, p| acc + p.budget)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseCost {
    pub phase: String,
    pub budget: Cents,
    pub actual: Cents,
    /// Positive means over budget.
    pub variance: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobCost {
    pub job: String,
    pub phases: Vec<PhaseCost>,
    pub total_budget: Cents,
    pub total_actual: Cents,
    pub variance: Cents,
}

impl JobCost {
    pub fn is_over_budget(&self) -> bool {
        self.variance > Cents::ZERO
    }
}

/// Cost of one journal row for job costing: a debit to an expense or cost of
/// sales account is a cost; a credit reduces it.
pub fn row_cost(row: &JournalRow, cost_accounts: &[&str]) -> Cents {
    if !cost_accounts.contains(&row.account.as_str()) {
        return Cents::ZERO;
    }
    row.debit - row.credit
}

/// Accumulates every journal row tagged with the job (the reference stores the
/// job on the row; this app accepts its id or its printed code). The phase is
/// whatever `phase_of` returns for a row, because the stored row has no phase
/// column of its own — a description convention is the caller's choice.
pub fn job_costs(
    job: &Job,
    entries: &[JournalEntry],
    cost_accounts: &[&str],
    phase_of: impl Fn(&JournalRow) -> Option<&str>,
) -> JobCost {
    let mut actual = vec![Cents::ZERO; job.phases.len()];
    let mut unphased = Cents::ZERO;
    for entry in entries.iter().filter(|e| e.posted) {
        for row in entry.rows.iter() {
            if row.job.as_deref() != Some(job.id.to_string().as_str())
                && row.job.as_deref() != Some(job.code.as_str())
            {
                continue;
            }
            let cost = row_cost(row, cost_accounts);
            if cost == Cents::ZERO {
                continue;
            }
            match phase_of(row).and_then(|p| job.phases.iter().position(|ph| ph.name == p)) {
                Some(i) => actual[i] += cost,
                None => unphased += cost,
            }
        }
    }
    let mut phases: Vec<PhaseCost> = job
        .phases
        .iter()
        .zip(actual.iter())
        .map(|(p, a)| PhaseCost {
            phase: p.name.clone(),
            budget: p.budget,
            actual: *a,
            variance: *a - p.budget,
        })
        .collect();
    if unphased != Cents::ZERO {
        phases.push(PhaseCost {
            phase: "(no phase)".to_string(),
            budget: Cents::ZERO,
            actual: unphased,
            variance: unphased,
        });
    }
    let total_budget = job.budget();
    let total_actual = phases.iter().fold(Cents::ZERO, |acc, p| acc + p.actual);
    JobCost {
        job: job.code.clone(),
        phases,
        total_budget,
        total_actual,
        variance: total_actual - total_budget,
    }
}

/// Profit on a job: billed revenue minus accumulated cost.
pub fn job_profit(
    job: &Job,
    entries: &[JournalEntry],
    cost_accounts: &[&str],
    revenue_accounts: &[&str],
) -> (Cents, Cents, Cents) {
    let mut revenue = Cents::ZERO;
    let mut cost = Cents::ZERO;
    for entry in entries.iter().filter(|e| e.posted) {
        for row in entry.rows.iter() {
            let tagged = row.job.as_deref() == Some(job.id.to_string().as_str())
                || row.job.as_deref() == Some(job.code.as_str());
            if !tagged {
                continue;
            }
            if revenue_accounts.contains(&row.account.as_str()) {
                revenue += row.credit - row.debit;
            }
            if cost_accounts.contains(&row.account.as_str()) {
                cost += row.debit - row.credit;
            }
        }
    }
    (revenue, cost, revenue - cost)
}
