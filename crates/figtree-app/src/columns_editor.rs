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
pub const STYLE_LABEL: &str = "Style:";
pub const STYLE_OPTIONS: [&str; 1] = ["<Standard> Professional"];
pub const FONT_HEADINGS: [&str; 3] = ["Show", "Section", "Font Detail"];
/// The sections the Fonts tab lists, with the font each opens with (p-410).
/// The Fonts tab as capture p-651 shows it: section, its font line, and whether
/// the Show box carries a tick.
pub const FONT_SECTIONS: [(&str, &str, bool); 8] = [
    (
        "Report Print Date",
        "Arial, 8pt, Bold, Black, Western",
        false,
    ),
    ("Company Name", "Arial, 12pt, Bold, Black, Western", false),
    ("Title 1", "Arial, 11pt, Bold, Black, Western", true),
    ("Title 2", "Arial, 11pt, Bold, Black, Western", true),
    ("Filter Settings", "Arial, 8pt, Black, Western", true),
    ("Field Titles", "Arial, 9pt, Bold, Black, Western", true),
    ("Report Data", "Arial, 9pt, Black, Western", true),
    ("Report Totals", "Arial, 9pt, Bold, Black, Western", true),
];
pub const TITLE1_LABEL: &str = "Title 1 Report Label:";
pub const TITLE2_LABEL: &str = "Title 2 Report Label:";
pub const INSERT: &str = "Insert";
pub const TITLE2_DEFAULT: &str = "$asofdate$";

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
    /// The Title column's own checkbox: whether the heading prints.
    pub title_shown: bool,
    pub title: String,
    pub break_: bool,
    pub number: usize,
    /// The row is drawn greyed because the report fixes it (capture p-650).
    #[serde(default)]
    pub greyed: bool,
}

/// The General Ledger report's column list as capture p-650 shows it: name,
/// Show tick, Title tick, Column Break tick, Col # and whether the row is greyed.
pub const GENERAL_LEDGER_COLUMNS: [(&str, bool, bool, bool, usize, bool); 11] = [
    ("General Ledger Account ID", true, true, false, 1, false),
    ("GL Account Description", true, true, true, 1, true),
    ("Transaction Date", true, true, true, 2, false),
    ("Transaction Reference", false, true, true, 3, true),
    ("Journal Name", true, true, true, 4, false),
    ("Transaction Description", true, true, true, 5, false),
    ("Transaction Amount as DR/CR", true, true, true, 6, false),
    ("Balance", true, true, true, 7, true),
    ("Job ID", false, true, true, 0, true),
    ("Transaction Amount", false, true, true, 0, true),
    ("Customer ID", false, true, true, 0, true),
];

impl ColumnsEditor {
    /// The General Ledger report's dialog, as the capture opens it.
    pub fn general_ledger() -> Self {
        let mut editor = Self::for_report("General Ledger", &[]);
        editor.columns = GENERAL_LEDGER_COLUMNS
            .iter()
            .map(|(name, show, title, break_, number, greyed)| ColumnRow {
                show: *show,
                title_shown: *title,
                title: (*name).to_string(),
                break_: *break_,
                number: *number,
                greyed: *greyed,
            })
            .collect();
        editor.chosen = 0;
        editor
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnsEditor {
    /// The report's name, which is also the window's title.
    pub report: String,
    pub tab: usize,
    pub columns: Vec<ColumnRow>,
    pub chosen: usize,
    /// The Fonts tab's tick per section, in `FONT_SECTIONS` order.
    pub font_shown: Vec<bool>,
    pub style: usize,
    pub title1: String,
    pub title2: String,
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
                title_shown: true,
                title,
                break_: false,
                number: index + 1,
                greyed: false,
            })
            .collect();
        Self {
            report: report.to_string(),
            tab: 0,
            columns,
            chosen: 0,
            font_shown: FONT_SECTIONS.iter().map(|(_, _, shown)| *shown).collect(),
            style: 0,
            title1: report.to_string(),
            title2: TITLE2_DEFAULT.to_string(),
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
        draw_fonts(ui, editor);
        return;
    }
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 18.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            let _ = ui.link(BREAK_LINK);
        },
    );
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
            egui::ScrollArea::vertical()
                .max_height(240.0)
                .show(ui, |ui| {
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
                                let mut hit = false;
                                hit |= ui.checkbox(&mut column.show, "").clicked();
                                hit |= ui
                                    .checkbox(&mut column.title_shown, &column.title)
                                    .clicked();
                                let enabled = index == chosen;
                                if ui
                                    .add_enabled(enabled, egui::Button::new("\u{25BC}"))
                                    .clicked()
                                {
                                    hit = true;
                                }
                                // Only the first row's break is editable; the rest
                                // are greyed ticks, as the reference shows.
                                hit |= ui
                                    .add_enabled(
                                        index == 0,
                                        egui::Checkbox::new(&mut column.break_, ""),
                                    )
                                    .clicked();
                                hit |= ui.label(column.number.to_string()).clicked();
                                if hit {
                                    chosen = index;
                                }
                                ui.end_row();
                            }
                            editor.chosen = chosen;
                        });
                });
        });
        ui.vertical(|ui| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(format!("{ORDER}:"));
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
            for label in BUTTONS {
                match label {
                    "OK" => {
                        if ui
                            .add_sized([74.0, 20.0], egui::Button::new(label))
                            .clicked()
                        {
                            editor.ok_requested = true;
                        }
                    }
                    "Cancel" => {
                        if ui
                            .add_sized([74.0, 20.0], egui::Button::new(label))
                            .clicked()
                        {
                            editor.cancel_requested = true;
                        }
                    }
                    "Apply" => {
                        let _ = ui.add_enabled(
                            false,
                            egui::Button::new(label).min_size(egui::vec2(74.0, 20.0)),
                        );
                    }
                    _ => {
                        let _ = ui.add_sized([74.0, 20.0], egui::Button::new(label));
                    }
                }
            }
        });
    });
    if let Some(message) = &editor.message {
        ui.label(message.clone());
    }
}

/// The Fonts tab (capture p-410).
fn draw_fonts(ui: &mut egui::Ui, editor: &mut ColumnsEditor) {
    ui.horizontal(|ui| {
        ui.label(STYLE_LABEL);
        egui::ComboBox::from_id_salt("font-style")
            .selected_text(STYLE_OPTIONS[editor.style.min(STYLE_OPTIONS.len() - 1)])
            .show_ui(ui, |ui| {
                for (index, option) in STYLE_OPTIONS.iter().enumerate() {
                    ui.selectable_value(&mut editor.style, index, *option);
                }
            });
    });
    ui.horizontal_top(|ui| {
        egui::Grid::new("font-sections")
            .num_columns(4)
            .striped(true)
            .show(ui, |ui| {
                for heading in FONT_HEADINGS {
                    ui.strong(heading);
                }
                ui.label("");
                ui.end_row();
                if editor.font_shown.len() < FONT_SECTIONS.len() {
                    editor.font_shown = FONT_SECTIONS.iter().map(|(_, _, s)| *s).collect();
                }
                for (index, (section, detail, _)) in FONT_SECTIONS.iter().enumerate() {
                    ui.checkbox(&mut editor.font_shown[index], "");
                    ui.label(*section);
                    ui.label(*detail);
                    let _ = ui.button("A");
                    ui.end_row();
                }
            });
        ui.vertical(|ui| {
            for label in BUTTONS {
                let _ = ui.add_sized([74.0, 20.0], egui::Button::new(label));
            }
        });
    });
    ui.horizontal(|ui| {
        ui.label(TITLE1_LABEL);
        ui.add(egui::TextEdit::singleline(&mut editor.title1).desired_width(300.0));
        let _ = ui.button(INSERT);
    });
    ui.horizontal(|ui| {
        ui.label(TITLE2_LABEL);
        ui.add(egui::TextEdit::singleline(&mut editor.title2).desired_width(300.0));
        let _ = ui.button(INSERT);
    });
}

#[test]
fn the_general_ledger_column_list_is_the_captured_one() {
    let editor = ColumnsEditor::general_ledger();
    assert_eq!(editor.columns.len(), 11);
    assert_eq!(editor.columns[0].title, "General Ledger Account ID");
    assert!(editor.columns[0].show);
    assert!(
        !editor.columns[0].break_,
        "the first column carries no break"
    );
    assert_eq!(editor.columns[0].number, 1);
    assert_eq!(
        editor.columns[1].number, 1,
        "both halves of account ID print as 1"
    );
    assert!(editor.columns[1].greyed);
    assert!(
        !editor.columns[3].show,
        "Transaction Reference starts hidden"
    );
    assert_eq!(editor.columns[7].title, "Balance");
    assert_eq!(editor.columns[7].number, 7);
    assert_eq!(editor.columns[10].title, "Customer ID");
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
        assert!(editor.columns[0].title_shown);
        assert!(!editor.font_shown[0], "report print date starts unticked");
        assert!(
            !editor.font_shown[1],
            "company name starts unticked (p-651)"
        );
        assert!(editor.font_shown[4], "filter settings starts ticked");
        assert_eq!(
            FONT_SECTIONS[4].1, "Arial, 8pt, Black, Western",
            "p-651 prints the filter settings line at 8pt, not bold",
        );
        assert_eq!(editor.title2, "$asofdate$");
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
