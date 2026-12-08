//! Page Setup (capture p-652, opened from a report's Modify Report window).
//!
//! The window shows a preview, the Paper group with its size and source, the
//! Orientation pair, the Margins group in inches, and OK / Cancel / Printer.
//! Capture p-652 is the General Ledger report's own dialog: Letter paper, Default
//! bin, Portrait selected, left 0.733, right 0.483, top and bottom 0.25 with the
//! two vertical margins greyed because that report fixes them.

pub const TITLE: &str = "Page Setup";
pub const PAPER_GROUP: &str = "Paper";
pub const SIZE_LABEL: &str = "Size:";
pub const SOURCE_LABEL: &str = "Source:";
pub const ORIENTATION_GROUP: &str = "Orientation";
pub const MARGINS_GROUP: &str = "Margins (inches)";
pub const LEFT: &str = "Left:";
pub const RIGHT: &str = "Right:";
pub const TOP: &str = "Top:";
pub const BOTTOM: &str = "Bottom:";
pub const BUTTONS: [&str; 3] = ["OK", "Cancel", "Printer..."];

pub const PAGE_SETUP_LINK: &str = "Page Setup";

/// Draw the window. Every box is shown; the two vertical margins follow
/// `vertical_editable`, which is how the reference greys them.
pub fn draw_page_setup(ui: &mut egui::Ui, setup: &mut PageSetup) {
    ui.group(|ui| {
        ui.label(PAPER_GROUP);
        ui.horizontal(|ui| {
            ui.label(SIZE_LABEL);
            egui::ComboBox::from_id_salt("page-size")
                .selected_text(setup.size.clone())
                .show_ui(ui, |ui| {
                    for size in ["Letter", "Legal", "A4"] {
                        ui.selectable_value(&mut setup.size, size.to_string(), size);
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(SOURCE_LABEL);
            egui::ComboBox::from_id_salt("page-source")
                .selected_text(setup.source.clone())
                .show_ui(ui, |ui| {
                    for source in ["Default bin", "Manual feed"] {
                        ui.selectable_value(&mut setup.source, source.to_string(), source);
                    }
                });
        });
    });
    ui.group(|ui| {
        ui.label(ORIENTATION_GROUP);
        ui.radio_value(&mut setup.orientation, 0, "Portrait");
        ui.radio_value(&mut setup.orientation, 1, "Landscape");
    });
    ui.group(|ui| {
        ui.label(MARGINS_GROUP);
        ui.horizontal(|ui| {
            ui.label(LEFT);
            ui.text_edit_singleline(&mut setup.left);
            ui.label(RIGHT);
            ui.text_edit_singleline(&mut setup.right);
        });
        ui.horizontal(|ui| {
            ui.label(TOP);
            ui.add_enabled(
                setup.vertical_editable,
                egui::TextEdit::singleline(&mut setup.top),
            );
            ui.label(BOTTOM);
            ui.add_enabled(
                setup.vertical_editable,
                egui::TextEdit::singleline(&mut setup.bottom),
            );
        });
    });
    ui.horizontal(|ui| {
        for label in BUTTONS {
            let _ = ui.button(label);
        }
    });
}

/// The dialog as the capture opens it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageSetup {
    pub size: String,
    pub source: String,
    /// 0 portrait, 1 landscape.
    pub orientation: usize,
    /// Margins as typed, in inches: three decimals each in the reference.
    pub left: String,
    pub right: String,
    pub top: String,
    pub bottom: String,
    /// Whether the two vertical margins are editable; the ledger report fixes them.
    pub vertical_editable: bool,
}

impl Default for PageSetup {
    fn default() -> Self {
        Self::ledger()
    }
}

impl PageSetup {
    /// The General Ledger report's dialog, exactly as p-652 shows it.
    pub fn ledger() -> Self {
        Self {
            size: "Letter".to_string(),
            source: "Default bin".to_string(),
            orientation: 0,
            left: "0.733".to_string(),
            right: "0.483".to_string(),
            top: "0.25".to_string(),
            bottom: "0.25".to_string(),
            vertical_editable: false,
        }
    }

    /// The four margins in thousandths of an inch, which is how the printed
    /// figure is kept without a float anywhere near it.
    pub fn margins_thousandths(&self) -> Option<(i64, i64, i64, i64)> {
        Some((
            inches(&self.left)?,
            inches(&self.right)?,
            inches(&self.top)?,
            inches(&self.bottom)?,
        ))
    }

    /// The width left for the report, in thousandths of an inch, from the paper
    /// size the dialog names.
    pub fn printable_width(&self) -> Option<i64> {
        let paper = match self.size.as_str() {
            "Letter" => 8_500,
            "Legal" => 14_000,
            "A4" => 8_268,
            _ => return None,
        };
        let (left, right, _, _) = self.margins_thousandths()?;
        Some(paper - left - right)
    }
}

/// "0.733" to 733, refusing anything that is not a plain decimal.
fn inches(text: &str) -> Option<i64> {
    let text = text.trim();
    let (whole, fraction) = match text.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (text, ""),
    };
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    if !whole.chars().all(|c| c.is_ascii_digit()) || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if fraction.len() > 3 {
        return None;
    }
    let whole: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let fraction: i64 = if fraction.is_empty() {
        0
    } else {
        format!("{fraction:0<3}").parse().ok()?
    };
    Some(whole * 1_000 + fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ledger_dialog_matches_the_capture() {
        let setup = PageSetup::ledger();
        assert_eq!(setup.size, "Letter");
        assert_eq!(setup.source, "Default bin");
        assert_eq!(setup.orientation, 0, "portrait is the selected radio");
        assert!(!setup.vertical_editable, "top and bottom are greyed");
        assert_eq!(setup.margins_thousandths(), Some((733, 483, 250, 250)));
        assert_eq!(setup.printable_width(), Some(8_500 - 733 - 483));
    }

    #[test]
    fn inches_are_read_without_a_float_and_bad_text_is_refused() {
        assert_eq!(inches("0.25"), Some(250));
        assert_eq!(inches("1"), Some(1_000));
        assert_eq!(inches(".5"), Some(500));
        assert_eq!(
            inches("0.7330"),
            None,
            "four places is not the reference's shape"
        );
        assert_eq!(inches("abc"), None);
        assert_eq!(inches(""), None);
        assert_eq!(inches("1,5"), None);
    }

    #[test]
    fn an_unknown_paper_size_has_no_printable_width() {
        let mut setup = PageSetup::ledger();
        setup.size = "Roll".to_string();
        assert_eq!(setup.printable_width(), None);
        setup.size = "A4".to_string();
        assert_eq!(setup.printable_width(), Some(8_268 - 733 - 483));
    }
}
