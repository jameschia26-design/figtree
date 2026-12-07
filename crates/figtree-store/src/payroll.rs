//! Payroll persistence: employees and the payslips of each pay run.
//!
//! The statutory figures are computed by `figtree-payroll`; this module only
//! stores what a run produced and totals it for the register.
use crate::subledger::change;
use crate::{audit, CompanyDb, StoreError};
use figtree_core::money::Cents;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Employee {
    pub id: Uuid,
    /// Employee id printed on the payslip, e.g. `E001`.
    pub code: String,
    pub name: String,
    /// Used for the CPF age band; the reference ignores the birthday itself.
    pub birth_year: i32,
    /// `SC`, `PR1`, `PR2` or `PR3`.
    pub residency: String,
    pub base_wage: Cents,
    pub active: bool,
    /// `Chinese`, `Malay`, `Indian`, `Eurasian` or blank.
    pub race: String,
    /// `Muslim` or blank; religion outranks race for SHG.
    pub religion: String,
    /// `Auto`, `None`, `CDAC`, `SINDA`, `ECF` or `MBMF`.
    pub shg_override: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payslip {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub run_date: String,
    pub gross: Cents,
    pub employee_cpf: Cents,
    pub employer_cpf: Cents,
    pub sdl: Cents,
    pub employee_shg: Cents,
    pub employer_shg: Cents,
    pub other_deductions: Cents,
    pub net_pay: Cents,
    pub journal_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PayrollRunTotal {
    pub employees: usize,
    pub gross: Cents,
    pub employee_cpf: Cents,
    pub employer_cpf: Cents,
    pub sdl: Cents,
    pub employee_shg: Cents,
    pub employer_shg: Cents,
    pub other_deductions: Cents,
    pub net_pay: Cents,
}

impl PayrollRunTotal {
    pub fn cost(&self) -> Cents {
        self.gross + self.employer_cpf + self.employer_shg + self.sdl
    }
}

impl CompanyDb {
    pub fn save_employee(&mut self, employee: &Employee) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO employee(id,code,name,birth_year,residency,base_wage,active,
                                  race,religion,shg_override)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
             ON CONFLICT(id) DO UPDATE SET
               code=excluded.code, name=excluded.name, birth_year=excluded.birth_year,
               residency=excluded.residency, base_wage=excluded.base_wage,
               active=excluded.active, race=excluded.race, religion=excluded.religion,
               shg_override=excluded.shg_override",
            params![
                employee.id.to_string(),
                employee.code,
                employee.name,
                employee.birth_year,
                employee.residency,
                employee.base_wage.cents(),
                employee.active as i64,
                employee.race,
                employee.religion,
                employee.shg_override
            ],
        )?;
        audit(&tx, "save", "employee", &employee.code)?;
        change(&tx, "employee", &employee.id.to_string())?;
        tx.commit()?;
        Ok(())
    }

    pub fn employees(&self) -> Result<Vec<Employee>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id,code,name,birth_year,residency,base_wage,active,race,religion,
                    shg_override FROM employee ORDER BY code",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Employee {
                id: Uuid::parse_str(&r.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                code: r.get(1)?,
                name: r.get(2)?,
                birth_year: r.get(3)?,
                residency: r.get(4)?,
                base_wage: Cents::from_cents(r.get(5)?),
                active: r.get::<_, i64>(6)? != 0,
                race: r.get(7)?,
                religion: r.get(8)?,
                shg_override: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn save_payslip(&mut self, slip: &Payslip) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO payslip(id,employee_id,run_date,gross,employee_cpf,employer_cpf,sdl,
                                 employee_shg,employer_shg,other_deductions,net_pay,journal_id)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
             ON CONFLICT(id) DO UPDATE SET
               run_date=excluded.run_date, gross=excluded.gross,
               employee_cpf=excluded.employee_cpf, employer_cpf=excluded.employer_cpf,
               sdl=excluded.sdl, employee_shg=excluded.employee_shg,
               employer_shg=excluded.employer_shg, other_deductions=excluded.other_deductions,
               net_pay=excluded.net_pay, journal_id=excluded.journal_id",
            params![
                slip.id.to_string(),
                slip.employee_id.to_string(),
                slip.run_date,
                slip.gross.cents(),
                slip.employee_cpf.cents(),
                slip.employer_cpf.cents(),
                slip.sdl.cents(),
                slip.employee_shg.cents(),
                slip.employer_shg.cents(),
                slip.other_deductions.cents(),
                slip.net_pay.cents(),
                slip.journal_id.map(|j| j.to_string())
            ],
        )?;
        audit(&tx, "save", "payslip", &slip.id.to_string())?;
        change(&tx, "payslip", &slip.id.to_string())?;
        tx.commit()?;
        Ok(())
    }

    /// Every payslip, newest run first, for the payroll journal.
    pub fn all_payslips(&self) -> Result<Vec<Payslip>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id,employee_id,run_date,gross,employee_cpf,employer_cpf,sdl,
                    employee_shg,employer_shg,other_deductions,net_pay,journal_id
             FROM payslip ORDER BY run_date, employee_id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Payslip {
                id: Uuid::parse_str(&r.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                employee_id: Uuid::parse_str(&r.get::<_, String>(1)?)
                    .unwrap_or_else(|_| Uuid::nil()),
                run_date: r.get(2)?,
                gross: Cents::from_cents(r.get(3)?),
                employee_cpf: Cents::from_cents(r.get(4)?),
                employer_cpf: Cents::from_cents(r.get(5)?),
                sdl: Cents::from_cents(r.get(6)?),
                employee_shg: Cents::from_cents(r.get(7)?),
                employer_shg: Cents::from_cents(r.get(8)?),
                other_deductions: Cents::from_cents(r.get(9)?),
                net_pay: Cents::from_cents(r.get(10)?),
                journal_id: r
                    .get::<_, Option<String>>(11)?
                    .and_then(|id| Uuid::parse_str(&id).ok()),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn payslips(&self, run_date: &str) -> Result<Vec<Payslip>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id,employee_id,run_date,gross,employee_cpf,employer_cpf,sdl,
                    employee_shg,employer_shg,other_deductions,net_pay,journal_id
             FROM payslip WHERE run_date=?1 ORDER BY employee_id",
        )?;
        let rows = stmt.query_map(params![run_date], |r| {
            Ok(Payslip {
                id: Uuid::parse_str(&r.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                employee_id: Uuid::parse_str(&r.get::<_, String>(1)?)
                    .unwrap_or_else(|_| Uuid::nil()),
                run_date: r.get(2)?,
                gross: Cents::from_cents(r.get(3)?),
                employee_cpf: Cents::from_cents(r.get(4)?),
                employer_cpf: Cents::from_cents(r.get(5)?),
                sdl: Cents::from_cents(r.get(6)?),
                employee_shg: Cents::from_cents(r.get(7)?),
                employer_shg: Cents::from_cents(r.get(8)?),
                other_deductions: Cents::from_cents(r.get(9)?),
                net_pay: Cents::from_cents(r.get(10)?),
                journal_id: r
                    .get::<_, Option<String>>(11)?
                    .and_then(|s| Uuid::parse_str(&s).ok()),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Totals for the payroll register of one run.
    pub fn payroll_run_total(&self, run_date: &str) -> Result<PayrollRunTotal, StoreError> {
        let slips = self.payslips(run_date)?;
        let mut total = PayrollRunTotal {
            employees: slips.len(),
            ..Default::default()
        };
        for slip in &slips {
            total.gross += slip.gross;
            total.employee_cpf += slip.employee_cpf;
            total.employer_cpf += slip.employer_cpf;
            total.sdl += slip.sdl;
            total.employee_shg += slip.employee_shg;
            total.employer_shg += slip.employer_shg;
            total.other_deductions += slip.other_deductions;
            total.net_pay += slip.net_pay;
        }
        Ok(total)
    }
}
