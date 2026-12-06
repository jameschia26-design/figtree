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
    pub tab: usize,
    pub message: Option<String>,
    #[serde(skip)]
    pub save_requested: bool,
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

pub fn draw_jobs(ui: &mut egui::Ui, window: &mut JobsWindow) {
    ui.horizontal(|ui| {
        ui.label("Jobs");
        ui.label(format!("{} in the file", window.records.len()));
    });
    egui::Grid::new("jobs-list")
        .num_columns(3)
        .striped(true)
        .show(ui, |ui| {
            for heading in ["Job ID", "Description", "Status"] {
                ui.strong(heading);
            }
            ui.end_row();
            for (index, record) in window.records.iter().enumerate() {
                let selected = window.selected == Some(index);
                if ui.selectable_label(selected, record.code.clone()).clicked() {
                    window.selected = Some(index);
                }
                ui.label(record.description.clone());
                ui.label(if record.inactive {
                    "Inactive"
                } else {
                    "Active"
                });
                ui.end_row();
            }
        });
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut window.tab, index, *tab);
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
