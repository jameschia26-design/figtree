//! The shell's own drawing code, run headlessly so a panic in a window or a
//! navigation centre fails the build instead of waiting for a human to click.
use egui_kittest::Harness;

#[test]
fn every_navigation_centre_and_the_maintain_windows_draw_without_panicking() {
    // One harness proves the kittest path itself works before the loop below.
    let mut warm = Harness::builder()
        .with_size(egui::Vec2::new(200.0, 100.0))
        .build_ui(|ui| {
            ui.label("warm up");
        });
    warm.run();

    let mut shell = figtree_app::Shell::synthetic();
    for centre in 0..7 {
        shell.centre_for_test(centre);
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
    }
    // A refused save keeps the window and reports the reference's message.
    shell.open_party_form(false, 0);
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
    assert_eq!(shell.window_count(), 1);
}

#[test]
fn every_new_window_draws_without_panicking() {
    let opens: [(&str, &str); 18] = [
        ("File", "New Company..."),
        ("File", "Open Company..."),
        ("File", "Archive Company..."),
        ("File", "Back Up..."),
        ("File", "Automatic Backup..."),
        ("File", "Data Verification..."),
        ("File", "Select Import/Export..."),
        ("File", "Sync with Outlook..."),
        ("Lists", "General Journal Entries"),
        ("Help", "About Peachtree Accounting"),
        ("Options", "Define Internet Connection..."),
        ("Maintain", "Payroll/Set Up Formulas Manually"),
        ("Maintain", "Job Costs/Phases..."),
        ("Maintain", "Job Costs/Cost Codes..."),
        ("Reports & Forms", "Daily Register..."),
        ("Reports & Forms", "Internal Accounting Review..."),
        ("File", "Restore Archive"),
        ("File", "Open Archived Company..."),
    ];
    for (menu, label) in opens {
        let mut shell = figtree_app::Shell::synthetic();
        shell.open_screen_with_menu(menu, label);
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
    }
}

#[test]
fn the_startup_screen_draws_without_panicking() {
    let mut closed = figtree_app::Shell::synthetic();
    closed.open_screen_with_menu("File", "Close Company");
    for mut shell in [figtree_app::Shell::default(), closed] {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| shell.ui(ctx));
        assert!(!shell.company_open);
    }
}
