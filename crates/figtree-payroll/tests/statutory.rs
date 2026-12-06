//! Singapore statutory payroll behaviour, hand-computed from
//! `spec/payroll-sg.md`. Every name and figure here is made up.
use figtree_core::money::Cents;
use figtree_payroll::cpf::{calculate_cpf, CpfRequest};
use figtree_payroll::dates::CivilDate;
use figtree_payroll::deductions::{enforce_deduction_cap, DeductionCategory, DeductionItem};
use figtree_payroll::ir8a::{Ir8aMonth, Ir8aTotals};
use figtree_payroll::overtime::{
    daily_rate, ot_pay, part_time_ot_pay, ph_pay_full_time, ph_pay_part_time, OtKind,
};
use figtree_payroll::proration::prorate;
use figtree_payroll::rates::{AgeBand, CpfTable, Residency};
use figtree_payroll::sdl::calculate_sdl;
use figtree_payroll::shg::{calculate_shg, ShgFund, ShgOverride};

fn cents(n: i64) -> Cents {
    Cents::from_cents(n)
}

fn request(ow: Cents, aw: Cents, month: u32) -> CpfRequest {
    CpfRequest {
        residency: Residency::Citizen,
        pr_full_cpf_opt_in: false,
        birth_year: 1990,
        period_year: 2026,
        period_month: month,
        ow_wages: ow,
        aw_wages: aw,
        ytd_ow_subject: Cents::ZERO,
        ytd_aw_paid: Cents::ZERO,
    }
}

#[test]
fn cpf_age_band_edges_follow_the_year_difference() {
    let table = CpfTable::for_period(2026, 1);
    let standard = |age: i32| table.rates(Residency::Citizen, AgeBand::from_years(age));
    // 55 is the last year at 17%/20%; 56 drops to 16%/18%.
    assert_eq!(standard(55).employee_bp, 2_000);
    assert_eq!(standard(56).employee_bp, 1_800);
    assert_eq!(standard(60).employer_bp, 1_600);
    // 61 starts 12.5%/12.5%.
    assert_eq!(standard(61).employer_bp, 1_250);
    assert_eq!(standard(65).employee_bp, 1_250);
    // 66 starts 9%/7.5%, and 71 is the catch-all 7.5%/5%.
    assert_eq!(standard(66).employer_bp, 900);
    assert_eq!(standard(70).employer_bp, 900);
    assert_eq!(standard(71).employee_bp, 500);
    // A December birthday still moves up in January: the birth month is ignored.
    assert_eq!(AgeBand::from_years(2027 - 1971), AgeBand::UpTo56To60);
}

#[test]
fn cpf_ow_ceiling_caps_the_chargeable_wage() {
    let out = calculate_cpf(&request(cents(900_000), Cents::ZERO, 1));
    assert_eq!(out.ow.subject.cents(), 800_000);
    assert_eq!(out.ow.employee.cents(), 160_000);
    assert_eq!(out.ow.employer.cents(), 136_000);
    assert_eq!(out.ow.total.cents(), 296_000);
}

#[test]
fn cpf_aw_spread_and_annual_ceiling() {
    // January: 12,000 bonus spread over 12 remaining months.
    let out = calculate_cpf(&request(cents(550_000), cents(1_200_000), 1));
    assert_eq!(out.aw_allocated.cents(), 100_000);
    assert_eq!(out.aw_paid.cents(), 100_000);
    assert_eq!(out.aw.employee.cents(), 20_000);
    assert_eq!(out.aw.employer.cents(), 17_000);
    assert_eq!(out.total().cents(), 240_500);

    // December: the annual ceiling leaves room for 2,500 of a 6,000 bonus.
    let mut dec = request(cents(550_000), cents(600_000), 12);
    dec.ytd_ow_subject = cents(9_400_000);
    let out = calculate_cpf(&dec);
    assert_eq!(out.aw_allocated.cents(), 600_000);
    assert_eq!(out.aw_paid.cents(), 250_000);
    assert_eq!(out.aw.employee.cents(), 50_000);
    assert_eq!(out.aw.employer.cents(), 42_500);
}

#[test]
fn cpf_pr_year_one_uses_the_graduated_rates() {
    let mut req = request(cents(300_000), Cents::ZERO, 1);
    req.residency = Residency::PrYear1;
    let out = calculate_cpf(&req);
    assert_eq!(out.rates.employer_bp, 400);
    assert_eq!(out.rates.employee_bp, 500);
    assert_eq!(out.ow.employee.cents(), 15_000);
    assert_eq!(out.ow.employer.cents(), 12_000);
    assert_eq!(out.ow.total.cents(), 27_000);
}

#[test]
fn cpf_graduation_and_the_fifty_dollar_floor() {
    // 700.00 sits in the graduated band.
    let out = calculate_cpf(&request(cents(70_000), Cents::ZERO, 1));
    assert_eq!(out.ow.employee.cents(), 12_000);
    assert_eq!(out.ow.employer.cents(), 11_900);
    assert_eq!(out.ow.total.cents(), 23_900);

    // 50.00 exactly is exempt; 100.00 charges the employer only.
    let exempt = calculate_cpf(&request(cents(5_000), Cents::ZERO, 1));
    assert_eq!(exempt.total().cents(), 0);
    let low = calculate_cpf(&request(cents(10_000), Cents::ZERO, 1));
    assert_eq!(low.ow.employee.cents(), 0);
    assert_eq!(low.ow.employer.cents(), 1_700);

    // EP holders pay nothing.
    let mut ep = request(cents(500_000), Cents::ZERO, 1);
    ep.residency = Residency::EmploymentPass;
    let out = calculate_cpf(&ep);
    assert!(out.exempt);
    assert_eq!(out.total().cents(), 0);
}

#[test]
fn cpf_uses_the_table_in_force_for_the_month() {
    let mut req = CpfRequest {
        residency: Residency::Citizen,
        pr_full_cpf_opt_in: false,
        birth_year: 1962,
        period_year: 2024,
        period_month: 6,
        ow_wages: cents(400_000),
        aw_wages: Cents::ZERO,
        ytd_ow_subject: Cents::ZERO,
        ytd_aw_paid: Cents::ZERO,
    };
    let out = calculate_cpf(&req);
    assert_eq!(out.table_effective_from, (2024, 1));
    assert_eq!(out.age_band, AgeBand::UpTo61To65);
    assert_eq!(out.ow.employee.cents(), 42_000);
    assert_eq!(out.ow.employer.cents(), 46_000);

    // A period before the first row gets the oldest table.
    req.period_year = 2019;
    assert_eq!(calculate_cpf(&req).table_effective_from, (2020, 1));
}

#[test]
fn sdl_has_a_floor_a_rate_and_a_cap() {
    assert_eq!(calculate_sdl(cents(300_000), 2026, 1).cents(), 750);
    assert_eq!(calculate_sdl(cents(80_000), 2026, 1).cents(), 200);
    assert_eq!(calculate_sdl(cents(50_000), 2026, 1).cents(), 200);
    assert_eq!(calculate_sdl(cents(45_000), 2026, 1).cents(), 200);
    assert_eq!(calculate_sdl(cents(100_000), 2026, 1).cents(), 250);
    assert_eq!(calculate_sdl(cents(450_000), 2026, 1).cents(), 1_125);
    assert_eq!(calculate_sdl(cents(900_000), 2026, 1).cents(), 1_125);
    assert_eq!(calculate_sdl(Cents::ZERO, 2026, 1).cents(), 0);
}

#[test]
fn shg_routes_by_override_religion_race_and_citizenship() {
    let auto = ShgOverride::Auto;
    let cdac = calculate_shg(cents(480_000), Residency::Citizen, "Chinese", "", auto);
    assert_eq!((cdac.fund, cdac.amount.cents()), (Some(ShgFund::Cdac), 150));
    let cdac_high = calculate_shg(cents(520_000), Residency::Citizen, "chinese", "", auto);
    assert_eq!(cdac_high.amount.cents(), 200);

    // Religion outranks a Work Permit: MBMF is charged on gross 2,000.
    let mbmf = calculate_shg(cents(200_000), Residency::WorkPermit, "", "Muslim", auto);
    assert_eq!((mbmf.fund, mbmf.amount.cents()), (Some(ShgFund::Mbmf), 450));
    let mbmf_high = calculate_shg(cents(200_001), Residency::WorkPermit, "", "muslim", auto);
    assert_eq!(mbmf_high.amount.cents(), 650);

    let sinda = calculate_shg(cents(1_000_000), Residency::PrYear2, "Indian", "", auto);
    assert_eq!(
        (sinda.fund, sinda.amount.cents()),
        (Some(ShgFund::Sinda), 1_200)
    );
    let ecf = calculate_shg(cents(300_000), Residency::Citizen, "Eurasian", "", auto);
    assert_eq!((ecf.fund, ecf.amount.cents()), (Some(ShgFund::Ecf), 900));

    // Opt-out, a foreigner, and an unrelated race charge nothing.
    let opted_out = calculate_shg(
        cents(480_000),
        Residency::Citizen,
        "Chinese",
        "",
        ShgOverride::NoFund,
    );
    assert_eq!(opted_out.fund, None);
    let foreigner = calculate_shg(cents(480_000), Residency::Foreigner, "Chinese", "", auto);
    assert_eq!(foreigner.amount.cents(), 0);
    let other = calculate_shg(cents(480_000), Residency::Citizen, "Malay", "", auto);
    assert_eq!(other.fund, None);
}

#[test]
fn deduction_cap_blocks_absence_deductions_only() {
    // 1,000 gross, 800 absence: half of gross is allowed, 300 blocked.
    let items = vec![DeductionItem::no_pay_leave(cents(80_000))];
    let out = enforce_deduction_cap(cents(100_000), &items);
    assert!(out.capped);
    assert_eq!(out.cap_amount.cents(), 50_000);
    assert_eq!(out.items[0].allowed.cents(), 50_000);
    assert_eq!(out.blocked_total.cents(), 30_000);

    // 2,000 gross, 700 no-pay plus a 500 absence deduction: 1,000 allowed,
    // shared 583.33 / 416.67 so the parts add back to the cap.
    let items = vec![
        DeductionItem::no_pay_leave(cents(70_000)),
        DeductionItem::new("Absence", cents(50_000), "absent without pay"),
    ];
    let out = enforce_deduction_cap(cents(200_000), &items);
    assert_eq!(out.items[0].allowed.cents(), 58_333);
    assert_eq!(out.items[1].allowed.cents(), 41_667);
    assert_eq!(out.allowed_total().cents(), 100_000);
    assert_eq!(out.blocked_total.cents(), 20_000);

    // A loan repayment is "other" and is never reduced.
    let items = vec![DeductionItem::new("Loan", cents(80_000), "loan repayment")];
    let out = enforce_deduction_cap(cents(100_000), &items);
    assert!(!out.capped);
    assert_eq!(out.items[0].category, DeductionCategory::Other);
    assert_eq!(out.allowed_total().cents(), 80_000);
}

#[test]
fn part_month_joiners_and_leavers_prorate_on_working_days() {
    let march = (CivilDate::new(2026, 3, 1), CivilDate::new(2026, 3, 31));
    let joiner = prorate(march, Some(CivilDate::new(2026, 3, 16)), None, &[]);
    assert_eq!(joiner.total_days, 22);
    assert_eq!(joiner.worked_days, 12);
    assert_eq!(joiner.basic(cents(260_000)).cents(), 141_818);
    // Allowances are prorated per display row, to the cent.
    assert_eq!(joiner.apply(cents(10_000)).cents(), 5_455);
    assert_eq!(joiner.details, "Prorated: 12/22 working days worked.");

    let leaver = prorate(march, None, Some(CivilDate::new(2026, 3, 10)), &[]);
    assert_eq!(leaver.worked_days, 7);
    assert_eq!(leaver.basic(cents(330_000)).cents(), 105_000);
    // A full month keeps the stored basic.
    let full = prorate(march, None, None, &[]);
    assert_eq!(full.basic(cents(260_000)).cents(), 260_000);
    assert!(!full.applied);
}

#[test]
fn overtime_rest_day_and_public_holiday_pay() {
    // Basic 2,600, 44 h week, 8 h day: hourly 13.6363.., daily 100.00.
    let basic = cents(260_000);
    assert_eq!(daily_rate(basic, 4_400, 800).cents(), 10_000);
    // 2 h normal-day OT at 1.5x = 40.91.
    assert_eq!(ot_pay(basic, 4_400, 2_000, OtKind::Normal).cents(), 4_091);
    // Rest day: every hour at 2.0x, 8 h = 218.18.
    assert_eq!(ot_pay(basic, 4_400, 8_000, OtKind::RestDay).cents(), 21_818);
    // Off day: only hours past the standard day are paid, 10 h -> 40.91.
    let off_hours = 10_000 - 8_000;
    assert_eq!(
        ot_pay(basic, 4_400, off_hours, OtKind::OffDay).cents(),
        4_091
    );
    // Worked PH: 8 h at 2.0x then 2 h at 3.0x.
    let ph = ph_pay_full_time(basic, 4_400, 8_000, 10_000);
    assert_eq!(ph.base.cents(), 21_818);
    assert_eq!(ph.excess.cents(), 8_182);
    assert_eq!(ph.total().cents(), 30_000);
    // Part-time PH at 12.00/h: 8 h at 2.0x, then 2 h at 1.5x.
    let pt = ph_pay_part_time(cents(1_200), 8_000, 10_000);
    assert_eq!(pt.base.cents(), 19_200);
    assert_eq!(pt.excess.cents(), 3_600);
    assert_eq!(pt.total().cents(), 22_800);
    // Part-time weekday OT: 3 h at 1.5x of 12.00 = 54.00.
    assert_eq!(
        part_time_ot_pay(cents(1_200), 3_000, OtKind::PartTimeWeekday).cents(),
        5_400
    );
}

#[test]
fn ir8a_totals_floor_wages_and_ceiling_statutory_amounts() {
    let months = [
        Ir8aMonth {
            basic_paid: cents(260_000),
            ot_pay: cents(3_005),
            ph_in_lieu: Cents::ZERO,
            bonus: cents(120_000),
            allowances: cents(10_000),
            additions: cents(5_000),
            annual_leave_encashment: Cents::ZERO,
            employee_cpf: cents(49_999),
            shg_fund: Some(ShgFund::Cdac),
            shg_amount: cents(150),
            benefits_in_kind: cents(12_345),
            share_option_gains: cents(999),
        },
        Ir8aMonth {
            basic_paid: cents(260_000),
            ot_pay: Cents::ZERO,
            ph_in_lieu: Cents::ZERO,
            bonus: Cents::ZERO,
            allowances: Cents::ZERO,
            additions: Cents::ZERO,
            annual_leave_encashment: Cents::ZERO,
            employee_cpf: cents(49_999),
            shg_fund: Some(ShgFund::Mbmf),
            shg_amount: cents(450),
            benefits_in_kind: Cents::ZERO,
            share_option_gains: Cents::ZERO,
        },
    ];
    let totals = Ir8aTotals::from_months(&months);
    assert_eq!(totals.gross_salary.cents(), 523_000);
    assert_eq!(totals.bonus.cents(), 120_000);
    assert_eq!(totals.allowances.cents(), 15_000);
    assert_eq!(totals.employee_cpf.cents(), 100_000);
    assert_eq!(totals.donations.cents(), 200);
    assert_eq!(totals.mbmf.cents(), 500);
    assert_eq!(totals.appendix_8a_total.cents(), 12_300);
    assert_eq!(totals.appendix_8b_total.cents(), 900);
}
