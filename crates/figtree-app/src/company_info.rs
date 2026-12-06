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

pub fn draw_company_info(ui: &mut egui::Ui, form: &mut CompanyInfoForm) {
    egui::Grid::new("company-info")
        .num_columns(2)
        .show(ui, |ui| {
            for (label, field) in [
                ("Company Name", &mut form.name),
                ("Address", &mut form.address1),
                ("", &mut form.address2),
                ("City", &mut form.city),
                ("State", &mut form.state),
                ("Zip", &mut form.zip),
                ("Country", &mut form.country),
                ("Telephone", &mut form.telephone),
                ("Fax", &mut form.fax),
                ("Web Site", &mut form.web_site),
                ("E-mail", &mut form.email),
                ("State Employer ID", &mut form.state_employer_id),
                ("State Unemployment ID", &mut form.state_unemployment_id),
                ("Fed Employer ID", &mut form.fed_employer_id),
                ("Form of Business", &mut form.form_of_business),
                ("Directory", &mut form.directory),
            ] {
                ui.label(label);
                ui.text_edit_singleline(field);
                ui.end_row();
            }
            ui.label("Accounting Method");
            ui.label(if form.accrual { "Accrual" } else { "Cash" });
            ui.end_row();
            ui.label("Posting Method");
            ui.label(if form.realtime { "Real-time" } else { "Batch" });
            ui.end_row();
        });
    if let Some(message) = &form.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("OK").clicked() {
            form.ok_requested = true;
        }
        if ui.button("Cancel").clicked() {
            form.cancel_requested = true;
        }
    });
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
