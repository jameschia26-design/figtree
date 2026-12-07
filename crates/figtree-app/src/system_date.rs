//! Change System Date.
//!
//! The dialog is small: OK, Cancel and Help down the left, a date box with its
//! calendar button (capture p-262). The date it sets is where every window
//! starts, as the reference's own system date does.

use figtree_core::arap::Date;

pub struct SystemDateWindow {
    pub date: String,
    pub error: Option<String>,
}

impl Default for SystemDateWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemDateWindow {
    pub fn new() -> Self {
        Self {
            date: Date::today().us_long(),
            error: None,
        }
    }

    /// The date the operator typed, or the refusal the window shows.
    pub fn chosen(&self) -> Result<Date, String> {
        Date::parse(self.date.trim()).map_err(|_| "Invalid date".to_string())
    }
}

pub fn draw_system_date(ui: &mut egui::Ui, window: &mut SystemDateWindow) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            let _ = ui.button("OK");
            let _ = ui.button("Cancel");
            let _ = ui.button("Help");
        });
        ui.horizontal(|ui| {
            ui.label("Date:");
            ui.text_edit_singleline(&mut window.date);
        });
    });
    if let Some(message) = &window.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_on_the_current_system_date() {
        figtree_core::arap::set_system_date(Some(Date {
            year: 2026,
            month: 12,
            day: 6,
        }));
        let window = SystemDateWindow::new();
        assert_eq!(window.date, "12/6/2026");
        figtree_core::arap::set_system_date(None);
    }

    #[test]
    fn a_date_that_is_not_one_is_refused() {
        let window = SystemDateWindow {
            date: "not a date".into(),
            error: None,
        };
        assert_eq!(window.chosen(), Err("Invalid date".to_string()));
    }
}
