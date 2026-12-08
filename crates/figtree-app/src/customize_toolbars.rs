//! Customize Toolbars (dialog template `pawlegacy.dll:820`, 270 x 210).
//!
//! Two lists — the windows and the commands on the chosen window's toolbar —
//! with Move to reorder, a Description line under them, and OK / Cancel /
//! Restore Defaults / Help. The template supplies every caption; the reordering
//! rule is the one the buttons imply.

pub const TITLE: &str = "Customize Toolbars";
pub const WINDOWS_LABEL: &str = "Windows:";
pub const COMMANDS_LABEL: &str = "Commands:";
pub const MOVE_LABEL: &str = "Move";
pub const DESCRIPTION_LABEL: &str = "Description:";
pub const BUTTONS: [&str; 4] = ["OK", "Cancel", "Restore Defaults", "Help"];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomizeToolbars {
    /// The windows a toolbar can be customised for.
    pub windows: Vec<String>,
    pub window_index: usize,
    /// The chosen window's commands, in toolbar order.
    pub commands: Vec<String>,
    /// Extra commands not yet on the toolbar, offered by the Commands list.
    pub available: Vec<String>,
    pub command_index: usize,
    pub description: String,
}

impl CustomizeToolbars {
    pub fn new(windows: &[&str], commands: &[&str], available: &[&str]) -> Self {
        Self {
            windows: windows.iter().map(|name| name.to_string()).collect(),
            window_index: 0,
            commands: commands.iter().map(|name| name.to_string()).collect(),
            available: available.iter().map(|name| name.to_string()).collect(),
            command_index: 0,
            description: String::new(),
        }
    }

    /// Draws the window as its template lays it out (pawlegacy.dll:820).
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label(WINDOWS_LABEL);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_size(egui::vec2(200.0, 90.0));
                    egui::ScrollArea::vertical()
                        .id_salt("toolbar-windows")
                        .max_height(90.0)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                for (index, name) in self.windows.iter().enumerate() {
                                    if ui
                                        .selectable_label(self.window_index == index, name.as_str())
                                        .clicked()
                                    {
                                        self.window_index = index;
                                    }
                                }
                            });
                        });
                });
                ui.label(COMMANDS_LABEL);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_size(egui::vec2(200.0, 60.0));
                    egui::ScrollArea::vertical()
                        .id_salt("toolbar-commands")
                        .max_height(60.0)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                for (index, name) in self.commands.iter().enumerate() {
                                    if ui
                                        .selectable_label(
                                            self.command_index == index,
                                            name.as_str(),
                                        )
                                        .clicked()
                                    {
                                        self.command_index = index;
                                        self.description = name.clone();
                                    }
                                }
                            });
                        });
                });
                ui.label(MOVE_LABEL);
                ui.horizontal(|ui| {
                    if ui.button("Up").clicked() {
                        self.move_up();
                    }
                    if ui.button("Down").clicked() {
                        self.move_down();
                    }
                });
                ui.label(DESCRIPTION_LABEL);
                ui.add(
                    egui::TextEdit::multiline(&mut self.description)
                        .desired_width(200.0)
                        .desired_rows(2),
                );
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                for label in BUTTONS {
                    let button = egui::Button::new(label).min_size(egui::vec2(90.0, 20.0));
                    let _ = ui.add(button);
                }
            });
        });
    }

    /// Move the chosen command one place towards the front of the toolbar.
    pub fn move_up(&mut self) -> bool {
        let index = self.command_index;
        if index == 0 || index >= self.commands.len() {
            return false;
        }
        self.commands.swap(index, index - 1);
        self.command_index = index - 1;
        true
    }

    /// Move the chosen command one place towards the back.
    pub fn move_down(&mut self) -> bool {
        let index = self.command_index;
        if index + 1 >= self.commands.len() {
            return false;
        }
        self.commands.swap(index, index + 1);
        self.command_index = index + 1;
        true
    }

    /// Restore the toolbar to the shipped order.
    pub fn restore_defaults(&mut self, defaults: &[&str]) {
        self.commands = defaults.iter().map(|name| name.to_string()).collect();
        self.command_index = 0;
    }

    /// Add a command that is not on the toolbar yet.
    pub fn add(&mut self, command: &str) -> bool {
        if !self.available.iter().any(|name| name == command)
            || self.commands.iter().any(|name| name == command)
        {
            return false;
        }
        self.commands.push(command.to_string());
        true
    }

    pub fn selected_window(&self) -> Option<&str> {
        self.windows.get(self.window_index).map(String::as_str)
    }

    pub fn selected_command(&self) -> Option<&str> {
        self.commands.get(self.command_index).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dialog() -> CustomizeToolbars {
        CustomizeToolbars::new(
            &["Write Checks", "Sales/Invoicing"],
            &["Save", "Delete", "Print"],
            &["Attach", "Journal"],
        )
    }

    #[test]
    fn move_reorders_and_keeps_the_selection() {
        let mut dialog = dialog();
        dialog.command_index = 1;
        assert!(dialog.move_up());
        assert_eq!(dialog.commands, vec!["Delete", "Save", "Print"]);
        assert_eq!(dialog.selected_command(), Some("Delete"));
        assert!(dialog.move_down());
        assert_eq!(dialog.commands, vec!["Save", "Delete", "Print"]);
        dialog.command_index = 0;
        assert!(!dialog.move_up(), "already first");
    }

    #[test]
    fn the_last_command_cannot_move_further_down() {
        let mut dialog = dialog();
        dialog.command_index = 2;
        assert!(!dialog.move_down());
        dialog.command_index = 0;
        assert!(!dialog.move_up());
    }

    #[test]
    fn restore_defaults_puts_the_shipped_order_back() {
        let mut dialog = dialog();
        dialog.command_index = 2;
        dialog.move_up();
        dialog.restore_defaults(&["Save", "Delete", "Print"]);
        assert_eq!(dialog.commands, vec!["Save", "Delete", "Print"]);
        assert_eq!(dialog.command_index, 0);
    }

    #[test]
    fn only_an_unused_known_command_can_be_added() {
        let mut dialog = dialog();
        assert!(!dialog.add("Save"), "already on the toolbar");
        assert!(!dialog.add("Nonsense"), "not offered");
        assert!(dialog.add("Journal"));
        assert_eq!(dialog.commands.last().map(String::as_str), Some("Journal"));
        assert_eq!(dialog.selected_window(), Some("Write Checks"));
    }
}
