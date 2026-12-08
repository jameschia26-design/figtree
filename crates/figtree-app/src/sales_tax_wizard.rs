//! Set Up Sales Taxes: the wizard's first page and the tax it creates.
//!
//! The page's wording, the five choices and the enabled states of Cancel, Back
//! and Next come from capture p-204. A tax is a name, a rate in basis points and
//! the account it posts to, kept in the company's settings as JSON.

use figtree_core::money::Cents;
use figtree_core::sales_tax::Jurisdiction;
use serde::{Deserialize, Serialize};

/// The five choices the wizard offers, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    New,
    Edit,
    Delete,
    ViewAll,
    Close,
}

impl Choice {
    pub fn label(self) -> &'static str {
        match self {
            Self::New => "Set up a new sales tax",
            Self::Edit => "Edit an existing sales tax or sales tax agency",
            Self::Delete => "Delete a sales tax or sales tax agency",
            Self::ViewAll => "View all sales taxes and associated agencies",
            Self::Close => "Close the sales tax wizard",
        }
    }

    pub const ALL: [Choice; 5] = [
        Choice::New,
        Choice::Edit,
        Choice::Delete,
        Choice::ViewAll,
        Choice::Close,
    ];
}

/// The wizard's two pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Choice,
    Details,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalesTax {
    pub name: String,
    pub agency: String,
    /// The rate as typed, e.g. "7.25".
    pub rate: String,
    pub gl_account: String,
    pub tax_id: String,
}

impl Default for SalesTax {
    fn default() -> Self {
        Self {
            name: String::new(),
            agency: String::new(),
            rate: String::new(),
            gl_account: "2310".into(),
            tax_id: String::new(),
        }
    }
}

impl SalesTax {
    /// The rate in basis points, or a refusal in plain words.
    pub fn basis_points(&self) -> Result<i32, String> {
        if self.name.trim().is_empty() {
            return Err(
                "You must enter a value in the Sales Tax Name field before continuing.".into(),
            );
        }
        let rate: f64 = self
            .rate
            .trim()
            .parse()
            .map_err(|_| "The sales tax rate must be a number.".to_string())?;
        if rate < 0.0 || rate > 100.0 {
            return Err("The sales tax rate must be between 0 and 100.".to_string());
        }
        Ok((rate * 100.0).round() as i32)
    }

    /// The tax on an amount, through the core so money stays in cents.
    pub fn tax_on(&self, taxable: Cents) -> Result<Cents, String> {
        let basis_points = self.basis_points()?;
        let jurisdiction =
            Jurisdiction::new(self.name.trim(), basis_points).map_err(|error| error.to_string())?;
        let code = figtree_core::sales_tax::TaxCode::new(
            self.name.trim(),
            self.name.trim(),
            vec![jurisdiction],
        )
        .map_err(|error| error.to_string())?;
        Ok(code.tax_on(taxable))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaxWizard {
    pub step_choice: bool,
    pub choice: Option<Choice>,
    pub tax: SalesTax,
    /// Page 2 asks for the total rate and how many rates make it up (p-315);
    /// page 3 names those rates, and was not captured.
    pub total_rate: String,
    pub rates_count: usize,
    pub page: usize,
    pub save_requested: bool,
    pub message: Option<String>,
}

pub const RATE_NOTE: &str = "A sales tax is comprised of one or more individual rates for a state, locality, or other taxing agency.";
pub const RATE_QUESTION: &str = "What is the total rate that you will charge?";
pub const RATE_COUNT_QUESTION: &str = "* How many individual rates make up this total rate?";
pub const RATE_NEXT_NOTE: &str =
    "Next, you will enter the sales tax agencies that make up this sales tax.";
pub const RATE_LINKS: [&str; 3] = [
    "What if I use a formula?",
    "I'm not sure",
    "How are sales taxes calculated in my state or locality?",
];
pub const REQUIRED_NOTE: &str = "* = required field";

impl TaxWizard {
    pub fn new() -> Self {
        Self {
            step_choice: true,
            choice: Some(Choice::New),
            tax: SalesTax::default(),
            total_rate: "0.00000".to_string(),
            rates_count: 1,
            page: 1,
            save_requested: false,
            message: None,
        }
    }

    pub fn step(&self) -> Step {
        if self.step_choice {
            Step::Choice
        } else {
            Step::Details
        }
    }

    /// Back is only live once the wizard has moved past its first page.
    pub fn back_enabled(&self) -> bool {
        !self.step_choice
    }

    /// The rate as typed on page 2, in basis points, for the tax it builds.
    pub fn total_basis_points(&self) -> Result<i32, String> {
        let rate: f64 = self
            .total_rate
            .trim()
            .parse()
            .map_err(|_| "The sales tax rate must be a number.".to_string())?;
        Ok((rate * 100_000.0).round() as i32 / 1000)
    }

    /// Pages 1 and 2 both move forward; the agencies page finishes.
    pub fn can_advance(&self) -> bool {
        if self.step_choice {
            return matches!(self.choice, Some(Choice::New));
        }
        match self.page {
            2 => self.total_basis_points().is_ok(),
            _ => true,
        }
    }

    /// Next is live only with a choice that leads somewhere.
    pub fn next_enabled(&self) -> bool {
        self.step_choice && matches!(self.choice, Some(Choice::New))
    }

    pub fn store(&self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        if self.tax.basis_points().is_err() {
            return Err(self
                .tax
                .basis_points()
                .err()
                .unwrap_or_else(|| "The sales tax cannot be saved.".to_string()));
        }
        let key = format!("salestax.{}", self.tax.name.trim());
        let text = serde_json::to_string(&self.tax).map_err(|error| error.to_string())?;
        db.set_setting(&key, &text)
            .map_err(|error| error.to_string())
    }

    pub fn load(db: &figtree_store::CompanyDb, name: &str) -> Option<SalesTax> {
        db.setting(&format!("salestax.{}", name.trim()))
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
    }
}

pub fn draw_tax_wizard(ui: &mut egui::Ui, wizard: &mut TaxWizard) {
    if wizard.step_choice {
        ui.heading("Sales Taxes");
        ui.label(
            "Sales taxes are amounts charged by a state, county, locality or other agency on \
             items that you sell to your customers. Most service-based businesses do not collect \
             sales taxes.",
        );
        ui.label(
            "If you sell items, you will need to set up how these sales taxes are calculated.",
        );
        // The question and its five choices are indented as the capture's inset
        // panel shows them (p-314).
        ui.horizontal(|ui| {
            ui.add_space(40.0);
            ui.vertical(|ui| {
                ui.label("What would you like to do?");
                for choice in Choice::ALL {
                    let selected = wizard.choice == Some(choice);
                    if ui.radio(selected, choice.label()).clicked() {
                        wizard.choice = Some(choice);
                    }
                }
            });
        });
    } else {
        ui.heading("Sales Tax Details");
        egui::Grid::new("tax-details")
            .num_columns(2)
            .show(ui, |ui| {
                for (label, field) in [
                    ("Sales Tax Name", &mut wizard.tax.name),
                    ("Agency", &mut wizard.tax.agency),
                    ("Tax ID", &mut wizard.tax.tax_id),
                    ("Rate (%)", &mut wizard.tax.rate),
                    ("GL Account", &mut wizard.tax.gl_account),
                ] {
                    ui.label(label);
                    ui.text_edit_singleline(field);
                    ui.end_row();
                }
            });
    }
    if let Some(message) = &wizard.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    // The wizard's buttons sit on the foot: Help on the left, the three steps
    // on the right, rightmost first (capture p-204).
    ui.horizontal(|ui| {
        if ui.button("Help").clicked() {
            // The reference opens its help file; ours has none to open.
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let next = ui.add_enabled(wizard.can_advance(), egui::Button::new("Next >"));
            if next.clicked() {
                if wizard.step_choice {
                    wizard.step_choice = false;
                    wizard.page = 2;
                } else {
                    wizard.page = 3;
                }
            }
            let back = ui.add_enabled(wizard.back_enabled(), egui::Button::new("< Back"));
            if back.clicked() && wizard.page > 1 {
                wizard.page -= 1;
            }
            if ui.button("Cancel").clicked() {
                wizard.message = None;
            }
            if !wizard.step_choice && ui.button("Finish").clicked() {
                wizard.tax.rate = format!(
                    "{:.5}",
                    wizard.total_rate.trim().parse::<f64>().unwrap_or(0.0)
                );
                wizard.save_requested = true;
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_choices_read_as_the_reference_reads_them() {
        let labels: Vec<&str> = Choice::ALL.iter().map(|choice| choice.label()).collect();
        assert_eq!(
            labels,
            [
                "Set up a new sales tax",
                "Edit an existing sales tax or sales tax agency",
                "Delete a sales tax or sales tax agency",
                "View all sales taxes and associated agencies",
                "Close the sales tax wizard"
            ]
        );
    }

    #[test]
    fn back_is_dead_on_the_first_page_and_live_after_it() {
        let mut wizard = TaxWizard::new();
        assert!(!wizard.back_enabled());
        assert!(wizard.next_enabled());
        wizard.step_choice = false;
        assert!(wizard.back_enabled());
        assert_eq!(wizard.step(), Step::Details);
    }

    #[test]
    fn a_rate_becomes_basis_points_and_tax_on_an_amount() {
        let tax = SalesTax {
            name: "Synthetic Sales Tax".into(),
            rate: "7.25".into(),
            ..SalesTax::default()
        };
        assert_eq!(tax.basis_points(), Ok(725));
        assert_eq!(
            tax.tax_on(Cents::from_cents(100_000)).expect("tax"),
            Cents::from_cents(7_250)
        );
    }

    #[test]
    fn a_nameless_tax_is_refused_and_a_silly_rate_too() {
        let tax = SalesTax {
            rate: "7.25".into(),
            ..Default::default()
        };
        assert_eq!(
            tax.basis_points(),
            Err(
                "You must enter a value in the Sales Tax Name field before continuing.".to_string()
            )
        );
        let silly = SalesTax {
            name: "Synthetic".into(),
            rate: "250".into(),
            ..Default::default()
        };
        assert_eq!(
            silly.basis_points(),
            Err("The sales tax rate must be between 0 and 100.".to_string())
        );
    }
}
