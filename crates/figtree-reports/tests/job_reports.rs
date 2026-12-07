//! Job reports, from captures p-507 to p-518.
use figtree_core::money::Cents;
use figtree_reports::job::{
    cost_code_list, job_costs_by_type, job_ledger, job_list, job_master_file, job_profitability,
    job_register, phase_list, unbilled_job_expense, CostCodeRow, JobRow, LedgerRow, PhaseRow,
    ProfitRow, RegisterRow, TypeRow, UnbilledRow,
};

fn job() -> JobRow {
    JobRow {
        code: "JOB-001".into(),
        description: "Synthetic job".into(),
        supervisor: "SYN-S1".into(),
        for_customer: "SYN-C1".into(),
        job_type: "Contract".into(),
        starting: "12/1/2026".into(),
        ending: "12/31/2026".into(),
        active: true,
        po_number: "PO-1".into(),
        percent_complete: "40.00".into(),
        ..Default::default()
    }
}

#[test]
fn the_job_list_prints_the_captured_columns() {
    let text = job_list("SYNTHETIC PARITY FIXTURE", &[job()])
        .render_text()
        .lines
        .join("\n");
    for title in [
        "Job List",
        "Job ID",
        "Job Description",
        "Starting",
        "Ending",
        "For Customer",
        "PO Number",
        "% Complete",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

#[test]
fn the_master_file_list_prints_every_stored_field() {
    let text = job_master_file("SYNTHETIC PARITY FIXTURE", &[job()])
        .render_text()
        .lines
        .join("\n");
    for title in [
        "Job Master File List",
        "Address Line 1",
        "Site Phone #",
        "Active?",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("JOB-001"), "{text}");
}

#[test]
fn the_phase_and_cost_code_lists_print_their_columns() {
    let phases = phase_list(
        "C",
        &[PhaseRow {
            id: "PH-1".into(),
            description: "Framing".into(),
            cost_type: "Labor".into(),
            cost_codes: "No".into(),
            active: true,
        }],
    );
    let text = phases.render_text().lines.join("\n");
    for title in ["Phase List", "Cost Type", "Cost Codes", "Active?"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    let codes = cost_code_list(
        "C",
        &[CostCodeRow {
            id: "CC-1".into(),
            description: "Synthetic code".into(),
            cost_type: "Materials".into(),
            active: true,
        }],
    );
    let text = codes.render_text().lines.join("\n");
    for title in ["Cost Code List", "Cost Type", "Active?"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

#[test]
fn the_job_ledger_prints_one_line_per_posted_row_and_the_totals() {
    let report = job_ledger(
        "C",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[LedgerRow {
            job: "JOB-001".into(),
            phase: String::new(),
            cost_code: String::new(),
            account: "5000".into(),
            date: "12/7/2026".into(),
            description: "Synthetic cost".into(),
            journal: "General Journal".into(),
            reference: "GJ-1".into(),
            debit: Cents::from_cents(10_000),
            credit: Cents::ZERO,
            net: Cents::from_cents(10_000),
        }],
    );
    let text = report.render_text().lines.join("\n");
    for title in ["Job Ledger Report", "GL Acct ID", "Net Dr/(Cr)", "100.00"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

#[test]
fn the_register_and_profitability_reports_print_their_columns() {
    let register = job_register(
        "C",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[RegisterRow {
            job: "JOB-001".into(),
            description: "Synthetic job".into(),
            for_customer: "SYN-C1".into(),
            phase: String::new(),
            cost_code: String::new(),
            account: String::new(),
            progress: "40.00".into(),
            amount: Cents::from_cents(10_000),
        }],
    );
    let text = register.render_text().lines.join("\n");
    for title in ["Job Register", "Progress Status", "Totals"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    let profit = job_profitability(
        "C",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[ProfitRow {
            job: "JOB-001".into(),
            phase: String::new(),
            cost_code: String::new(),
            account: String::new(),
            revenue: Cents::from_cents(20_000),
            expense: Cents::from_cents(10_000),
        }],
    );
    let text = profit.render_text().lines.join("\n");
    for title in [
        "Job Profitability Report",
        "Actual Rev.",
        "Profit %",
        "100.00",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}

#[test]
fn the_costs_by_type_and_unbilled_reports_print_their_columns() {
    let costs = job_costs_by_type(
        "C",
        "As of Dec 31, 2026",
        &[TypeRow {
            job: "JOB-001".into(),
            cost_type: "Labor".into(),
            est_units: "0".into(),
            act_units: "0".into(),
            est_expense: Cents::ZERO,
            act_expense: Cents::from_cents(10_000),
        }],
    );
    let text = costs.render_text().lines.join("\n");
    for title in ["Job Costs by Type", "Diff. Expenses", "100.00"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    let unbilled = unbilled_job_expense(
        "C",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[UnbilledRow {
            job: "JOB-001".into(),
            for_customer: "SYN-C1".into(),
            account: "5000".into(),
            phase: String::new(),
            cost_code: String::new(),
            journal: "General Journal".into(),
            reference: "GJ-1".into(),
            date: "12/7/2026".into(),
            description: "Synthetic cost".into(),
            activity: String::new(),
        }],
    );
    let text = unbilled.render_text().lines.join("\n");
    for title in ["Unbilled Job Expense", "Activity", "JOB-001"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}
