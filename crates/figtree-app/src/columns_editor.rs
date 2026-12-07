//! The report Columns dialog (capture p-407, Payroll Journal).
//!
//! Every report opens the same dialog under its own name: the Columns tab lists
//! the columns the report can print, and the Fonts tab is a recorded gap.
use serde::{Deserialize, Serialize};

pub const TABS: [&str; 2] = ["Columns", "Fonts"];
pub const BREAK_LINK: &str = "What is a column break?";
pub const SHOW_ALL: &str = "All";
pub const SHOW_NONE: &str = "None";
pub const HEADINGS: [&str; 5] = ["Show", "Title", "Column", "Column Break", "Col #"];
pub const ORDER: &str = "Order Columns";
pub const MOVE_UP: &str = "Move Up";
pub const MOVE_DOWN: &str = "Move Down";
pub const BUTTONS: [&str; 5] = ["OK", "Cancel", "Apply", "Filters", "Help"];

/// The columns the captured Payroll Journal dialog offers, in its order.
pub const PAYROLL_JOURNAL_COLUMNS: [&str; 11] = [
    "Transaction Date",
    "Employee Name",
    "GL Account ID",
    "Transaction Reference",
    "Amount as DR/CR",
    "Employee ID",
    "Employee Address",
    "Social Security Number",
    "Masked Social Security Number",
    "GL Account Description",
    "Field Name",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnRow {
    pub show: bool,
    pub title: String,
    pub break_: bool,
    pub number: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnsEditor {
    /// The report's name, which is also the window's title.
    pub report: String,
    pub tab: usize,
    pub columns: Vec<ColumnRow>,
    pub chosen: usize,
    #[serde(skip)]
    pub ok_requested: bool,
    #[serde(skip)]
    pub cancel_requested: bool,
    #[serde(skip)]
    pub message: Option<String>,
}

impl Default for ColumnsEditor {
    fn default() -> Self {
        Self::for_report("", &[])
    }
}

impl ColumnsEditor {
    pub fn for_report(report: &str, titles: &[&str]) -> Self {
        let titles: Vec<String> = titles.iter().map(|title| title.to_string()).collect();
        let titles = if titles.is_empty() {
            PAYROLL_JOURNAL_COLUMNS
                .iter()
                .map(|title| title.to_string())
                .collect()
        } else {
            titles
        };
        let columns = titles
            .into_iter()
            .enumerate()
            .map(|(index, title)| ColumnRow {
                // The first five print by default, as the reference shows.
                show: index < 5,
                title,
                break_: false,
                number: index + 1,
            })
            .collect();
        Self {
            report: report.to_string(),
            tab: 0,
            columns,
            chosen: 0,
            ok_requested: false,
            cancel_requested: false,
            message: None,
        }
    }

    pub fn set_all(&mut self, show: bool) {
        for column in &mut self.columns {
            column.show = show;
        }
    }

    /// Moves the chosen column and renumbers the column numbers after it.
    pub fn move_up(&mut self) {
        if self.chosen > 0 {
            self.columns.swap(self.chosen, self.chosen - 1);
            self.chosen -= 1;
            self.renumber();
        }
    }

    pub fn move_down(&mut self) {
        if self.chosen + 1 < self.columns.len() {
            self.columns.swap(self.chosen, self.chosen + 1);
            self.chosen += 1;
            self.renumber();
        }
    }

    fn renumber(&mut self) {
        for (index, column) in self.columns.iter_mut().enumerate() {
            column.number = index + 1;
        }
    }
}

pub fn draw_columns_editor(ui: &mut egui::Ui, editor: &mut ColumnsEditor) {
    ui.horizontal(|ui| {
        for (index, tab) in TABS.iter().enumerate() {
            ui.selectable_value(&mut editor.tab, index, *tab);
        }
    });
    if editor.tab == 1 {
        ui.label("The Fonts tab is not built yet.");
        return;
    }
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Show:");
                if ui.link(SHOW_ALL).clicked() {
                    editor.set_all(true);
                }
                if ui.link(SHOW_NONE).clicked() {
                    editor.set_all(false);
                }
            });
            egui::Grid::new("column-rows")
                .num_columns(5)
                .striped(true)
                .show(ui, |ui| {
                    for heading in HEADINGS {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    let mut chosen = editor.chosen;
                    for (index, column) in editor.columns.iter_mut().enumerate() {
                        if ui.checkbox(&mut column.show, "").clicked() {
                            chosen = index;
                        }
                        if ui.text_edit_singleline(&mut column.title).clicked() {
                            chosen = index;
                        }
                        if ui.label(" ").clicked() {
                            chosen = index;
                        }
                        if ui.checkbox(&mut column.break_, "").clicked() {
                            chosen = index;
                        }
                        if ui.label(column.number.to_string()).clicked() {
                            chosen = index;
                        }
                        ui.end_row();
                    }
                    editor.chosen = chosen;
                });
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(ORDER);
                if ui
                    .add_enabled(editor.chosen > 0, egui::Button::new(MOVE_UP))
                    .clicked()
                {
                    editor.move_up();
                }
                if ui
                    .add_enabled(
                        editor.chosen + 1 < editor.columns.len(),
                        egui::Button::new(MOVE_DOWN),
                    )
                    .clicked()
                {
                    editor.move_down();
                }
            });
        });
    });
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        for label in BUTTONS.iter().rev() {
            match *label {
                "OK" => {
                    if ui.button(*label).clicked() {
                        editor.ok_requested = true;
                    }
                }
                "Cancel" => {
                    if ui.button(*label).clicked() {
                        editor.cancel_requested = true;
                    }
                }
                "Apply" => {
                    let _ = ui.add_enabled(false, egui::Button::new(*label));
                }
                _ => {
                    let _ = ui.button(*label);
                }
            }
        }
    });
    if let Some(message) = &editor.message {
        ui.label(message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_editor_opens_with_the_reference_columns_and_the_first_five_ticked() {
        let editor = ColumnsEditor::for_report("Payroll Journal", &[]);
        assert_eq!(editor.columns.len(), PAYROLL_JOURNAL_COLUMNS.len());
        assert_eq!(editor.columns[0].title, "Transaction Date");
        assert!(editor.columns[4].show);
        assert!(!editor.columns[5].show);
        assert_eq!(editor.columns[10].number, 11);
    }

    #[test]
    fn moving_a_column_renumbers_the_list() {
        let mut editor = ColumnsEditor::for_report("Payroll Journal", &[]);
        editor.chosen = 2;
        editor.move_up();
        assert_eq!(editor.chosen, 1);
        assert_eq!(editor.columns[1].title, "GL Account ID");
        assert_eq!(editor.columns[1].number, 2);
        editor.move_down();
        assert_eq!(editor.columns[2].title, "GL Account ID");
    }
}
