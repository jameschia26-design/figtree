//! A whole pay period: every active employee gets a payslip and the run posts
//! one journal that balances.
use figtree_app::payroll_run;
use figtree_core::account::{AccountType, Chart};
use figtree_core::money::Cents;
use figtree_core::period::Period;
use figtree_store::payroll::Employee;
use figtree_store::CompanyDb;

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

fn company() -> CompanyDb {
    let mut db = CompanyDb::open_memory().unwrap();
    db.create_company(
        "SYNTHETIC PARITY FIXTURE",
        &figtree_core::period::PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    for (number, description, kind) in [
        ("1010", "Cash on Hand", AccountType::Cash),
        ("1020", "Checking Account", AccountType::Cash),
        (
            "1100",
            "Accounts Receivable",
            AccountType::AccountsReceivable,
        ),
        ("1200", "Inventory", AccountType::Inventory),
        ("2000", "Accounts Payable", AccountType::AccountsPayable),
        (
            "2310",
            "Sales Tax Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "2320",
            "Deductions Payable",
            AccountType::OtherCurrentLiabilities,
        ),
        (
            "3910",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("4000", "Professional Fees", AccountType::Income),
        ("5000", "Cost of Sales", AccountType::CostOfSales),
        ("6000", "Wage Expense", AccountType::Expenses),
    ] {
        db.add_account(&Chart::new_account(number, description, kind))
            .unwrap();
    }
    db
}

fn employee(code: &str, wage: i64) -> Employee {
    Employee {
        id: uuid::Uuid::new_v4(),
        code: code.into(),
        name: format!("Synthetic Employee {code}"),
        birth_year: 1990,
        residency: "SC".into(),
        base_wage: cents(wage),
        active: true,
        race: String::new(),
        religion: String::new(),
        shg_override: "Auto".into(),
    }
}

#[test]
fn two_employees_get_a_payslip_and_a_balanced_journal_each() {
    let mut db = company();
    let employees = vec![employee("E001", 300_000), employee("E002", 250_000)];
    for e in &employees {
        db.save_employee(e).unwrap();
    }
    let accounts = payroll_run::payroll_accounts(&db.chart().unwrap());
    let run = payroll_run::run_period(
        &mut db,
        &employees,
        &accounts,
        "12/31/26",
        Period::new(2026, 12),
        "PR-2026-12",
    )
    .expect("pay run");

    assert_eq!(run.payslips.len(), 2);
    assert_eq!(run.gross, cents(550_000));
    assert_eq!(run.employee_cpf, cents(60_000 + 50_000));
    assert_eq!(run.employer_cpf, cents(51_000 + 42_500));
    assert_eq!(run.sdl, cents(750 + 625));
    assert_eq!(
        run.net_pay,
        cents(550_000 - 110_000 - run.employee_shg.cents())
    );

    assert_eq!(run.journals.len(), 2, "one journal per employee");
    let mut debit = figtree_core::money::Cents::ZERO;
    let mut credit = figtree_core::money::Cents::ZERO;
    for journal in &run.journals {
        let (d, c) = journal.totals();
        debit += d;
        credit += c;
    }
    assert_eq!(debit, credit, "the payroll journals balance");
    assert_eq!(debit, run.employer_cost());

    let stored = db.payslips("12/31/26").unwrap();
    assert_eq!(stored.len(), 2);
    let ids: Vec<_> = run.journals.iter().map(|journal| journal.id).collect();
    assert!(stored
        .iter()
        .all(|s| s.journal_id.is_some_and(|id| ids.contains(&id))));
    let total = db.payroll_run_total("12/31/26").unwrap();
    assert_eq!(total.employees, 2);
    assert_eq!(total.gross, run.gross);
}

#[test]
fn self_help_group_routing_comes_from_the_employee_record() {
    let mut db = company();
    let mut chinese = employee("E101", 480_000);
    chinese.race = "Chinese".into();
    let mut muslim = employee("E102", 200_000);
    muslim.religion = "Muslim".into();
    muslim.residency = "EP".into();
    let mut opted_out = employee("E103", 480_000);
    opted_out.race = "Chinese".into();
    opted_out.shg_override = "None".into();
    let employees = vec![chinese, muslim, opted_out];
    for e in &employees {
        db.save_employee(e).unwrap();
    }
    let accounts = payroll_run::payroll_accounts(&db.chart().unwrap());
    let run = payroll_run::run_period(
        &mut db,
        &employees,
        &accounts,
        "12/31/26",
        Period::new(2026, 12),
        "PR-2026-12",
    )
    .expect("pay run");
    let of = |code: &str| {
        let id = employees
            .iter()
            .find(|employee| employee.code == code)
            .expect("employee")
            .id;
        run.payslips
            .iter()
            .find(|slip| slip.employee_id == id)
            .expect("slip")
            .employee_shg
    };
    assert_eq!(of("E101"), cents(150), "Chinese citizen, CDAC band <= 5000");
    assert_eq!(
        of("E102"),
        cents(450),
        "Muslim EP holder, MBMF band <= 2000"
    );
    assert_eq!(of("E103"), cents(0), "the override beats the race");
}

#[test]
fn an_inactive_employee_is_left_out_and_an_empty_run_is_refused() {
    let mut db = company();
    let mut gone = employee("E009", 400_000);
    gone.active = false;
    db.save_employee(&gone).unwrap();
    let current = employee("E010", 200_000);
    db.save_employee(&current).unwrap();
    let accounts = payroll_run::payroll_accounts(&db.chart().unwrap());
    let refused = payroll_run::run_period(
        &mut db,
        &[gone.clone()],
        &accounts,
        "12/31/26",
        Period::new(2026, 12),
        "PR-1",
    );
    assert!(refused.is_err(), "no active employees means no run");
    let run = payroll_run::run_period(
        &mut db,
        &[gone, current],
        &accounts,
        "12/31/26",
        Period::new(2026, 12),
        "PR-2",
    )
    .unwrap();
    assert_eq!(run.payslips.len(), 1);
    assert_eq!(run.gross, cents(200_000));
}

#[test]
fn the_register_lists_every_payslip_and_totals_them() {
    let mut db = company();
    let employees = vec![employee("E001", 300_000), employee("E002", 250_000)];
    for e in &employees {
        db.save_employee(e).unwrap();
    }
    let accounts = payroll_run::payroll_accounts(&db.chart().unwrap());
    let run = payroll_run::run_period(
        &mut db,
        &employees,
        &accounts,
        "12/31/26",
        Period::new(2026, 12),
        "PR-2026-12",
    )
    .unwrap();
    let rows: Vec<figtree_reports::RegisterRow> = employees
        .iter()
        .zip(run.payslips.iter())
        .map(|(e, slip)| figtree_reports::RegisterRow {
            code: e.code.clone(),
            name: e.name.clone(),
            gross: slip.gross,
            employee_cpf: slip.employee_cpf,
            employer_cpf: slip.employer_cpf,
            sdl: slip.sdl,
            other_deductions: slip.employee_shg,
            net_pay: slip.net_pay,
        })
        .collect();
    let report = figtree_reports::payroll_register("SYNTHETIC PARITY FIXTURE", "12/31/26", &rows);
    let page = report.render_text();
    let text = page.lines.join("\n");
    assert!(text.contains("Payroll Register"));
    assert!(text.contains("E001") && text.contains("E002"));
    assert!(text.contains("5,500.00"), "gross total\n{text}");
    let total_line = page
        .lines
        .iter()
        .rev()
        .find(|l| l.contains("Total"))
        .expect("total line");
    assert!(total_line.contains("1,100.00"), "{total_line}");
}

#[test]
fn payroll_entry_asks_for_the_cash_account_before_it_opens() {
    let mut shell = figtree_app::Shell::synthetic();
    shell.open_payroll_setup_for_test();
    shell.set_payroll_uen_for_test("202612345K");
    shell.save_payroll_for_test();
    let item = figtree_app::MenuItem {
        text: "Payroll Entry...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    assert!(shell.open_menu_item(&item));
    if shell.notice_for_test().is_some() {
        shell.press_notice_ok_for_test();
    }
    assert_eq!(
        shell.window_titles(),
        vec!["Select a Cash Account".to_string()]
    );
    shell.choose_cash_account_for_test("1010");
    assert_eq!(
        shell.window_titles(),
        vec![figtree_app::payroll_run::TITLE.to_string()]
    );
}

#[test]
fn the_pay_employees_window_pays_the_ticked_employees() {
    let mut shell = figtree_app::Shell::synthetic();
    let item = figtree_app::MenuItem {
        text: "Pay Employees...".into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    };
    // Payroll refuses to open until the setup wizard has been saved, as the
    // reference does, so the wizard is completed first here.
    shell.open_payroll_setup_for_test();
    shell.set_payroll_uen_for_test("202612345K");
    shell.save_payroll_for_test();
    assert!(shell.open_menu_item(&item));
    // The tax service prompt comes first (capture p-402); OK opens the window.
    if shell.notice_for_test().is_some() {
        shell.press_notice_ok_for_test();
    }
    if shell
        .window_titles()
        .iter()
        .any(|t| t == "Select a Cash Account")
    {
        shell.choose_cash_account_for_test("1010");
    }
    assert_eq!(
        shell.window_titles(),
        vec![figtree_app::payroll_run::TITLE.to_string()]
    );
    shell.set_pay_run_date_for_test("12/31/26");
    let message = shell.run_payroll_for_test();
    assert!(message.contains("Paid"), "message reads {message:?}");
    assert_eq!(shell.payslips_for_test("12/31/26"), 2);
    let totals = shell.pay_run_totals_for_test();
    assert!(totals > 0, "the run moved money");
}
