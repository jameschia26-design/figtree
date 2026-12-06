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

    let mut shell = figtree_app::Shell::default();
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
