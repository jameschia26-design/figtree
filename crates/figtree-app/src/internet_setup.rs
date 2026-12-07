//! Internet Connection Setup (capture p-342), reached from Options.
//!
//! Every online service in Figtree is switched off, so this window exists to
//! match the reference and to record the choice. Nothing is dialled.

use serde::{Deserialize, Serialize};

pub const CHOICES: [&str; 3] = [
    "Use an existing dial-up Internet connection.",
    "Use a direct Internet connection (LAN, ISDN, ADSL, etc).",
    "This computer is not connected to the Internet.",
];
pub const INTRO: &str = "You must have an Internet connection to use certain features in Figtree. Select a method for Figtree to connect to the Internet from the options below.";
pub const DIAL_UP_LABEL: &str = "Select the dial-up connection that you want Figtree to use.";
pub const ADD_NEW: &str = "Add new...";
pub const PROMPT: &str = "Prompt before opening an Internet connection.";
pub const PROXY: &str = "Use proxy server.";
pub const ADDRESS: &str = "Address:";
pub const PORT: &str = "Port:";
pub const ADVANCED: &str = "Advanced...";
pub const AOL_NOTE: &str = "If you use AOL, select Help for more information.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternetSetup {
    /// Index into `CHOICES`; the reference opens on the third.
    pub choice: usize,
    pub dial_up: String,
    pub prompt: bool,
    pub proxy: bool,
    pub address: String,
    pub port: String,
    #[serde(skip)]
    pub save_requested: bool,
}

impl Default for InternetSetup {
    fn default() -> Self {
        Self {
            choice: 2,
            dial_up: String::new(),
            prompt: false,
            proxy: false,
            address: String::new(),
            port: "0".into(),
            save_requested: false,
        }
    }
}

impl InternetSetup {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        db.setting("internet.setup")
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("internet.setup", &text)
            .map_err(|error| error.to_string())
    }
}

pub fn draw_setup(ui: &mut egui::Ui, setup: &mut InternetSetup) {
    ui.set_max_width(520.0);
    ui.heading("Internet Connection Setup");
    ui.label(INTRO);
    ui.radio_value(&mut setup.choice, 0, CHOICES[0]);
    ui.indent("dial-up", |ui| {
        ui.label(DIAL_UP_LABEL);
        let enabled = setup.choice == 0;
        ui.add_enabled_ui(enabled, |ui| {
            ui.text_edit_singleline(&mut setup.dial_up);
            let _ = ui.button(ADD_NEW);
            ui.checkbox(&mut setup.prompt, PROMPT);
        });
    });
    ui.radio_value(&mut setup.choice, 1, CHOICES[1]);
    ui.indent("direct", |ui| {
        let enabled = setup.choice == 1;
        ui.add_enabled_ui(enabled, |ui| {
            ui.checkbox(&mut setup.proxy, PROXY);
            ui.horizontal(|ui| {
                ui.label(ADDRESS);
                ui.text_edit_singleline(&mut setup.address);
                ui.label(PORT);
                ui.text_edit_singleline(&mut setup.port);
                let _ = ui.button(ADVANCED);
            });
            ui.label(AOL_NOTE);
        });
    });
    ui.radio_value(&mut setup.choice, 2, CHOICES[2]);
    ui.separator();
    // The reference lines its three buttons up at the right (capture p-342).
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = ui.button("Help");
            if ui.button("Cancel").clicked() {
                ui.close();
            }
            if ui.button("OK").clicked() {
                setup.save_requested = true;
            }
        });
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
    fn the_reference_opens_on_not_connected_and_the_choice_is_kept() {
        let db = company();
        let setup = InternetSetup::load(&db);
        assert_eq!(setup.choice, 2);
        assert_eq!(setup.port, "0");
        let mut changed = setup.clone();
        changed.choice = 1;
        changed.proxy = true;
        changed.address = "proxy.example".into();
        changed.store(&db).expect("store");
        let reloaded = InternetSetup::load(&db);
        assert_eq!(reloaded.choice, 1);
        assert!(reloaded.proxy);
        assert_eq!(reloaded.address, "proxy.example");
    }
}
