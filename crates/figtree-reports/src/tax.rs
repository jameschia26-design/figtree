//! The Tax Liability Report (capture p-475) in its Singapore form. The
//! reference lays this report out around the US 940 and 941 forms; Figtree keeps
//! the captured frame — per employee, then the liability totals under it — and
//! puts the CPF, SDL and SHG figures in those slots, because payroll here is
//! Singapore's.
use crate::{Align, Cell, Column, Report};
use figtree_core::money::Cents;

/// One employee's statutory liability for the period.
pub struct TaxRow {
    pub employee_id: String,
    pub employee: String,
    pub gross: Cents,
    pub cpf_employee: Cents,
    pub cpf_employer: Cents,
    pub sdl: Cents,
    pub shg_employee: Cents,
    pub shg_employer: Cents,
}

/// `Tax Liability Report`: what each employee and the employer owe, with the
/// totals the reference prints in its form sections.
pub fn tax_liability(company: &str, period: &str, rows: &[TaxRow]) -> Report {
    let columns = vec![
        Column {
            title: "Employee ID\nEmployee".into(),
            width: 22,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Masked NRIC".into(),
            width: 13,
            align: Align::Left,
            money: false,
        },
        Column {
            title: "Adj Gross".into(),
            width: 13,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "CPF\nEmployee".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "CPF\nEmployer".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "SDL".into(),
            width: 9,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "SHG\nEmployee".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "SHG\nEmployer".into(),
            width: 11,
            align: Align::Right,
            money: true,
        },
        Column {
            title: "Total\nLiability".into(),
            width: 12,
            align: Align::Right,
            money: true,
        },
    ];
    let mut report = Report::new(
        vec![
            company.to_string(),
            "Tax Liability Report".into(),
            period.to_string(),
        ],
        columns,
    );
    report.titles.push(
        "Filter Criteria includes: Report order is by Employee ID. Report is printed in Detail Format."
            .into(),
    );
    for row in rows {
        report.row(vec![
            Cell::text(format!("{}\n{}", row.employee_id, row.employee)),
            Cell::text(""),
            Cell::amount(row.gross),
            Cell::amount(row.cpf_employee),
            Cell::amount(row.cpf_employer),
            Cell::amount(row.sdl),
            Cell::amount(row.shg_employee),
            Cell::amount(row.shg_employer),
            Cell::amount(
                row.cpf_employee + row.cpf_employer + row.sdl + row.shg_employee + row.shg_employer,
            ),
        ]);
    }
    let sum =
        |pick: fn(&TaxRow) -> Cents| rows.iter().fold(Cents::ZERO, |sum, row| sum + pick(row));
    for (label, amount) in [
        (
            "CPF Total",
            sum(|row| row.cpf_employee) + sum(|row| row.cpf_employer),
        ),
        ("CPF Employee", sum(|row| row.cpf_employee)),
        ("CPF Employer", sum(|row| row.cpf_employer)),
        ("SDL Total", sum(|row| row.sdl)),
        (
            "SHG Total",
            sum(|row| row.shg_employee) + sum(|row| row.shg_employer),
        ),
        (
            "Employer Total",
            sum(|row| row.cpf_employer) + sum(|row| row.sdl) + sum(|row| row.shg_employer),
        ),
    ] {
        // Nine columns: the label, seven blanks, then the figure.
        let mut cells = vec![Cell::text(label)];
        cells.extend(std::iter::repeat_n(Cell::text(""), 7));
        cells.push(Cell::amount(amount));
        report.row(cells);
    }
    if rows.is_empty() {
        report.note = Some("This report contains no data.".into());
    }
    report
}
