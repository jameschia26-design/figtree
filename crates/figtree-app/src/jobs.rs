//! Maintain Jobs.
//!
//! Field order and tabs come from capture p-43. Jobs are kept in the company's
//! settings as a JSON list, so no schema change is needed; each save lands in
//! the change log.

use figtree_core::jobs::Job;
use serde::{Deserialize, Serialize};

pub const TABS: [&str; 3] = ["General", "Estimated Expenses & Revenue", "Notes"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRecord {
    pub code: String,
    pub description: String,
    pub use_phases: bool,
    pub start_date: String,
    pub end_date: String,
    pub inactive: bool,
    pub supervisor: String,
    pub for_customer: String,
    pub job_address: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
    pub job_type: String,
    pub po_number: String,
    pub percent_complete: String,
    pub second_contact: String,
    pub special_instructions: String,
    pub site_phone: String,
    pub contract_date: String,
    pub work_phone: String,
}

impl Default for JobRecord {
    fn default() -> Self {
        Self {
            code: String::new(),
            description: String::new(),
            use_phases: false,
            start_date: String::new(),
            end_date: String::new(),
            inactive: false,
            supervisor: String::new(),
            for_customer: String::new(),
            job_address: String::new(),
            city: String::new(),
            state: String::new(),
            zip: String::new(),
            country: String::new(),
            job_type: String::new(),
            po_number: String::new(),
            percent_complete: "0.00".into(),
            second_contact: String::new(),
            special_instructions: String::new(),
            site_phone: String::new(),
            contract_date: String::new(),
            work_phone: String::new(),
        }
    }
}

impl JobRecord {
    /// The job the cost reports work with.
    pub fn job(&self) -> Result<Job, String> {
        if self.code.trim().is_empty() {
            return Err(
                "You must enter a value in the Job ID field before continuing.".to_string(),
            );
        }
        if self.description.trim().is_empty() {
            return Err(
                "You must enter a value in the Description field before continuing.".to_string(),
            );
        }
        let mut job = Job::new(self.code.trim(), self.description.trim());
        if self.inactive {
            job.status = figtree_core::jobs::JobStatus::Closed;
        }
        Ok(job)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobsWindow {
    pub records: Vec<JobRecord>,
    pub selected: Option<usize>,
    /// The job being typed in, before Save puts it in the list.
    #[serde(default)]
    pub draft: Option<JobRecord>,
    pub tab: usize,
    pub message: Option<String>,
    #[serde(skip)]
    pub save_requested: bool,
    /// Bound to the form when there is neither a draft nor a selected job, so
    /// the window always draws the reference's fields.
    #[serde(skip)]
    pub blank_record: JobRecord,
}

impl JobsWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut window: Self = db
            .setting("jobs")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        window.save_requested = false;
        window.message = None;
        window
    }

    /// Puts the record in the list, replacing one with the same code.
    pub fn upsert(&mut self, record: JobRecord) -> Result<(), String> {
        record.job()?;
        match self
            .records
            .iter_mut()
            .find(|existing| existing.code.eq_ignore_ascii_case(&record.code))
        {
            Some(existing) => *existing = record,
            None => self.records.push(record),
        }
        self.records.sort_by(|a, b| a.code.cmp(&b.code));
        Ok(())
    }

    pub fn store(&self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("jobs", &text)
            .map_err(|error| error.to_string())
    }
}

/// The window's toolbar, in the reference's order (capture p-43).
pub const TOOLBAR: [&str; 10] = [
    "Close",
    "New",
    "List",
    "Save",
    "Save & New",
    "Delete",
    "Change ID",
    "Reports",
    "Attachments",
    "Help",
];

pub fn draw_jobs(ui: &mut egui::Ui, window: &mut JobsWindow) {
    ui.horizontal(|ui| {
        for caption in TOOLBAR {
            if ui.button(caption).clicked() {
                match caption {
                    "New" => window.draft = Some(JobRecord::default()),
                    "Save" | "Save & New" => {
                        let record = window.draft.clone().or_else(|| {
                            window.selected.and_then(|i| window.records.get(i).cloned())
                        });
                        if let Some(record) = record {
                            if window.upsert(record).is_ok() && caption == "Save & New" {
                                window.draft = Some(JobRecord::default());
                            } else {
                                window.draft = None;
                            }
                        }
                        window.save_requested = true;
                    }
                    _ => {}
                }
            }
        }
    });
    ui.separator();
    let record: &mut JobRecord = match window.draft.as_mut() {
        Some(draft) => draft,
        None => match window.selected.and_then(|i| window.records.get_mut(i)) {
            Some(record) => record,
            None => &mut window.blank_record,
        },
    };
    ui.horizontal(|ui| {
        ui.label("*Job ID:");
        ui.add(egui::TextEdit::singleline(&mut record.code).desired_width(170.0));
        let _ = ui.small_button("..");
        let _ = ui.small_button("<");
        let _ = ui.small_button(">");
        ui.add_space(40.0);
        ui.label("Start Date:");
        ui.add(egui::TextEdit::singleline(&mut record.start_date).desired_width(120.0));
        let _ = ui.small_button("..");
        ui.checkbox(&mut record.inactive, "Inactive");
    });
    ui.horizontal(|ui| {
        ui.label("Description:");
        ui.add(egui::TextEdit::singleline(&mut record.description).desired_width(320.0));
        ui.add_space(30.0);
        ui.label("End Date:");
        ui.add(egui::TextEdit::singleline(&mut record.end_date).desired_width(120.0));
        let _ = ui.small_button("..");
    });
    ui.checkbox(
        &mut record.use_phases,
        "Use phases to track job in more detail",
    );
    ui.separator();
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut window.tab, index, *tab);
        }
    });
    if window.tab == 0 {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(540.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Supervisor:");
                        ui.add(
                            egui::TextEdit::singleline(&mut record.supervisor).desired_width(180.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("For Customer:");
                        ui.add(
                            egui::TextEdit::singleline(&mut record.for_customer)
                                .desired_width(150.0),
                        );
                        let _ = ui.small_button("..");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Job Address:");
                        ui.add(
                            egui::TextEdit::singleline(&mut record.job_address)
                                .desired_width(180.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("City, ST, Zip:");
                        ui.add(egui::TextEdit::singleline(&mut record.city).desired_width(80.0));
                        ui.add(egui::TextEdit::singleline(&mut record.state).desired_width(30.0));
                        ui.add(egui::TextEdit::singleline(&mut record.zip).desired_width(60.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Country:");
                        ui.add(
                            egui::TextEdit::singleline(&mut record.country).desired_width(140.0),
                        );
                    });
                });
                ui.add_space(20.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Job Type:");
                        ui.add(
                            egui::TextEdit::singleline(&mut record.job_type).desired_width(100.0),
                        );
                        let _ = ui.small_button("..");
                    });
                    ui.horizontal(|ui| {
                        ui.label("PO Number:");
                        ui.add(
                            egui::TextEdit::singleline(&mut record.po_number).desired_width(100.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Percent Complete:");
                        ui.add(
                            egui::TextEdit::singleline(&mut record.percent_complete)
                                .desired_width(70.0),
                        );
                    });
                    let _ = ui.button("Job Beginning Balances");
                });
            });
            ui.separator();
            ui.label("Customizable Fields");
            egui::Grid::new("job-custom").num_columns(2).show(ui, |ui| {
                for (index, label, field) in [
                    (1, "Second Contact", &mut record.second_contact),
                    (2, "Special Instruct", &mut record.special_instructions),
                    (3, "Site Phone #", &mut record.site_phone),
                ] {
                    ui.label(format!("{index}. {label}"));
                    ui.add(egui::TextEdit::singleline(field).desired_width(160.0));
                    ui.label("");
                    ui.label("");
                    ui.end_row();
                }
                for (index, label, field) in [
                    (4, "Contract Date", &mut record.contract_date),
                    (5, "Work Phone #", &mut record.work_phone),
                ] {
                    ui.label(format!("{index}. {label}"));
                    ui.add(egui::TextEdit::singleline(field).desired_width(160.0));
                    ui.label("");
                    ui.label("");
                    ui.end_row();
                }
            });
            let _ = ui.link("Customize these fields for your business.");
        });
    }
    if let Some(message) = &window.message {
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

    fn record() -> JobRecord {
        JobRecord {
            code: "JOB-001".into(),
            description: "Synthetic Job".into(),
            ..JobRecord::default()
        }
    }

    #[test]
    fn a_job_round_trips_through_the_company_settings() {
        let mut db = company();
        let mut window = JobsWindow::default();
        window.upsert(record()).expect("job");
        window.store(&mut db).expect("save");
        let loaded = JobsWindow::load(&db);
        assert_eq!(loaded.records.len(), 1);
        assert_eq!(loaded.records[0].job().expect("job").code, "JOB-001");
    }

    #[test]
    fn saving_the_same_code_twice_replaces_the_record() {
        let mut window = JobsWindow::default();
        window.upsert(record()).expect("job");
        let changed = JobRecord {
            description: "Synthetic Job Renamed".into(),
            ..record()
        };
        window.upsert(changed).expect("job");
        assert_eq!(window.records.len(), 1);
        assert_eq!(window.records[0].description, "Synthetic Job Renamed");
    }

    #[test]
    fn a_job_without_a_code_is_refused_in_the_reference_wording() {
        let record = JobRecord::default();
        assert_eq!(
            record.job().map(|_| ()),
            Err("You must enter a value in the Job ID field before continuing.".to_string())
        );
    }
}
