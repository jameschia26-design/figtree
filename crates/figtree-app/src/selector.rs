//! Reports & Forms: the Select a Report or Form window.
//!
//! The category list and every report name under it come from
//! `spec/reports.json`, which was read off the reference's own window
//! (captures p-175..p-186). A report whose builder exists opens; the rest say so
//! plainly rather than pretending to print.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ReportCatalogue {
    pub categories: std::collections::BTreeMap<String, Vec<String>>,
    pub category_order: Vec<String>,
    /// The heading a category prints above its list, where the reference shows
    /// one. Report Groups carries "Report Groups: Customized Groups of Reports"
    /// (capture p-56).
    #[serde(default)]
    pub category_titles: std::collections::BTreeMap<String, String>,
    /// What the reference prints beside each report name (capture p-373).
    #[serde(default)]
    pub descriptions: std::collections::BTreeMap<String, String>,
}

impl SelectorState {
    /// True when the left list is the Report Groups category, where Delete,
    /// Group and Edit wait for a group to be chosen.
    pub fn category_is_group_list(&self, catalogue: &ReportCatalogue) -> bool {
        catalogue
            .categories()
            .get(self.category)
            .map(|name| name.as_str() == "Report Groups")
            .unwrap_or(false)
    }
}

impl ReportCatalogue {
    /// Reads the captured catalogue; anything unreadable leaves an empty list,
    /// never an invented report.
    pub fn from_json(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }

    pub fn categories(&self) -> Vec<&String> {
        if self.category_order.is_empty() {
            self.categories.keys().collect()
        } else {
            self.category_order
                .iter()
                .filter(|name| self.categories.contains_key(*name))
                .collect()
        }
    }

    pub fn reports(&self, category: &str) -> Vec<String> {
        self.categories.get(category).cloned().unwrap_or_default()
    }

    pub fn title(&self, category: &str) -> Option<&String> {
        self.category_titles.get(category)
    }

    pub fn description(&self, report: &str) -> Option<&String> {
        self.descriptions.get(report)
    }
}

/// The Form Types the Forms tab shows, in the reference's own order (capture
/// p-355). Each FRM from the install CD falls under exactly one of these.
pub const FORM_TYPES: [&str; 10] = [
    "Invoices and Packing Slips",
    "Checks",
    "Payroll Checks",
    "Credit Memos",
    "Customer Labels and Letters",
    "Customer Statements",
    "Employee Labels and Letters",
    "Receipts and Deposits",
    "Tax Forms",
    "Vendor Labels and Letters",
];

/// The Form Types entry one extracted form belongs to.
pub fn form_type_of(form_type: &str) -> &'static str {
    let name = form_type.to_ascii_lowercase();
    if name.contains("employee labels") {
        "Employee Labels and Letters"
    } else if name.contains("vendor labels") {
        "Vendor Labels and Letters"
    } else if name.contains("customer labels") || name.starts_with("overdue") {
        "Customer Labels and Letters"
    } else if name.contains("statement") {
        "Customer Statements"
    } else if name.contains("deposit") {
        "Receipts and Deposits"
    } else if name.contains("credit memo") {
        "Credit Memos"
    } else if name.contains("payroll") {
        "Payroll Checks"
    } else if name.starts_with("ocr") || name.contains("check") {
        "Checks"
    } else if name.contains("tax") {
        "Tax Forms"
    } else {
        "Invoices and Packing Slips"
    }
}

/// The Forms tab's list, read from `spec/forms.json` (the FRM files on the
/// install CD). The reference groups these by form type; so does this list.
#[derive(Debug, Clone, Default)]
pub struct FormCatalogue {
    pub types: std::collections::BTreeMap<String, Vec<FormEntry>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormEntry {
    /// The form's own name, which is what the Forms list shows (capture p-385).
    pub name: String,
    pub file: String,
    pub description: String,
}

impl FormCatalogue {
    /// Reads the extracted forms; anything unreadable leaves the list empty
    /// rather than inventing a form.
    pub fn from_json(text: &str) -> Self {
        let raw: std::collections::BTreeMap<String, serde_json::Value> =
            serde_json::from_str(text).unwrap_or_default();
        let mut types: std::collections::BTreeMap<String, Vec<FormEntry>> =
            std::collections::BTreeMap::new();
        for (file, value) in raw {
            let form_type = value
                .get("form_type")
                .and_then(|v| v.as_str())
                .unwrap_or("Other Forms")
                .to_string();
            let description = value
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            types.entry(form_type.clone()).or_default().push(FormEntry {
                name: form_type,
                file,
                description,
            });
        }
        for entries in types.values_mut() {
            entries.sort_by(|a, b| a.file.cmp(&b.file));
        }
        Self { types }
    }

    /// The form types in the order the window shows them: alphabetical, so the
    /// chosen index means the same thing between frames.
    pub fn type_names(&self) -> Vec<&'static str> {
        FORM_TYPES.to_vec()
    }

    /// Every form whose extracted type falls under `form_type`.
    pub fn forms(&self, form_type: &str) -> Vec<FormEntry> {
        let mut entries: Vec<FormEntry> = self
            .types
            .iter()
            .filter(|(kind, _)| form_type_of(kind) == form_type)
            .flat_map(|(_, entries)| entries.clone())
            .collect();
        entries.sort_by(|a, b| a.file.cmp(&b.file));
        entries
    }
}

/// The window's own state: which category and which report are chosen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectorState {
    pub category: usize,
    pub report: usize,
    /// The Forms tab keeps its own two choices.
    pub form_type: usize,
    pub form: usize,
    pub message: Option<String>,
    pub display_requested: bool,
    pub options_requested: bool,
    pub forms_tab: bool,
    /// The Columns button asks for the report's Columns dialog (capture p-407).
    pub columns_requested: bool,
    /// Set once the Crystal Reports warning has been shown for this window.
    pub crystal_notice_shown: bool,
    /// The Copy button asks for the copy window (capture p-654).
    pub copy_requested: bool,
    /// The Group button asks for the Report Groups editor (pawlegacy.dll:155).
    pub group_requested: bool,
}

impl SelectorState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the chosen report within the current category.
    pub fn step(&mut self, forward: bool, count: usize) {
        if count == 0 {
            self.report = 0;
            return;
        }
        self.report = if forward {
            (self.report + 1) % count
        } else {
            (self.report + count - 1) % count
        };
    }
}

/// Draws the window: tabs, the category list down the left and the reports with
/// their one-line descriptions down the right.
pub fn draw_forms(ui: &mut egui::Ui, forms: &FormCatalogue, state: &mut SelectorState) {
    let types = forms.type_names();
    if types.is_empty() {
        ui.horizontal(|ui| {
            ui.label("Form Types:");
            ui.label("No forms are installed for this company.");
        });
        return;
    }
    // Three fixed boxes, side by side, as the reference draws them (p-49).
    ui.set_min_width(740.0);
    let mut chosen_type = state.form_type.min(types.len() - 1);
    let mut chosen_form = state.form;
    let column = |ui: &mut egui::Ui, width: f32, draw: &mut dyn FnMut(&mut egui::Ui)| {
        ui.allocate_ui_with_layout(
            egui::vec2(width, 200.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_size(egui::vec2(width - 18.0, 186.0));
                    draw(ui);
                });
            },
        );
    };
    egui::ScrollArea::horizontal()
        .id_salt("forms-columns")
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                column(ui, 220.0, &mut |ui| {
                    ui.strong("Form Types:");
                    egui::ScrollArea::vertical()
                        .id_salt("form-types")
                        .max_height(170.0)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                for (index, name) in types.iter().enumerate() {
                                    if index == 3 {
                                        ui.separator();
                                    }
                                    if ui.selectable_label(chosen_type == index, *name).clicked() {
                                        chosen_type = index;
                                        chosen_form = 0;
                                    }
                                }
                            });
                        });
                });
                let type_name: &str = types[chosen_type];
                column(ui, 240.0, &mut |ui| {
                    ui.horizontal(|ui| {
                        ui.strong("Forms:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Only the letter types offer a new template (p-49).
                            if type_name.contains("Letters") {
                                let _ = ui.link(NEW_LETTER_TEMPLATE);
                            }
                        });
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("form-entries")
                        .max_height(170.0)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                for (index, entry) in forms.forms(type_name).iter().enumerate() {
                                    if ui
                                        .selectable_label(chosen_form == index, entry.name.as_str())
                                        .clicked()
                                    {
                                        chosen_form = index;
                                    }
                                }
                            });
                        });
                });
                column(ui, 260.0, &mut |ui| {
                    ui.strong("Description:");
                    let chosen = forms.forms(type_name);
                    if let Some(entry) = chosen.get(chosen_form.min(chosen.len().saturating_sub(1)))
                    {
                        ui.add(egui::Label::new(entry.description.clone()).wrap());
                    }
                    ui.separator();
                    let _ = ui.link(ORDER_FORMS);
                    ui.label(FORM_NOTE);
                    ui.horizontal(|ui| {
                        for label in PREVIEW_BUTTONS {
                            let _ = ui.button(label);
                        }
                    });
                    // The letter and Crystal actions the window carries
                    // (pawlegacy.dll:431, capture p-49).
                    ui.horizontal(|ui| {
                        for label in ["Print Preview", "Send Letter", "Edit Letter Template"] {
                            let _ = ui.button(label);
                        }
                    });
                    let _ = ui.button(CRYSTAL_VERIFY);
                });
            });
        });
    state.form_type = chosen_type;
    state.form = chosen_form;
}

/// The link above the Forms list (capture p-49).
pub const NEW_LETTER_TEMPLATE: &str = "New Letter Template";

/// What the Description box says about a chosen form.
pub const FORM_NOTE: &str = "The form is laid out when it is printed.";

/// The link under the description (capture p-385), rebranded.
pub const ORDER_FORMS: &str = "Order Figtree Checks and Forms";

/// The two buttons under the form preview (capture p-385).
pub const PREVIEW_BUTTONS: [&str; 2] = ["Preview and Print", "Customize"];

/// The window's toolbar, in the reference's order (capture p-56).
/// The Reports tab's toolbar (capture p-368).
pub const TOOLBAR: [&str; 12] = [
    "Close", "Delete", "Group", "Print", "Display", "Options", "Columns", "Fonts", "Send To",
    "Styles", "Copy", "Help",
];

/// The Forms tab carries a shorter toolbar (capture p-49).
pub const FORMS_TOOLBAR: [&str; 4] = ["Close", "Delete", "Copy", "Help"];

/// Entries the reference greys when no report group is selected (p-368).
pub const GROUP_ENTRIES_NEED_A_GROUP: [&str; 2] = ["Delete", "Group"];

/// Entries the reference greys on the Report Groups list (capture p-385b).
pub const GROUP_LIST_GREYED: [&str; 2] = ["Columns", "Fonts"];

/// The Financial Statements list swaps Columns and Fonts for Design (p-378).
pub const FINANCIAL_STATEMENTS_TOOLBAR: [&str; 11] = [
    "Close", "Delete", "Group", "Print", "Display", "Options", "Design", "Send To", "Styles",
    "Copy", "Help",
];

/// The Crystal Reports list drops Options and Columns (p-383).
pub const CRYSTAL_TOOLBAR: [&str; 10] = [
    "Close", "Delete", "Group", "Print", "Display", "Design", "Send To", "Styles", "Copy", "Help",
];

/// What the reference says when the Crystal Reports list is opened (p-383).
pub const CRYSTAL_NOTICE: &str = "If you have recently upgraded or added new reports you may need to update some of your Crystal reports. Click Verify Crystal Reports on the Select a Report window to see if any of your reports need to be updated. Depending on the number of reports, this process may take several minutes.";
pub const CRYSTAL_VERIFY: &str = "Verify Crystal Reports";
/// What the reference answers when a v2008 report is displayed (p-531).
pub const CRYSTAL_SECURITY_REFUSAL: &str = "Your security settings do not allow the action you are trying in this area. Click help for more information.";

/// True when the reference greys this toolbar entry.
pub fn entry_greyed(label: &str, group_list: bool) -> bool {
    group_list
        && (GROUP_ENTRIES_NEED_A_GROUP.contains(&label) || GROUP_LIST_GREYED.contains(&label))
}

/// The toolbar a report category carries.
pub fn toolbar_for(category: &str) -> Vec<&'static str> {
    match category {
        "Financial Statements" => FINANCIAL_STATEMENTS_TOOLBAR.to_vec(),
        "Crystal Reports" => CRYSTAL_TOOLBAR.to_vec(),
        _ => TOOLBAR.to_vec(),
    }
}

pub fn draw(
    ui: &mut egui::Ui,
    catalogue: &ReportCatalogue,
    forms: &FormCatalogue,
    state: &mut SelectorState,
) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut state.forms_tab, false, "Reports");
        ui.selectable_value(&mut state.forms_tab, true, "Forms");
    });
    ui.separator();
    ui.horizontal(|ui| {
        let category = if state.forms_tab {
            String::new()
        } else {
            catalogue
                .categories()
                .get(state.category)
                .map(|name| name.to_string())
                .unwrap_or_default()
        };
        let buttons: Vec<&str> = if state.forms_tab {
            FORMS_TOOLBAR.to_vec()
        } else {
            toolbar_for(&category)
        };
        for label in buttons {
            let group_list = !state.forms_tab && state.category_is_group_list(catalogue);
            let response =
                ui.add_enabled(!entry_greyed(label, group_list), egui::Button::new(label));
            if response.clicked() && label == "Columns" && !state.forms_tab {
                state.columns_requested = true;
            }
            if response.clicked() && label == "Copy" {
                state.copy_requested = true;
            }
            if response.clicked() && label == "Group" && !state.forms_tab {
                state.group_requested = true;
            }
        }
    });
    if state.forms_tab {
        draw_forms(ui, forms, state);
        return;
    }
    let categories = catalogue.categories();
    if categories.is_empty() {
        ui.label("The report list is not available.");
        return;
    }
    let category = categories[state.category.min(categories.len() - 1)].clone();
    egui::SidePanel::left("report-categories")
        .resizable(false)
        .default_width(180.0)
        .show_inside(ui, |ui| {
            for (index, name) in categories.iter().enumerate() {
                if ui
                    .selectable_label(state.category == index, name.as_str())
                    .clicked()
                {
                    state.category = index;
                    state.report = 0;
                }
            }
        });
    let reports = catalogue.reports(&category);
    if reports.is_empty() {
        // An empty category (Report Groups with no groups) shows its heading
        // over one blank pane, not the two-column report view (capture p-386).
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(560.0, 320.0));
            if let Some(title) = catalogue.title(&category) {
                ui.label(title.clone());
            }
        });
        if let Some(message) = &state.message {
            ui.separator();
            ui.label(message.as_str());
        }
        return;
    }
    if let Some(title) = catalogue.title(&category) {
        ui.label(title.clone());
    }
    // The reference keeps report names and their descriptions in separate
    // panes (capture p-55): names in a narrow column, description on the right.
    egui::SidePanel::left("report-rows")
        .resizable(false)
        .default_width(230.0)
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (index, name) in reports.iter().enumerate() {
                    if ui
                        .selectable_label(state.report == index, name.as_str())
                        .clicked()
                    {
                        state.report = index;
                    }
                }
            });
        });
    let chosen = reports.get(state.report.min(reports.len().saturating_sub(1)));
    egui::ScrollArea::vertical().show(ui, |ui| {
        if let Some(description) = chosen.and_then(|name| catalogue.description(name)) {
            ui.label(description);
        }
    });
    if let Some(message) = &state.message {
        ui.separator();
        ui.label(message.as_str());
    }
    ui.horizontal(|ui| {
        if ui.button("Display").clicked() {
            state.display_requested = true;
        }
        if ui.button("Options").clicked() {
            state.options_requested = true;
        }
        if ui.button("Close").clicked() {
            state.message = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_group_list_greys_columns_and_fonts() {
        assert!(entry_greyed("Columns", true));
        assert!(entry_greyed("Fonts", true));
        assert!(entry_greyed("Delete", true));
        assert!(!entry_greyed("Columns", false));
        assert!(!entry_greyed("Print", true));
    }

    const SPEC: &str = r#"{
      "categories": {
        "Accounts Payable": ["Aged Payables", "Purchase Journal"],
        "General Ledger": ["General Ledger Trial Balance"]
      },
      "category_order": ["General Ledger", "Accounts Payable"]
    }"#;

    #[test]
    fn the_catalogue_keeps_the_captured_order() {
        let catalogue = ReportCatalogue::from_json(SPEC);
        assert_eq!(
            catalogue.categories(),
            vec!["General Ledger", "Accounts Payable"]
        );
        assert_eq!(
            catalogue.reports("Accounts Payable"),
            vec!["Aged Payables".to_string(), "Purchase Journal".to_string()]
        );
    }

    #[test]
    fn an_unreadable_catalogue_yields_no_reports() {
        let catalogue = ReportCatalogue::from_json("not json");
        assert!(catalogue.categories().is_empty());
        assert!(catalogue.reports("Accounts Payable").is_empty());
    }

    #[test]
    fn stepping_wraps_at_both_ends() {
        let mut state = SelectorState::new();
        state.step(true, 3);
        assert_eq!(state.report, 1);
        state.step(false, 3);
        state.step(false, 3);
        assert_eq!(state.report, 2);
        state.step(false, 0);
        assert_eq!(state.report, 0);
    }
}

#[cfg(test)]
mod form_tests {
    use super::*;

    const FORMS: &str = r#"{
      "AAA.FRM": {"form_type": "Vendor Labels and Letters", "description": "Vendor label"},
      "BBB.FRM": {"form_type": "Vendor Labels and Letters", "description": "Vendor letter"},
      "CCC.FRM": {"form_type": "Tax Forms", "description": "Tax form"}
    }"#;

    #[test]
    fn the_forms_tab_groups_by_the_reference_form_types() {
        let forms = FormCatalogue::from_json(FORMS);
        // The window always shows the reference's ten Form Types, in its order.
        assert_eq!(forms.type_names(), FORM_TYPES.to_vec());
        let letters = forms.forms("Vendor Labels and Letters");
        assert_eq!(letters.len(), 2);
        assert_eq!(letters[0].file, "AAA.FRM");
        assert_eq!(letters[1].description, "Vendor letter");
        assert_eq!(forms.forms("Tax Forms").len(), 1);
    }

    #[test]
    fn an_unreadable_forms_list_leaves_every_type_empty() {
        let forms = FormCatalogue::from_json("not json");
        for name in FORM_TYPES {
            assert!(forms.forms(name).is_empty(), "{name} invented a form");
        }
    }

    #[test]
    fn every_extracted_form_lands_under_one_of_the_reference_types() {
        for kind in [
            "Invoice",
            "Checks OCR",
            "Payroll Checks",
            "Credit Memo",
            "Customer Labels 1 x 10",
            "Statement",
            "Employee Labels 3 x 10",
            "Deposit Ticket",
            "Tax Forms",
            "Vendor Labels Continuous",
            "Overdue 31-60 Days - Medium",
        ] {
            assert!(FORM_TYPES.contains(&form_type_of(kind)), "{kind}");
        }
    }
}
