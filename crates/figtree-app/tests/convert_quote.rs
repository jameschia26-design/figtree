//! The Convert button asks the reference's Convert Quote dialog.
use figtree_app::Shell;

#[test]
fn convert_opens_the_convert_quote_dialog() {
    let mut shell = Shell::synthetic();
    shell.open_screen_for_test("Quotes");
    // A new document, as the window opens with (capture p-211).
    shell.press_order_toolbar_for_test("New");
    shell.press_order_toolbar_for_test("Convert");
    // The window's request is acted on when the frame is drawn.
    {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1024.0, 768.0))
            .build_ui(|ui| shell.ui(ui.ctx()));
        harness.run();
    }
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title.contains("Convert Quote")),
        "titles: {:?} status: {:?}",
        shell.window_titles(),
        shell.status_message()
    );
}
