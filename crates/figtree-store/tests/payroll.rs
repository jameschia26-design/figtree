//! Payroll persistence: employees, payslips and the run totals.
use figtree_core::money::Cents;
use figtree_store::payroll::{Employee, Payslip};
use figtree_store::CompanyDb;
use uuid::Uuid;

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

fn employee(code: &str) -> Employee {
    Employee {
        id: Uuid::new_v4(),
        code: code.into(),
        name: format!("Synthetic {code}"),
        birth_year: 1990,
        residency: "SC".into(),
        base_wage: cents(300_000),
        active: true,
        race: String::new(),
        religion: String::new(),
        shg_override: "Auto".into(),
    }
}

fn slip(employee_id: Uuid, gross: i64, net: i64) -> Payslip {
    Payslip {
        id: Uuid::new_v4(),
        employee_id,
        run_date: "12/31/26".into(),
        gross: cents(gross),
        employee_cpf: cents(gross / 5),
        employer_cpf: cents(gross * 17 / 100),
        sdl: cents(1_125),
        employee_shg: cents(500),
        employer_shg: cents(500),
        other_deductions: cents(2_000),
        net_pay: cents(net),
        journal_id: None,
    }
}

#[test]
fn employees_round_trip_in_code_order() {
    let mut db = CompanyDb::open_memory().unwrap();
    db.save_employee(&employee("E002")).unwrap();
    db.save_employee(&employee("E001")).unwrap();
    let list = db.employees().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].code, "E001");
    assert_eq!(list[0].base_wage, cents(300_000));
    assert_eq!(list[0].residency, "SC");
    assert!(list[0].active);
}

#[test]
fn payslips_round_trip_and_total_for_the_register() {
    let mut db = CompanyDb::open_memory().unwrap();
    let a = employee("E001");
    let b = employee("E002");
    db.save_employee(&a).unwrap();
    db.save_employee(&b).unwrap();
    db.save_payslip(&slip(a.id, 300_000, 237_500)).unwrap();
    db.save_payslip(&slip(b.id, 200_000, 157_500)).unwrap();

    let slips = db.payslips("12/31/26").unwrap();
    assert_eq!(slips.len(), 2);
    let total = db.payroll_run_total("12/31/26").unwrap();
    assert_eq!(total.employees, 2);
    assert_eq!(total.gross, cents(500_000));
    assert_eq!(total.employee_cpf, cents(100_000));
    assert_eq!(total.employer_cpf, cents(85_000));
    assert_eq!(total.sdl, cents(2_250));
    assert_eq!(total.net_pay, cents(395_000));
    assert_eq!(total.cost(), cents(500_000 + 85_000 + 1_000 + 2_250));
}

#[test]
fn an_empty_run_totals_to_zero() {
    let db = CompanyDb::open_memory().unwrap();
    let total = db.payroll_run_total("01/31/27").unwrap();
    assert_eq!(total.employees, 0);
    assert_eq!(total.gross, Cents::ZERO);
    assert_eq!(total.net_pay, Cents::ZERO);
}

#[test]
fn saving_a_payslip_twice_updates_it_in_place() {
    let mut db = CompanyDb::open_memory().unwrap();
    let e = employee("E001");
    db.save_employee(&e).unwrap();
    let mut s = slip(e.id, 300_000, 237_500);
    db.save_payslip(&s).unwrap();
    s.other_deductions = cents(3_000);
    s.net_pay = cents(236_500);
    db.save_payslip(&s).unwrap();
    let slips = db.payslips("12/31/26").unwrap();
    assert_eq!(slips.len(), 1);
    assert_eq!(slips[0].net_pay, cents(236_500));
}

#[test]
fn a_v1_file_migrates_to_the_payroll_schema() {
    use figtree_core::period::{Period, PeriodSettings};
    use figtree_store::MIGRATIONS;
    // Build the file with only the first migrations, as an old release wrote it.
    let dir = std::env::temp_dir().join(format!("figtree-v1-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("company.figtree");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )
        .unwrap();
        for sql in MIGRATIONS.iter().take(1) {
            conn.execute_batch(sql).unwrap();
        }
        conn.execute(
            "INSERT INTO meta(key,value) VALUES('schema_version','1')",
            [],
        )
        .unwrap();
    }
    let mut db = CompanyDb::open(&path).unwrap();
    db.create_company(
        "Synthetic Migrated",
        &PeriodSettings::new(1, Period::new(2026, 12)),
        true,
        true,
    )
    .unwrap();
    db.save_employee(&employee("E001")).unwrap();
    assert_eq!(db.employees().unwrap().len(), 1);
    std::fs::remove_dir_all(&dir).ok();
}
