//! Theme parity checks: classic colours, linear DPI metrics, and the promise
//! that applying the theme moves nothing.

use figtree_ui::theme::{self, DialogMetrics};
use figtree_ui::{dlu_x, dlu_y, Dialog};
use std::sync::{Arc, Mutex};

const SPEC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/dialogs.json");
const ID: &str = "sppeachw.dll:138";

const EPS: f32 = 1e-4;

#[test]
fn classic_colours_are_the_win32_control_palette() {
    let rgb = |c: egui::Color32| (c.r(), c.g(), c.b());
    // The reference runs the Windows XP Luna scheme.
    assert_eq!(rgb(theme::FACE), (0xEC, 0xE9, 0xD8));
    assert_eq!(rgb(theme::BODY), (0xF9, 0xF9, 0xF6));
    assert_eq!(rgb(theme::TOOLBAR_BG), (0xE0, 0xE0, 0xE0));
    assert_eq!(rgb(theme::LIGHT), (0xFF, 0xFF, 0xFF));
    assert_eq!(rgb(theme::SHADOW), (0xAC, 0xA8, 0x99));
    assert_eq!(rgb(theme::FIELD), (0xFF, 0xFF, 0xFF));
    assert_eq!(rgb(theme::TEXT), (0x00, 0x00, 0x00));
    assert_eq!(rgb(theme::TEXT_DISABLED), (0x80, 0x80, 0x80));
    assert_eq!(rgb(theme::SELECT_BG), (0x0A, 0x24, 0x6A));
    assert_eq!(rgb(theme::SELECT_BG_INACTIVE), (0xA6, 0xCA, 0xF0));

    // The renderer's palette must be the theme's palette, not a copy that can
    // drift.
    let p = figtree_ui::Palette::default();
    assert_eq!(p.face, theme::FACE);
    assert_eq!(p.light, theme::LIGHT);
    assert_eq!(p.shadow, theme::SHADOW);
    assert_eq!(p.text, theme::TEXT);
}

#[test]
fn metrics_scale_linearly_with_dpi() {
    let a = DialogMetrics::at(1.0);
    let b = DialogMetrics::at(1.5);
    for (lo, hi) in [
        (a.row_height, b.row_height),
        (a.border_width, b.border_width),
        (a.focus_width, b.focus_width),
        (a.cell_padding, b.cell_padding),
    ] {
        assert!((hi - lo * 1.5).abs() < EPS, "{lo} -> {hi} is not 1.5x");
    }
    assert_eq!(a.row_height, 13.0);
    assert_eq!(a.cell_padding, 3.0);
    assert_eq!(a, DialogMetrics::default());
    assert_eq!(theme::dialog_font(1.5).size, 16.5);
    assert_eq!(theme::dialog_font(1.0).size, theme::DIALOG_FONT_SIZE);
}

/// Controls painted, in dialog units: (id, x, y, w, h). Unaffected by any
/// style value, because geometry comes from the template alone.
fn inventory(themed: bool) -> figtree_ui::Drawn {
    let dlg = Dialog::from_spec(SPEC, ID).expect("dialog template");
    let size = egui::vec2(dlu_x(dlg.cx, 1.0), dlu_y(dlg.cy, 1.0));
    let drawn = Arc::new(Mutex::new(figtree_ui::Drawn::new()));
    let sink = drawn.clone();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(size)
        .build_ui(move |ui| {
            figtree_ui::render_dialog_traced(ui, &dlg, 1.0, &mut sink.lock().unwrap())
        });
    if themed {
        theme::apply(&harness.ctx);
    }
    harness.run();
    let out = drawn.lock().unwrap().clone();
    assert!(!out.is_empty(), "renderer drew nothing");
    out
}

#[test]
fn apply_does_not_move_a_single_control() {
    let plain = inventory(false);
    let themed = inventory(true);
    assert_eq!(plain, themed);
}

#[test]
fn apply_sets_the_classic_visuals() {
    let mut harness = egui_kittest::Harness::builder().build_ui(|ui| {
        ui.label("probe");
    });
    theme::apply(&harness.ctx);
    harness.run();
    let v = &harness.ctx.style().visuals;
    assert_eq!(v.window_fill, theme::FACE);
    assert_eq!(v.panel_fill, theme::FACE);
    assert_eq!(v.extreme_bg_color, theme::FIELD);
    // No override: a selected row's text must be white on the navy highlight.
    assert_eq!(v.override_text_color, None);
    assert_eq!(v.selection.bg_fill, theme::SELECT_BG);
    assert_eq!(v.selection.stroke.color, theme::SELECT_TEXT);
    assert_eq!(v.widgets.inactive.weak_bg_fill, theme::FACE);
    assert_eq!(v.widgets.noninteractive.fg_stroke.color, theme::TEXT);
    assert_eq!(
        harness.ctx.style().text_styles[&egui::TextStyle::Body].size,
        11.0
    );
}
