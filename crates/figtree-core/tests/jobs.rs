//! Job costing: phases, budgets, variance and profit.
use figtree_core::jobs::{job_costs, job_profit, Job, JobStatus};
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use uuid::Uuid;

fn entry(rows: Vec<JournalRow>) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: "12/01/26".into(),
        period: Period::new(2026, 12),
        reference: "J1".into(),
        description: "synthetic job".into(),
        reversing: false,
        rows,
        posted: true,
    }
}

fn row(account: &str, job: &str, description: &str, debit: i64, credit: i64) -> JournalRow {
    JournalRow {
        account: account.into(),
        description: description.into(),
        debit: Cents::from_cents(debit),
        credit: Cents::from_cents(credit),
        job: Some(job.into()),
    }
}

fn sample_job() -> Job {
    let mut job = Job::new("JOB-001", "Synthetic Fitout");
    job.add_phase("Phase A", Cents::from_cents(100_000));
    job.add_phase("Phase B", Cents::from_cents(50_000));
    job
}

fn phase_of(r: &JournalRow) -> Option<&str> {
    r.description.split('|').next()
}

#[test]
fn costs_accumulate_per_phase_and_show_variance() {
    let job = sample_job();
    let entries = vec![entry(vec![
        row("5100", "JOB-001", "Phase A|carpentry", 120_000, 0),
        row("5100", "JOB-001", "Phase B|painting", 20_000, 0),
        row("5100", "JOB-001", "Phase A|refund", 0, 5_000),
    ])];
    let cost = job_costs(&job, &entries, &["5100"], phase_of);
    assert_eq!(cost.phases[0].actual, Cents::from_cents(115_000));
    assert_eq!(cost.phases[0].variance, Cents::from_cents(15_000));
    assert_eq!(cost.phases[1].variance, Cents::from_cents(-30_000));
    assert_eq!(cost.total_actual, Cents::from_cents(135_000));
    assert_eq!(cost.total_budget, Cents::from_cents(150_000));
    assert_eq!(cost.variance, Cents::from_cents(-15_000));
    assert!(!cost.is_over_budget());
}

#[test]
fn rows_without_a_phase_land_in_a_single_extra_line() {
    let job = sample_job();
    let entries = vec![entry(vec![row(
        "5100",
        "JOB-001",
        "no phase here",
        7_500,
        0,
    )])];
    let cost = job_costs(&job, &entries, &["5100"], |_| None);
    let last = cost.phases.last().unwrap();
    assert_eq!(last.phase, "(no phase)");
    assert_eq!(last.actual, Cents::from_cents(7_500));
}

#[test]
fn rows_for_other_jobs_and_non_cost_accounts_are_ignored() {
    let job = sample_job();
    let entries = vec![entry(vec![
        row("5100", "JOB-002", "Phase A|x", 99_000, 0),
        row("1000", "JOB-001", "Phase A|cash", 50_000, 0),
    ])];
    let cost = job_costs(&job, &entries, &["5100"], phase_of);
    assert_eq!(cost.total_actual, Cents::ZERO);
}

#[test]
fn job_can_be_tagged_by_code_or_id() {
    let job = sample_job();
    let entries = vec![entry(vec![row(
        "5100",
        &job.id.to_string(),
        "Phase A|labour",
        1_000,
        0,
    )])];
    let cost = job_costs(&job, &entries, &["5100"], phase_of);
    assert_eq!(cost.phases[0].actual, Cents::from_cents(1_000));
}

#[test]
fn profit_is_revenue_minus_cost() {
    let job = sample_job();
    let entries = vec![entry(vec![
        row("4000", "JOB-001", "Phase A|billing", 0, 200_000),
        row("5100", "JOB-001", "Phase A|materials", 80_000, 0),
    ])];
    let (revenue, cost, profit) = job_profit(&job, &entries, &["5100"], &["4000"]);
    assert_eq!(revenue, Cents::from_cents(200_000));
    assert_eq!(cost, Cents::from_cents(80_000));
    assert_eq!(profit, Cents::from_cents(120_000));
}

#[test]
fn a_closed_job_keeps_its_status_and_budget() {
    let mut job = sample_job();
    job.status = JobStatus::Closed;
    assert_eq!(job.budget(), Cents::from_cents(150_000));
    assert_eq!(job.status, JobStatus::Closed);
}
