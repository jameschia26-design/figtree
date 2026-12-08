//! Maintain Company Information.
//!
//! Field list and wording come from capture p-259. The name, accounting method
//! and posting method live on the company row; the address, telephone and the
//! two employer IDs are kept in the company's settings, so no schema change is
//! needed to record them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanyInfoForm {
    pub name: String,
    pub address1: String,
    pub address2: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub telephone: String,
    pub fax: String,
    pub web_site: String,
    pub email: String,
    pub state_employer_id: String,
    pub fed_employer_id: String,
    pub state_unemployment_id: String,
    pub form_of_business: String,
    pub directory: String,
    pub accrual: bool,
    pub realtime: bool,
    pub direct_deposit: bool,
    pub managed_payroll: bool,
    #[serde(skip)]
    pub ok_requested: bool,
    #[serde(skip)]
    pub cancel_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl CompanyInfoForm {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let info = db.info().ok();
        let mut form = Self {
            name: info.as_ref().map(|i| i.name.clone()).unwrap_or_default(),
            accrual: info.as_ref().map(|i| i.accrual).unwrap_or(true),
            realtime: info.as_ref().map(|i| i.realtime_posting).unwrap_or(true),
            form_of_business: "Corporation".into(),
            ..Default::default()
        };
        // The address block and the employer IDs live in settings.
        for (field, key) in [
            (&mut form.address1, "company.address1"),
            (&mut form.address2, "company.address2"),
            (&mut form.city, "company.city"),
            (&mut form.state, "company.state"),
            (&mut form.zip, "company.zip"),
            (&mut form.country, "company.country"),
            (&mut form.telephone, "company.telephone"),
            (&mut form.fax, "company.fax"),
            (&mut form.web_site, "company.web_site"),
            (&mut form.email, "company.email"),
            (&mut form.state_employer_id, "company.state_employer_id"),
            (&mut form.fed_employer_id, "company.fed_employer_id"),
            (
                &mut form.state_unemployment_id,
                "company.state_unemployment_id",
            ),
            (&mut form.form_of_business, "company.form_of_business"),
            (&mut form.directory, "company.directory"),
        ] {
            if let Ok(Some(value)) = db.setting(key) {
                *field = value;
            }
        }
        form
    }

    pub fn store(&self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err(
                "You must enter a value in the Company Name field before continuing.".into(),
            );
        }
        db.set_company_details(self.name.trim(), self.accrual, self.realtime)
            .map_err(|error| error.to_string())?;
        for (value, key) in [
            (&self.address1, "company.address1"),
            (&self.address2, "company.address2"),
            (&self.city, "company.city"),
            (&self.state, "company.state"),
            (&self.zip, "company.zip"),
            (&self.country, "company.country"),
            (&self.telephone, "company.telephone"),
            (&self.fax, "company.fax"),
            (&self.web_site, "company.web_site"),
            (&self.email, "company.email"),
            (&self.state_employer_id, "company.state_employer_id"),
            (&self.fed_employer_id, "company.fed_employer_id"),
            (&self.state_unemployment_id, "company.state_unemployment_id"),
            (&self.form_of_business, "company.form_of_business"),
            (&self.directory, "company.directory"),
        ] {
            db.set_setting(key, value)
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// The two lines the reference prints in its report headings.
    pub fn heading_name(&self) -> String {
        self.name.trim().to_string()
    }
}

/// One label and its field, right-aligned as the capture lines its columns up.
fn info_row(ui: &mut egui::Ui, label: &str, field: &mut String, width: f32) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::TextEdit::singleline(field).desired_width(width));
            ui.label(label);
        });
    });
}

pub fn draw_company_info(ui: &mut egui::Ui, form: &mut CompanyInfoForm) {
    // Cancel, OK and Help run down the left; the fields sit in two columns
    // beside them (capture p-259).
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            if ui
                .add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Cancel"))
                .clicked()
            {
                form.cancel_requested = true;
            }
            if ui
                .add_sized(egui::vec2(70.0, 22.0), egui::Button::new("OK"))
                .clicked()
            {
                form.ok_requested = true;
            }
            let _ = ui.add_sized(egui::vec2(70.0, 22.0), egui::Button::new("Help"));
        });
        ui.allocate_ui_with_layout(
            egui::vec2(250.0, 300.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                info_row(ui, "Company Name:", &mut form.name, 140.0);
                info_row(ui, "Address:", &mut form.address1, 160.0);
                info_row(ui, "", &mut form.address2, 160.0);
                // City, ST and Zip share one row of three boxes.
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (width, field) in [
                            (50.0, &mut form.zip),
                            (28.0, &mut form.state),
                            (70.0, &mut form.city),
                        ] {
                            ui.add(egui::TextEdit::singleline(field).desired_width(width));
                        }
                        ui.label("City, ST, Zip:");
                    });
                });
                info_row(ui, "Country:", &mut form.country, 140.0);
                info_row(ui, "Telephone:", &mut form.telephone, 140.0);
                info_row(ui, "Fax:", &mut form.fax, 140.0);
                info_row(ui, "State Employer ID:", &mut form.state_employer_id, 80.0);
                info_row(
                    ui,
                    "State Unemployment ID:",
                    &mut form.state_unemployment_id,
                    80.0,
                );
                info_row(ui, "Directory:", &mut form.directory, 260.0);
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(250.0, 300.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                info_row(ui, "Web Site:", &mut form.web_site, 150.0);
                info_row(ui, "E-mail:", &mut form.email, 150.0);
                info_row(ui, "Fed Employer ID:", &mut form.fed_employer_id, 80.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("company-form-of-business")
                            .width(150.0)
                            .selected_text(form.form_of_business.clone())
                            .show_ui(ui, |ui| {
                                for name in ["Corporation", "Partnership", "Sole Proprietorship"] {
                                    if ui.selectable_label(false, name).clicked() {
                                        form.form_of_business = name.to_string();
                                    }
                                }
                            });
                        ui.label("Form of Business:");
                    });
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut form.realtime, "Posting Method:");
                    ui.label(if form.realtime { "Real-time" } else { "Batch" });
                    ui.add_space(12.0);
                    ui.label("Accounting Method");
                    // The reference bolds the method rather than offering a choice.
                    ui.label(
                        egui::RichText::new(if form.accrual { "Accrual" } else { "Cash" }).strong(),
                    );
                });
                for (label, ticked) in [
                    ("Direct Deposit:", &mut form.direct_deposit),
                    ("Figtree Managed Payroll:", &mut form.managed_payroll),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        egui::ComboBox::from_id_salt(("company-toggle", label))
                            .width(120.0)
                            .selected_text(if *ticked { "Active" } else { "Inactive" })
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(false, "Active").clicked() {
                                    *ticked = true;
                                }
                                if ui.selectable_label(false, "Inactive").clicked() {
                                    *ticked = false;
                                }
                            });
                    });
                }
            },
        );
    });
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> figtree_store::CompanyDb {
        let mut db = figtree_store::CompanyDb::open_memory().expect("company");
        db.create_company(
            "SYNTHETIC PARITY FIXTURE",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
            true,
            true,
        )
        .expect("create");
        db
    }

    #[test]
    fn the_form_starts_from_the_company_row() {
        let db = company();
        let form = CompanyInfoForm::load(&db);
        assert_eq!(form.name, "SYNTHETIC PARITY FIXTURE");
        assert!(form.accrual);
        assert!(form.realtime);
    }

    #[test]
    fn the_address_and_employer_ids_round_trip_through_settings() {
        let mut db = company();
        let mut form = CompanyInfoForm::load(&db);
        form.address1 = "1 Synthetic Way".into();
        form.telephone = "555-0100".into();
        form.fed_employer_id = "00-0000000".into();
        form.store(&mut db).expect("save");
        let loaded = CompanyInfoForm::load(&db);
        assert_eq!(loaded.address1, "1 Synthetic Way");
        assert_eq!(loaded.telephone, "555-0100");
        assert_eq!(loaded.fed_employer_id, "00-0000000");
    }

    #[test]
    fn a_blank_company_name_is_refused_in_the_reference_wording() {
        let mut db = company();
        let mut form = CompanyInfoForm::load(&db);
        form.name = "  ".into();
        assert_eq!(
            form.store(&mut db),
            Err("You must enter a value in the Company Name field before continuing.".to_string())
        );
    }
}
