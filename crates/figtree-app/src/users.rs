//! Maintain Users: who may open the company, and at what level.
//!
//! The reference keeps this behind its own window and refuses a name it already
//! has. Users are stored in the company's settings as JSON, so no schema change
//! is needed; the change log records each save.

use serde::{Deserialize, Serialize};

/// The access levels the reference offers, weakest last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Access {
    Full,
    Entry,
    View,
}

impl Access {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full Access",
            Self::Entry => "Data Entry",
            Self::View => "View Only",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    pub access: Access,
    pub inactive: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsersWindow {
    pub users: Vec<User>,
    pub new_name: String,
    pub new_access: Option<Access>,
    pub add_requested: bool,
    pub remove_requested: bool,
    pub selected: Option<usize>,
    pub message: Option<String>,
}

impl UsersWindow {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let users = db
            .setting("users")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<Vec<User>>(&text).ok())
            .unwrap_or_default();
        Self {
            users,
            new_name: String::new(),
            new_access: Some(Access::Full),
            add_requested: false,
            remove_requested: false,
            selected: None,
            message: None,
        }
    }

    /// Adds the typed user, refusing a blank or repeated name.
    pub fn add(&mut self) -> Result<(), String> {
        let name = self.new_name.trim();
        if name.is_empty() {
            return Err("You must enter a value in the User Name field before continuing.".into());
        }
        if self
            .users
            .iter()
            .any(|user| user.name.eq_ignore_ascii_case(name))
        {
            return Err(format!("The user {name} already exists in this company."));
        }
        self.users.push(User {
            name: name.to_string(),
            access: self.new_access.unwrap_or(Access::Full),
            inactive: false,
        });
        self.users.sort_by(|a, b| a.name.cmp(&b.name));
        self.new_name.clear();
        Ok(())
    }

    pub fn remove_selected(&mut self) {
        if let Some(index) = self.selected.take() {
            if index < self.users.len() {
                self.users.remove(index);
            }
        }
    }

    pub fn store(&self, db: &mut figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(&self.users).map_err(|error| error.to_string())?;
        db.set_setting("users", &text)
            .map_err(|error| error.to_string())
    }
}

pub const TABS: [&str; 2] = ["User List", "Crystal Reports/Data Access"];

pub const BUTTONS: [&str; 6] = [
    "New User",
    "Edit User's Rights",
    "Copy User",
    "Delete User",
    "Reset Password",
    "Password Options",
];

pub const NOTE_EMPTY: &str = "There are no users set up in this company. To create the administrator, click the \"New user\" button.";

impl UsersWindow {
    /// Every button except New User needs a user picked in the list.
    pub fn enabled(&self, button: &str) -> bool {
        button == "New User" || self.selected.is_some()
    }
}

pub fn draw_users(ui: &mut egui::Ui, window: &mut UsersWindow) {
    ui.horizontal(|ui| {
        for tab in TABS {
            let _ = ui.selectable_label(tab == TABS[0], tab);
        }
    });
    egui::Grid::new("users-table")
        .num_columns(2)
        .striped(true)
        .show(ui, |ui| {
            for heading in ["User Name", "Access Areas for This Company"] {
                ui.strong(heading);
            }
            ui.end_row();
            for (index, user) in window.users.iter().enumerate() {
                let selected = window.selected == Some(index);
                if ui.selectable_label(selected, user.name.clone()).clicked() {
                    window.selected = Some(index);
                }
                ui.label(user.access.label());
                ui.end_row();
            }
        });
    ui.separator();
    egui::Grid::new("users-new").num_columns(2).show(ui, |ui| {
        ui.label("User Name");
        ui.text_edit_singleline(&mut window.new_name);
        ui.end_row();
        ui.label("Access");
        let current = window.new_access.unwrap_or(Access::Full).label();
        egui::ComboBox::from_id_salt("user-access")
            .selected_text(current)
            .show_ui(ui, |ui| {
                for access in [Access::Full, Access::Entry, Access::View] {
                    ui.selectable_value(&mut window.new_access, Some(access), access.label());
                }
            });
        ui.end_row();
    });
    if let Some(message) = &window.message {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), message.clone());
    }
    ui.horizontal(|ui| {
        for button in BUTTONS {
            if ui
                .add_enabled(window.enabled(button), egui::Button::new(button))
                .clicked()
            {
                match button {
                    "New User" => window.new_name = String::new(),
                    "Delete User" => window.remove_requested = true,
                    _ => {}
                }
            }
        }
    });
    if window.users.is_empty() {
        ui.label(NOTE_EMPTY);
    }
    if ui.button("New User").clicked() {
        window.add_requested = true;
    }
    ui.horizontal(|ui| {
        let _ = ui.button("Close");
        let _ = ui.button("Help");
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

    #[test]
    fn adding_a_user_keeps_it_in_name_order() {
        let mut window = UsersWindow {
            new_name: "Zeta".into(),
            ..UsersWindow::default()
        };
        window.add().expect("add");
        window.new_name = "Alpha".into();
        window.add().expect("add");
        let names: Vec<&str> = window.users.iter().map(|user| user.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "Zeta"]);
    }

    #[test]
    fn a_blank_name_and_a_repeated_one_are_both_refused() {
        let mut window = UsersWindow::default();
        assert_eq!(
            window.add(),
            Err("You must enter a value in the User Name field before continuing.".to_string())
        );
        window.new_name = "Synthetic User".into();
        window.add().expect("add");
        window.new_name = "synthetic user".into();
        assert_eq!(
            window.add(),
            Err("The user synthetic user already exists in this company.".to_string())
        );
    }

    #[test]
    fn users_round_trip_through_the_company_settings() {
        let mut db = company();
        let mut window = UsersWindow {
            new_name: "Synthetic User".into(),
            new_access: Some(Access::Entry),
            ..UsersWindow::default()
        };
        window.add().expect("add");
        window.store(&mut db).expect("save");
        let loaded = UsersWindow::load(&db);
        assert_eq!(loaded.users.len(), 1);
        assert_eq!(loaded.users[0].access, Access::Entry);
    }
}
