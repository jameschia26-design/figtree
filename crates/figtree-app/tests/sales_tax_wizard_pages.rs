//! Set Up Sales Taxes: the choice page and the captured rate page.
use figtree_app::sales_tax_wizard::{Choice, TaxWizard, RATE_QUESTION};

#[test]
fn the_wizard_moves_from_the_choice_to_the_rate_page() {
    let mut wizard = TaxWizard::new();
    assert_eq!(wizard.choice, Some(Choice::New));
    assert!(wizard.can_advance());
    wizard.step_choice = false;
    wizard.page = 2;
    assert_eq!(wizard.total_rate, "0.00000");
    assert_eq!(wizard.rates_count, 1);
    assert!(RATE_QUESTION.starts_with("What is the total rate"));
    wizard.total_rate = "7.25000".into();
    assert_eq!(wizard.total_basis_points(), Ok(725));
}
