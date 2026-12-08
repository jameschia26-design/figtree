//! Classic dialog theme: Win32 control colours, dialog font, DPI metrics and
//! focus styling.
//!
//! The extracted templates (`spec/dialogs.json`) carry geometry only — no
//! colour or font values were recorded from the reference. Every colour below
//! is therefore a **theme gap**: it is the classic 3D-control palette, and the
//! parity row stays `help-derived` until a VM capture confirms it. Nothing in
//! this module moves, resizes, reorders or relabels a control: only paint.

use egui::{Color32, FontFamily, FontId, Stroke, TextStyle};

/// Dialog face (`COLOR_3DFACE`). The reference runs on the Windows XP Luna
/// scheme, so the 3D face is the warm parchment tone, not the older grey.
pub const FACE: Color32 = Color32::from_rgb(0xEC, 0xE9, 0xD8);
/// Button highlight, top/left edge (`COLOR_3DHIGHLIGHT`). theme gap.
pub const LIGHT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Button shadow, bottom/right edge (`COLOR_3DSHADOW`). theme gap.
pub const SHADOW: Color32 = Color32::from_rgb(0xAC, 0xA8, 0x99);
/// Window frame dark edge (`COLOR_3DDKSHADOW`). theme gap.
pub const DARK: Color32 = Color32::from_rgb(0x71, 0x6F, 0x64);
/// Dialog client body: the light panel the entry grid and fields sit on.
/// Measured from the reference capture (`p-54`).
pub const BODY: Color32 = Color32::from_rgb(0xF9, 0xF9, 0xF6);
/// Toolbar strip behind the button row. Measured from the same capture.
pub const TOOLBAR_BG: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0);
/// Editable field background (`COLOR_WINDOW`).
pub const FIELD: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Window text (`COLOR_WINDOWTEXT`).
pub const TEXT: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
/// Greyed text (`COLOR_GRAYTEXT`). theme gap: no capture of a disabled dialog yet.
/// The grey a disabled control's text uses; egui greys a disabled widget by
/// mixing this into its own colours, so it is kept for the callers that need
/// an explicit disabled colour.
#[allow(dead_code)]
pub const TEXT_DISABLED: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
/// Selected entry background (`COLOR_HIGHLIGHT`).
pub const SELECT_BG: Color32 = Color32::from_rgb(0x0A, 0x24, 0x6A);
/// Selected entry text (`COLOR_HIGHLIGHTTEXT`).
pub const SELECT_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Unfocused selection background (`COLOR_3DFACE`-side highlight).
pub const SELECT_BG_INACTIVE: Color32 = Color32::from_rgb(0xA6, 0xCA, 0xF0);

/// Base dialog font size, points. The reference uses MS Sans Serif 8pt; the
/// glyphs are redrawn with the bundled proportional face at the same size.
/// theme gap: the face itself is not shipped (clean room, no vendor fonts).
pub const DIALOG_FONT_SIZE: f32 = 11.0;

/// Dialog text font at a geometry scale.
pub fn dialog_font(scale: f32) -> FontId {
    FontId::new(DIALOG_FONT_SIZE * scale, FontFamily::Proportional)
}

/// Sizing that must follow the geometry scale (DPI or an explicit render scale).
///
/// `at(scale)` is linear in `scale`: at 1.0 a list row is 13 pt, at 1.5 it is
/// 19.5 pt. Only paint metrics live here — no control position, size, order,
/// label, default or workflow value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogMetrics {
    pub scale: f32,
    /// One list/grid row.
    pub row_height: f32,
    /// Control border (raised or sunken edge) line width.
    pub border_width: f32,
    /// Focus rectangle line width.
    pub focus_width: f32,
    /// Grid separator colour. theme gap: no reference capture of a grid yet.
    pub grid_line: Color32,
    /// Text inset inside a cell or button.
    pub cell_padding: f32,
}

impl DialogMetrics {
    pub fn at(scale: f32) -> Self {
        Self {
            scale,
            row_height: 13.0 * scale,
            border_width: 1.0 * scale,
            focus_width: 1.0 * scale,
            grid_line: Color32::from_rgb(0xE0, 0xE0, 0xE0),
            cell_padding: 3.0 * scale,
        }
    }
}

impl Default for DialogMetrics {
    fn default() -> Self {
        Self::at(1.0)
    }
}

/// Theme for a context, at the normal scale.
///
/// egui multiplies points by `pixels_per_point` when it rasterises, so this
/// does not scale the font twice: high DPI is handled by egui. Use
/// [`apply_scaled`] only where the caller carries its own render scale (the
/// headless renderer).
pub fn apply(ctx: &egui::Context) {
    apply_scaled(ctx, 1.0);
}

/// Theme for a context at an explicit geometry scale.
pub fn apply_scaled(ctx: &egui::Context, scale: f32) {
    let m = DialogMetrics::at(scale);
    let font = dialog_font(scale);
    ctx.all_styles_mut(move |style| {
        let visuals = &mut style.visuals;
        visuals.dark_mode = false;
        // No override: a selected row paints its text in SELECT_TEXT, and an
        // override would force black on the navy highlight (capture p-116).
        visuals.override_text_color = None;
        visuals.panel_fill = FACE;
        visuals.window_fill = FACE;
        visuals.extreme_bg_color = FIELD;
        visuals.text_edit_bg_color = Some(FIELD);
        visuals.code_bg_color = FIELD;
        visuals.faint_bg_color = FACE;
        visuals.window_stroke = Stroke::new(m.border_width, DARK);
        visuals.window_shadow = egui::epaint::Shadow::NONE;
        visuals.popup_shadow = egui::epaint::Shadow::NONE;
        visuals.window_corner_radius = egui::CornerRadius::ZERO;
        visuals.menu_corner_radius = egui::CornerRadius::ZERO;
        // Selection: focused highlight pair, then the inactive pair.
        visuals.selection.bg_fill = SELECT_BG;
        visuals.selection.stroke = Stroke::new(m.focus_width, SELECT_TEXT);

        // Buttons: face fill, white top-left highlight, grey bottom-right
        // shadow. theme gap: 3D captures not yet compared pixel by pixel.
        for w in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            w.bg_fill = FACE;
            w.weak_bg_fill = FACE;
            w.bg_stroke = Stroke::new(m.border_width, SHADOW);
            w.corner_radius = egui::CornerRadius::ZERO;
            w.fg_stroke = Stroke::new(m.border_width, TEXT);
            w.expansion = 0.0;
        }
        // Labels read black; a disabled control greys itself through egui's own
        // disabled styling rather than through the label colour.
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(m.border_width, TEXT);
        // Focus: classic dotted rectangle is not drawable through egui's
        // visuals; a 1 px black frame is the closest. theme gap.
        visuals.widgets.active.bg_stroke = Stroke::new(m.focus_width, DARK);
        visuals.widgets.hovered.bg_stroke = Stroke::new(m.border_width, DARK);

        // XP text and control metrics: Tahoma 8pt sits in an 11 px line, a
        // button is 18 px tall and items sit 2 px apart. egui's defaults are
        // about a third larger, which pushed every window wider than its capture.
        style.spacing.item_spacing = egui::vec2(4.0 * scale, 2.0 * scale);
        style.spacing.button_padding = egui::vec2(4.0 * scale, 2.0 * scale);
        style.spacing.interact_size = egui::vec2(20.0 * scale, 17.0 * scale);
        style.spacing.window_margin = egui::Margin::same((4.0 * scale) as i8);
        style.text_styles = [
            (TextStyle::Small, font.clone()),
            (TextStyle::Body, font.clone()),
            (TextStyle::Button, font.clone()),
            (
                TextStyle::Monospace,
                FontId::new(font.size, FontFamily::Monospace),
            ),
            (
                TextStyle::Heading,
                FontId::new(font.size + 2.0 * scale, FontFamily::Proportional),
            ),
        ]
        .into();
    });
}
