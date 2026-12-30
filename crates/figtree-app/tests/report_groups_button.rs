//! The Reports window's Group button opens the Report Groups editor.

use egui_kittest::kittest::Queryable;
use figtree_app::Shell;

#[test]
fn the_group_button_opens_the_editor() {
    let mut shell = Shell::synthetic();
    shell.open_screen_for_test("Select a Report or Form");
    {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1024.0, 768.0))
            .build_ui(|ui| shell.ui(ui.ctx()));
        harness.run();
        harness.get_by_label("Group").click();
        harness.run();
    }
    assert!(
        shell.has_window_for_test("Report Groups"),
        "titles: {:?}",
        shell.window_titles()
    );
}
