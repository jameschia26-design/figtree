//! Labor Distribution to Jobs: Payroll Entry's Jobs button opens it (capture
//! p-406). Salary is split across jobs above, and what is left over is listed
//! below, with the check's total across both boxes.

/// One row of the upper box: the job, its salary field and the amount.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobRow {
    pub job: String,
    pub salary_field: String,
    pub amount: String,
}

/// One row of the lower box: a salary field that is not assigned to a job.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldRow {
    pub salary_field: String,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaborDistribution {
    pub jobs: Vec<JobRow>,
    pub unassigned: Vec<FieldRow>,
    pub ok_requested: bool,
    pub cancel_requested: bool,
}

impl Default for LaborDistribution {
    fn default() -> Self {
        Self {
            // The capture shows five job rows and three salary-field rows.
            jobs: vec![JobRow::default(); 5],
            unassigned: vec![FieldRow::default(); 3],
            ok_requested: false,
            cancel_requested: false,
        }
    }
}

impl LaborDistribution {
    /// What the upper box has been given, in cents.
    pub fn assigned(&self) -> figtree_core::money::Cents {
        self.jobs
            .iter()
            .map(|row| {
                figtree_core::money::Cents::from_str_amount(row.amount.trim())
                    .unwrap_or(figtree_core::money::Cents::ZERO)
            })
            .fold(figtree_core::money::Cents::ZERO, |sum, value| sum + value)
    }

    /// What is left for the fields that no job took, in cents.
    pub fn unassigned(&self) -> figtree_core::money::Cents {
        self.unassigned
            .iter()
            .map(|row| {
                figtree_core::money::Cents::from_str_amount(row.amount.trim())
                    .unwrap_or(figtree_core::money::Cents::ZERO)
            })
            .fold(figtree_core::money::Cents::ZERO, |sum, value| sum + value)
    }

    /// The check's total: both boxes together.
    pub fn total(&self) -> figtree_core::money::Cents {
        self.assigned() + self.unassigned()
    }
}

pub fn draw_labor(ui: &mut egui::Ui, form: &mut LaborDistribution) {
    ui.horizontal(|ui| {
        if ui.button("Cancel").clicked() {
            form.cancel_requested = true;
        }
        if ui.button("OK").clicked() {
            form.ok_requested = true;
        }
        for caption in ["Row", "Help"] {
            let _ = ui.button(caption);
        }
    });
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label("Salary Assigned to Jobs");
        egui::Grid::new("labor-jobs").num_columns(3).show(ui, |ui| {
            for heading in ["Job", "Salary Field", "Amount"] {
                ui.strong(heading);
            }
            ui.end_row();
            for row in &mut form.jobs {
                ui.add(egui::TextEdit::singleline(&mut row.job).desired_width(150.0));
                ui.add(egui::TextEdit::singleline(&mut row.salary_field).desired_width(120.0));
                ui.add(egui::TextEdit::singleline(&mut row.amount).desired_width(70.0));
                ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace(form.assigned().display());
                ui.label("Total Assigned");
            });
        });
    });
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label("Salary Not Assigned to Jobs");
        egui::Grid::new("labor-fields")
            .num_columns(2)
            .show(ui, |ui| {
                for heading in ["Salary Field", "Amount"] {
                    ui.strong(heading);
                }
                ui.end_row();
                for row in &mut form.unassigned {
                    ui.add_enabled(
                        false,
                        egui::TextEdit::singleline(&mut row.salary_field).desired_width(150.0),
                    );
                    ui.add_enabled(
                        false,
                        egui::TextEdit::singleline(&mut row.amount).desired_width(70.0),
                    );
                    ui.end_row();
                }
            });
        for (label, value) in [
            ("Total Unassigned", form.unassigned()),
            ("Total for check", form.total()),
        ] {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.monospace(value.display());
                    ui.label(label);
                });
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boxes_add_up() {
        let mut form = LaborDistribution::default();
        form.jobs[0].amount = "100.00".into();
        form.jobs[1].amount = "50.00".into();
        form.unassigned[0].amount = "25.00".into();
        // The window prints plain amounts, as the capture does.
        assert_eq!(form.assigned().display(), "150.00");
        assert_eq!(form.unassigned().display(), "25.00");
        assert_eq!(form.total().display(), "175.00");
    }

    #[test]
    fn the_capture_has_five_job_rows_and_three_field_rows() {
        let form = LaborDistribution::default();
        assert_eq!(form.jobs.len(), 5);
        assert_eq!(form.unassigned.len(), 3);
    }
}
