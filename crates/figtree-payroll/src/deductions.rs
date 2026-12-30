//! The EA s.32 deduction cap as the reference app implements it.
//!
//! Only absence deductions are capped: no-pay leave plus every manual deduction
//! flagged as absence or whose note reads like one. Statutory deductions
//! (CPF, SHG, court orders) are never reduced, and neither are "other"
//! deductions. The allowed amounts are rewritten on the items, because they
//! feed the CPF/SDL/SHG bases.
use crate::round::round_cents_of;
use figtree_core::money::Cents;

/// The cap the reference app applies, in basis points of gross.
pub const ABSENCE_CAP_BP: i32 = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeductionCategory {
    Cpf,
    Shg,
    CourtOrder,
    Absence,
    Other,
}

/// First match wins, case-insensitive substring, in the reference app's order.
pub fn classify_deduction(note: &str) -> DeductionCategory {
    const CPF: [&str; 2] = ["cpf", "provident fund"];
    const SHG: [&str; 10] = [
        "cdac",
        "sinda",
        "ecf",
        "mbmf",
        "shg",
        "self-help",
        "eurasian",
        "community chest",
        "comchest",
        "donation",
    ];
    const COURT: [&str; 5] = [
        "court",
        "garnishment",
        "maintenance order",
        "ir8a",
        "income tax",
    ];
    const ABSENCE: [&str; 5] = ["absent", "no pay", "no-pay", "unpaid leave", "awp"];

    let note = note.to_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| note.contains(k));
    if has(&CPF) {
        return DeductionCategory::Cpf;
    }
    if has(&SHG) {
        return DeductionCategory::Shg;
    }
    if has(&COURT) {
        return DeductionCategory::CourtOrder;
    }
    if has(&ABSENCE) {
        return DeductionCategory::Absence;
    }
    DeductionCategory::Other
}

/// One deduction line. The no-pay-leave line is flagged `is_absence` by the
/// caller and listed first.
#[derive(Debug, Clone)]
pub struct DeductionItem {
    pub label: String,
    pub amount: Cents,
    pub is_absence: bool,
    pub note: String,
}

impl DeductionItem {
    pub fn new(label: &str, amount: Cents, note: &str) -> Self {
        DeductionItem {
            label: label.to_string(),
            amount,
            is_absence: false,
            note: note.to_string(),
        }
    }

    /// The no-pay-leave line, which is always an absence deduction.
    pub fn no_pay_leave(amount: Cents) -> Self {
        DeductionItem {
            label: "No-Pay Leave".to_string(),
            amount,
            is_absence: true,
            note: "unpaid leave".to_string(),
        }
    }

    pub fn category(&self) -> DeductionCategory {
        classify_deduction(&self.note)
    }

    pub fn is_capped(&self) -> bool {
        self.is_absence || self.category() == DeductionCategory::Absence
    }
}

/// One line after the cap: what was charged and what was blocked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CappedDeduction {
    pub label: String,
    pub category: DeductionCategory,
    pub original: Cents,
    pub allowed: Cents,
    pub blocked: Cents,
}

#[derive(Debug, Clone)]
pub struct DeductionCapResult {
    pub items: Vec<CappedDeduction>,
    pub cap_amount: Cents,
    pub absence_total: Cents,
    pub blocked_total: Cents,
    /// True when the cap actually reduced something.
    pub capped: bool,
    pub reason: Option<String>,
}

impl DeductionCapResult {
    pub fn allowed_total(&self) -> Cents {
        Cents::from_cents(self.items.iter().map(|i| i.allowed.cents()).sum())
    }
}

/// Applies the absence cap at the reference app's 50%.
pub fn enforce_deduction_cap(gross: Cents, items: &[DeductionItem]) -> DeductionCapResult {
    enforce_deduction_cap_at(gross, items, ABSENCE_CAP_BP)
}

/// Applies the absence cap at a caller's rate, in basis points of gross.
pub fn enforce_deduction_cap_at(
    gross: Cents,
    items: &[DeductionItem],
    cap_bp: i32,
) -> DeductionCapResult {
    let gross = Cents::from_cents(gross.cents().max(0));
    let cap_amount = Cents::from_cents(
        (i128::from(gross.cents()) * i128::from(cap_bp)).div_euclid(10_000) as i64,
    );
    let absence_total = Cents::from_cents(
        items
            .iter()
            .filter(|i| i.is_capped())
            .map(|i| i.amount.cents())
            .sum(),
    );
    let allowed_absence = Cents::from_cents(absence_total.cents().min(cap_amount.cents()));

    // Start every line at its original amount, then rewrite the capped ones.
    let mut out: Vec<CappedDeduction> = items
        .iter()
        .map(|i| CappedDeduction {
            label: i.label.clone(),
            category: i.category(),
            original: i.amount,
            allowed: i.amount,
            blocked: Cents::ZERO,
        })
        .collect();

    let capped = absence_total.cents() > cap_amount.cents() && absence_total.cents() > 0;
    if capped {
        let mut shared = Cents::ZERO;
        for (idx, item) in items.iter().enumerate() {
            if !item.is_capped() {
                continue;
            }
            let share = round_cents_of(
                i128::from(item.amount.cents()) * i128::from(allowed_absence.cents()),
                i128::from(absence_total.cents()),
            );
            out[idx].allowed = share;
            out[idx].blocked = Cents::from_cents(item.amount.cents() - share.cents());
            shared += share;
        }
        // Rounded shares can overshoot the cap by a few cents. Absence lines
        // absorb the difference from the last one back, none going below zero.
        let mut overshoot = shared.cents() - allowed_absence.cents();
        for (line, item) in out.iter_mut().zip(items).rev() {
            if overshoot <= 0 {
                break;
            }
            if !item.is_capped() {
                continue;
            }
            let cut = overshoot.min(line.allowed.cents().max(0));
            line.allowed = Cents::from_cents(line.allowed.cents() - cut);
            line.blocked = Cents::from_cents(line.original.cents() - line.allowed.cents());
            overshoot -= cut;
        }
    }

    let blocked_total = Cents::from_cents(out.iter().map(|i| i.blocked.cents()).sum());
    let reason = capped.then(|| {
        // The reference app always says "50%", whatever cap it was given.
        format!(
            "Deductions cap hit: absence deductions (S${}) exceed 50% of gross (S${}). S${} blocked.",
            absence_total, cap_amount, blocked_total
        )
    });

    DeductionCapResult {
        items: out,
        cap_amount,
        absence_total,
        blocked_total,
        capped,
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_classify_in_order() {
        assert_eq!(classify_deduction("CPF arrears"), DeductionCategory::Cpf);
        assert_eq!(classify_deduction("SINDA"), DeductionCategory::Shg);
        assert_eq!(
            classify_deduction("Court order"),
            DeductionCategory::CourtOrder
        );
        assert_eq!(
            classify_deduction("No-pay leave"),
            DeductionCategory::Absence
        );
        assert_eq!(
            classify_deduction("Loan repayment"),
            DeductionCategory::Other
        );
    }

    #[test]
    fn the_cap_only_reduces_absence_lines() {
        let items = vec![
            DeductionItem::no_pay_leave(Cents::from_cents(80_000)),
            DeductionItem::new("Loan", Cents::from_cents(50_000), "loan repayment"),
        ];
        let out = enforce_deduction_cap(Cents::from_cents(100_000), &items);
        assert_eq!(out.allowed_total().cents(), 100_000);
        assert_eq!(out.blocked_total.cents(), 30_000);
    }

    fn absence(amount: i64) -> DeductionItem {
        DeductionItem::new("Absence", Cents::from_cents(amount), "absent")
    }

    /// Caps `items` at S$1,000 gross, checks every line, and returns the
    /// allowed cents in order.
    fn allowed_at_1000_gross(items: &[DeductionItem]) -> Vec<i64> {
        let out = enforce_deduction_cap(Cents::from_cents(100_000), items);
        assert!(out.capped);
        assert_eq!(out.blocked_total.cents(), 50_000);
        for line in &out.items {
            assert!(line.allowed.cents() >= 0, "{line:?}");
            assert!(line.allowed.cents() <= line.original.cents(), "{line:?}");
            assert_eq!(
                line.allowed.cents() + line.blocked.cents(),
                line.original.cents(),
                "{line:?}"
            );
        }
        out.items.iter().map(|i| i.allowed.cents()).collect()
    }

    #[test]
    fn overshoot_larger_than_the_last_line_carries_backwards() {
        // Shares round to 166.67 x 3 + 0.01, two cents over the 500.00 cap.
        let items = [33_333, 33_333, 33_333, 1].map(absence);
        let allowed = allowed_at_1000_gross(&items);
        assert_eq!(allowed, [16_667, 16_667, 16_666, 0]);
        assert_eq!(allowed.iter().sum::<i64>(), 50_000);
    }

    #[test]
    fn overshoot_is_absorbed_in_any_line_order() {
        for (amounts, expected) in [
            ([1, 33_333, 33_333, 33_333], [1, 16_667, 16_667, 16_665]),
            ([33_333, 1, 33_333, 33_333], [16_667, 1, 16_667, 16_665]),
            ([33_333, 33_333, 1, 33_333], [16_667, 16_667, 1, 16_665]),
        ] {
            let allowed = allowed_at_1000_gross(&amounts.map(absence));
            assert_eq!(allowed, expected);
            assert_eq!(allowed.iter().sum::<i64>(), 50_000);
        }
    }

    #[test]
    fn overshoot_never_touches_uncapped_lines() {
        let items = [
            absence(33_333),
            absence(33_333),
            absence(33_333),
            DeductionItem::new("CPF", Cents::from_cents(20_000), "cpf"),
            absence(1),
            DeductionItem::new("Loan", Cents::from_cents(5_000), "loan repayment"),
        ];
        assert_eq!(
            allowed_at_1000_gross(&items),
            [16_667, 16_667, 16_666, 20_000, 0, 5_000]
        );
    }
}
