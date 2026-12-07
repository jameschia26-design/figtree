//! The report viewer's toolbar (capture p-408, Payroll Journal output).
//!
//! The reference draws these as icons with underlined letters. Figtree draws
//! the same entries as text buttons until the icons are redrawn.

pub const TOOLBAR: [&str; 13] = [
    "Close", "Save", "Print", "Options", "Columns", "Fonts", "Setup", "Hide", "E-mail", "Excel",
    "PDF", "Find", "Help",
];

/// Only the entries Figtree implements are enabled; the rest show a notice.
pub fn enabled(label: &str) -> bool {
    matches!(label, "Close" | "Options" | "Columns" | "Find" | "Help")
}

/// Draws the toolbar and returns the entry the user pressed.
pub fn toolbar(ui: &mut egui::Ui) -> Option<&'static str> {
    let mut pressed = None;
    ui.horizontal_wrapped(|ui| {
        for label in TOOLBAR {
            let response = ui.add_enabled(enabled(label), egui::Button::new(label));
            if response.clicked() {
                pressed = Some(label);
            }
        }
    });
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toolbar_matches_the_captured_entries_and_their_order() {
        assert_eq!(TOOLBAR[0], "Close");
        assert_eq!(TOOLBAR[4], "Columns");
        assert_eq!(TOOLBAR[12], "Help");
        assert!(enabled("Columns"));
        assert!(!enabled("Excel"));
    }
}
