//! Renders shell windows to PNGs for side-by-side checks against VM captures.
//!
//!   cargo test -p figtree-app --test render_screens -- --ignored --nocapture
//!
//! Every screen named here has a capture; the images land in out/screens/.
use figtree_app::Shell;

const SCREENS: [(&str, &str); 12] = [
    ("Select a Report or Form", "reports"),
    ("Select Import/Export", "import-export"),
    ("Automatic Backup", "auto-backup"),
    ("Back Up", "backup"),
    ("Data Verification", "data-verification"),
    ("Define Internet Connection", "internet-setup"),
    ("About Figtree Accounting", "about"),
    ("Restore", "restore"),
    ("Open Company", "open-company"),
    ("New Company", "new-company"),
    ("Action Items", "action-items"),
    ("Daily Register", "daily-register"),
];

#[test]
#[ignore]
fn render_every_screen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/screens");
    std::fs::create_dir_all(&root).unwrap();
    for (label, name) in SCREENS {
        let mut shell = Shell::default();
        shell.open_screen_for_test(label);
        {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(1024.0, 768.0))
                .build_ui(|ui| shell.ui(ui.ctx()));
            harness.run();
            let image = harness.render().expect("render");
            image
                .save(root.join(format!("{name}.png")))
                .expect("save png");
        }
        println!("{name}: {:?}", shell.window_titles());
    }
}
