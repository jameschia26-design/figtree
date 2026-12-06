//! Payroll journal: wages, statutory payables and the net pay clearing account.
use figtree_core::money::Cents;
use figtree_core::period::Period;
use figtree_payroll::journal::{
    net_pay_journal, payroll_journal, statutory_payment_journal, PayRun, PayrollAccounts,
    PayrollPostError,
};

fn accounts() -> PayrollAccounts {
    PayrollAccounts {
        wages_expense: "6100".into(),
        employer_cpf_expense: "6110".into(),
        sdl_expense: "6120".into(),
        cpf_payable: "2300".into(),
        sdl_payable: "2310".into(),
        shg_payable: "2320".into(),
        other_deductions_payable: "2330".into(),
        net_pay: "2350".into(),
    }
}

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

fn period() -> Period {
    Period::new(2026, 12)
}

fn run() -> PayRun {
    PayRun {
        gross: cents(300_000),
        employee_cpf: cents(60_000),
        employer_cpf: cents(51_000),
        sdl: cents(1_125),
        employee_shg: cents(500),
        employer_shg: cents(500),
        other_deductions: cents(2_000),
    }
}

#[test]
fn the_pay_run_entry_balances_and_uses_the_right_side() {
    let entry = payroll_journal(&accounts(), "12/31/26", period(), "PR-1", &run()).unwrap();
    let (debit, credit) = entry.totals();
    assert_eq!(debit, credit);
    // Debits: wages 3000, employer CPF 510, SDL 11.25, employer SHG 5.00.
    assert_eq!(debit, cents(300_000 + 51_000 + 1_125 + 500));
    // Credits: CPF 1110, SDL 11.25, SHG 10.00, deductions 20.00, net 2375.00.
    let credit_rows: i64 = entry
        .rows
        .iter()
        .filter(|r| r.credit > Cents::ZERO)
        .map(|r| r.credit.cents())
        .sum();
    assert_eq!(credit_rows, credit.cents());
    assert_eq!(run().net_pay(), cents(300_000 - 60_000 - 500 - 2_000));
    assert_eq!(run().total_cost(), cents(300_000 + 51_000 + 500 + 1_125));
}

#[test]
fn a_zero_allowance_run_has_no_shg_rows() {
    let mut r = run();
    r.employee_shg = Cents::ZERO;
    r.employer_shg = Cents::ZERO;
    let entry = payroll_journal(&accounts(), "12/31/26", period(), "PR-2", &r).unwrap();
    assert!(entry.rows.iter().all(|row| row.account != "2320"));
}

#[test]
fn a_negative_net_is_refused() {
    let mut r = run();
    r.other_deductions = cents(400_000);
    assert_eq!(
        payroll_journal(&accounts(), "12/31/26", period(), "PR-3", &r),
        Err(PayrollPostError::NegativeNet(cents(-160_500)))
    );
}

#[test]
fn net_pay_and_statutory_payments_move_the_clearing_accounts() {
    let net = net_pay_journal(
        &accounts(),
        "1110",
        "01/05/27",
        Period::new(2027, 1),
        "PAY-1",
        cents(237_500),
    )
    .unwrap();
    assert!(net
        .rows
        .iter()
        .any(|r| r.account == "2350" && r.debit.cents() == 237_500));
    assert!(net
        .rows
        .iter()
        .any(|r| r.account == "1110" && r.credit.cents() == 237_500));

    let stat = statutory_payment_journal(
        &accounts(),
        "1110",
        "01/14/27",
        Period::new(2027, 1),
        "CPF-1",
        cents(111_000),
        cents(1_125),
    )
    .unwrap();
    assert!(stat
        .rows
        .iter()
        .any(|r| r.account == "2300" && r.debit.cents() == 111_000));
    assert!(stat
        .rows
        .iter()
        .any(|r| r.account == "2310" && r.debit.cents() == 1_125));
}

#[test]
fn an_empty_statutory_payment_is_refused() {
    assert!(statutory_payment_journal(
        &accounts(),
        "1110",
        "01/14/27",
        Period::new(2027, 1),
        "CPF-0",
        Cents::ZERO,
        Cents::ZERO
    )
    .is_err());
}
