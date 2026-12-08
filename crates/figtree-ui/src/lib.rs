//! Renders extracted Peachtree dialog templates with Win32-like metrics.
//!
//! Geometry comes from `spec/dialogs.json` (dialog units). Nothing here is
//! hand-placed: a template is the layout.

use serde::Deserialize;

pub mod theme;

/// Win32 horizontal dialog base unit (`GetDialogBaseUnits` = 6x13 for the
/// classic MS Sans Serif 8pt dialog font).
pub const BASE_X: f32 = 6.0;
/// Win32 vertical dialog base unit.
pub const BASE_Y: f32 = 13.0;

pub fn dlu_x(dlu: i32, scale: f32) -> f32 {
    dlu as f32 * BASE_X * scale / 4.0
}

pub fn dlu_y(dlu: i32, scale: f32) -> f32 {
    dlu as f32 * BASE_Y * scale / 8.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct Control {
    pub class: String,
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub text: String,
    #[serde(default)]
    pub style: u32,
    #[serde(default)]
    pub exstyle: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Dialog {
    pub title: String,
    pub cx: i32,
    pub cy: i32,
    #[serde(default)]
    pub controls: Vec<Control>,
}

impl Dialog {
    pub fn from_spec(path: &str, id: &str) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        let mut all: std::collections::BTreeMap<String, Dialog> = serde_json::from_str(&raw)?;
        all.remove(id)
            .ok_or_else(|| anyhow::anyhow!("dialog {id} not in {path}"))
    }
}

/// Classic Win32 palette.
pub struct Palette {
    pub face: egui::Color32,
    pub body: egui::Color32,
    pub toolbar_bg: egui::Color32,
    pub light: egui::Color32,
    pub shadow: egui::Color32,
    pub dark: egui::Color32,
    pub field: egui::Color32,
    pub text: egui::Color32,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            face: theme::FACE,
            body: theme::BODY,
            toolbar_bg: theme::TOOLBAR_BG,
            light: theme::LIGHT,
            shadow: theme::SHADOW,
            dark: theme::DARK,
            field: theme::FIELD,
            text: theme::TEXT,
        }
    }
}

fn font(scale: f32) -> egui::FontId {
    theme::dialog_font(scale)
}

/// Control rectangles actually drawn, in dialog units: (id, x, y, w, h).
pub type Drawn = Vec<(u32, f32, f32, f32, f32)>;

/// Draw one dialog template into the current layer at origin (0,0).
pub fn render_dialog(ui: &mut egui::Ui, dlg: &Dialog, scale: f32) {
    render_dialog_traced(ui, dlg, scale, &mut Drawn::new());
}

/// Window chrome around a dialog: the title bar and the window menu.
///
/// Peachtree's form windows carry their own caption and menu strip above the
/// client area, so a capture of one contains both. Captions and menu labels
/// come from `spec/window_chrome.json`; nothing here moves a control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chrome {
    pub caption: String,
    pub menu: Vec<String>,
}

/// Caption bar height in device pixels at scale 1.0 (a 96 dpi window).
pub const CAPTION_H: f32 = 24.0;
/// Window menu strip height in device pixels at scale 1.0.
pub const MENU_H: f32 = 19.0;

impl Chrome {
    /// Height of the chrome above the client area, at a render scale.
    pub fn height(&self, scale: f32) -> f32 {
        (CAPTION_H + if self.menu.is_empty() { 0.0 } else { MENU_H }) * scale
    }
}

/// Draw a dialog with its window caption and menu strip above it.
pub fn render_window(ui: &mut egui::Ui, dlg: &Dialog, chrome: &Chrome, scale: f32) {
    render_window_traced(ui, dlg, chrome, scale, &mut Drawn::new());
}

/// Draw a dialog with chrome and record the control rectangles drawn.
pub fn render_window_traced(
    ui: &mut egui::Ui,
    dlg: &Dialog,
    chrome: &Chrome,
    scale: f32,
    drawn: &mut Drawn,
) {
    let origin = ui.cursor().min;
    let w = dlu_x(dlg.cx, scale);
    let caption_h = CAPTION_H * scale;
    let menu_h = if chrome.menu.is_empty() {
        0.0
    } else {
        MENU_H * scale
    };
    let painter = ui.painter();
    let font = font(scale);

    // Luna caption: dark blue at the left, pale at the right.
    let bar = egui::Rect::from_min_size(origin, egui::vec2(w, caption_h));
    for i in 0..bar.width() as i32 {
        let t = i as f32 / bar.width().max(1.0);
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8;
        painter.line_segment(
            [
                egui::pos2(bar.left() + i as f32, bar.top()),
                egui::pos2(bar.left() + i as f32, bar.bottom()),
            ],
            (
                1.0,
                egui::Color32::from_rgb(mix(0x0A, 0xA6), mix(0x24, 0xCA), mix(0x6A, 0xF0)),
            ),
        );
    }
    // Icon placeholder and the three caption buttons, drawn not copied.
    let icon = egui::Rect::from_min_size(
        origin + egui::vec2(3.0 * scale, 3.0 * scale),
        egui::vec2(caption_h - 6.0 * scale, caption_h - 6.0 * scale),
    );
    painter.rect_filled(icon, 1.0, theme::BODY);
    let bw = 16.0 * scale;
    for i in 0..3 {
        let r = egui::Rect::from_min_size(
            egui::pos2(
                bar.right() - (i as f32 + 1.0) * (bw + 2.0 * scale),
                bar.top() + 2.0 * scale,
            ),
            egui::vec2(bw, caption_h - 5.0 * scale),
        );
        painter.rect_filled(r, 2.0, theme::FACE);
        painter.line_segment([r.left_top(), r.right_top()], (1.0, theme::LIGHT));
    }
    painter.text(
        egui::pos2(icon.right() + 5.0 * scale, bar.center().y),
        egui::Align2::LEFT_CENTER,
        &chrome.caption,
        egui::FontId::new(font.size, font.family.clone()),
        theme::SELECT_TEXT,
    );

    if menu_h > 0.0 {
        let strip =
            egui::Rect::from_min_size(egui::pos2(origin.x, bar.bottom()), egui::vec2(w, menu_h));
        painter.rect_filled(strip, 0.0, theme::FACE);
        let mut x = strip.left() + 8.0 * scale;
        for label in &chrome.menu {
            painter.text(
                egui::pos2(x, strip.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                font.clone(),
                theme::TEXT,
            );
            x += painter
                .layout_no_wrap(label.clone(), font.clone(), theme::TEXT)
                .size()
                .x
                + 14.0 * scale;
        }
    }

    render_dialog_at(
        painter,
        dlg,
        scale,
        drawn,
        origin + egui::vec2(0.0, caption_h + menu_h),
        w,
    );
}

/// Draw one dialog and record every control's unit rectangle as it is painted.
pub fn render_dialog_traced(ui: &mut egui::Ui, dlg: &Dialog, scale: f32, drawn: &mut Drawn) {
    let w = dlu_x(dlg.cx, scale);
    let h = dlu_y(dlg.cy, scale);
    render_dialog_at(ui.painter(), dlg, scale, drawn, ui.cursor().min, w);
    // The controls are painted, not laid out, so the dialog has to claim its
    // own rectangle or the window around it sizes to nothing and clips it.
    ui.allocate_space(egui::vec2(w, h));
}

fn render_dialog_at(
    painter: &egui::Painter,
    dlg: &Dialog,
    scale: f32,
    drawn: &mut Drawn,
    origin: egui::Pos2,
    w: f32,
) {
    let p = Palette::default();
    let h = dlu_y(dlg.cy, scale);
    let rect = egui::Rect::from_min_size(origin, egui::vec2(w, h));
    painter.rect_filled(rect, 0.0, p.face);
    // Raised client edge, as a Win32 dialog paints.
    painter.line_segment([rect.left_top(), rect.right_top()], (1.0, p.light));
    painter.line_segment([rect.left_top(), rect.left_bottom()], (1.0, p.light));
    painter.line_segment([rect.right_top(), rect.right_bottom()], (1.0, p.shadow));
    painter.line_segment([rect.left_bottom(), rect.right_bottom()], (1.0, p.shadow));

    // Paint order: background plates and frames sit behind their siblings,
    // regardless of template order (the templates put a full-window
    // back-plate last).
    let mut order: Vec<&Control> = dlg.controls.iter().collect();
    order.sort_by_key(|c| z_key(c));

    for c in order {
        drawn.push((c.id, c.x as f32, c.y as f32, c.w as f32, c.h as f32));
        // A combo's template height is its dropped-open extent, not its face:
        // pawlegacy.dll:11228 stores 71 units for a combo whose closed edit box
        // is 14, and drawing it open buried the OK and Cancel row under it.
        let height = if c.class == "ComboBox" {
            c.h.min(14)
        } else {
            c.h
        };
        let r = egui::Rect::from_min_size(
            rect.min + egui::vec2(dlu_x(c.x, scale), dlu_y(c.y, scale)),
            egui::vec2(dlu_x(c.w, scale), dlu_y(height, scale)),
        );
        draw_control(painter, &p, c, r, scale);
    }
}

/// Toolbar buttons carry internal resource names; the captions the user sees
/// were read from the reference captures (see parity/matrix.csv).
pub fn toolbar_caption(text: &str) -> &str {
    match text {
        "NewEdit" => "New",
        "MBList&i" | "MBListi" => "List",
        "PostGL&S" | "PostGLS" => "Save",
        "mbDelete" => "Delete",
        "Recur&U" => "Recur",
        "MBITEMLINE" => "Row",
        "MBReports" => "Reports",
        "MBBank" => "Banking",
        "MBClear" => "Clear",
        "MBErase" => "Erase",
        "MBSerial" => "Serial",
        other => other,
    }
}

fn z_key(c: &Control) -> (u8, u32) {
    let layer = match c.class.as_str() {
        "ABD_ToolBackGnd" => 0,
        "PAW_FolderBorder" => 1,
        "Static" if c.w > 100 && c.h > 100 => 2,
        _ => 3,
    };
    (layer, c.id)
}

fn draw_control(painter: &egui::Painter, p: &Palette, c: &Control, r: egui::Rect, scale: f32) {
    let label = |r: egui::Rect, align: egui::Align2| {
        painter.text(align.pos_in_rect(&r), align, &c.text, font(scale), p.text);
    };
    let raised = |r: egui::Rect| {
        painter.rect_filled(r, 0.0, p.face);
        painter.line_segment([r.left_top(), r.right_top()], (1.0, p.light));
        painter.line_segment([r.left_top(), r.left_bottom()], (1.0, p.light));
        painter.line_segment([r.right_top(), r.right_bottom()], (1.0, p.shadow));
        painter.line_segment([r.left_bottom(), r.right_bottom()], (1.0, p.shadow));
    };
    let sunken = |r: egui::Rect| {
        painter.rect_filled(r, 0.0, p.field);
        painter.line_segment([r.left_top(), r.right_top()], (1.0, p.shadow));
        painter.line_segment([r.left_top(), r.left_bottom()], (1.0, p.shadow));
        painter.line_segment([r.right_top(), r.right_bottom()], (1.0, p.light));
        painter.line_segment([r.left_bottom(), r.right_bottom()], (1.0, p.light));
    };

    if c.w <= 0 || c.h <= 0 {
        return;
    }
    let class = c.class.as_str();
    let is_static = class == "Static" || class.starts_with("CPT") || class.ends_with("Static");
    let is_edit = class.starts_with("ABD_Edit")
        || class.starts_with("ABD_SuperEdit")
        || class.starts_with("ABD_Dollars")
        || class == "Edit";
    let is_checkbox = class == "CPTCheckbox" || class == "ABD_Check";

    // Toolbar buttons are all-caps resource classes ("BUTTON"); a dialog's own
    // button is Win32's "Button", which has its own arm further down and can be
    // a radio or a checkbox. Matching the lot here drew every dialog radio as a
    // toolbar button with its caption underneath.
    if class != "Button" && class.to_ascii_uppercase().contains("BUTTON") {
        let is_check = c.style & 0x0000_000F == 0x0000_0002 || c.style & 0x0000_000F == 0x0000_0003;
        if is_check {
            let g = egui::Rect::from_min_size(r.min, egui::vec2(r.height(), r.height()));
            sunken(g);
            painter.text(
                egui::pos2(g.right() + 3.0 * scale, r.center().y),
                egui::Align2::LEFT_CENTER,
                c.text.replace('&', ""),
                font(scale),
                p.text,
            );
            return;
        }
        raised(r);
        let caption = toolbar_caption(&c.text).replace('&', "");
        if !caption.is_empty() {
            painter.text(
                egui::pos2(r.center().x, r.bottom() + 2.0),
                egui::Align2::CENTER_TOP,
                caption,
                font(scale),
                p.text,
            );
        }
        return;
    }

    if class == "ABD_ToolBackGnd" {
        painter.rect_filled(r, 0.0, p.toolbar_bg);
        return;
    }

    match class {
        _ if is_checkbox => {
            let g = egui::Rect::from_min_size(r.min, egui::vec2(r.height(), r.height()));
            sunken(g);
            painter.line_segment(
                [
                    g.left_top() + egui::vec2(g.width() * 0.25, g.height() * 0.6),
                    g.center_bottom() + egui::vec2(-g.width() * 0.05, -g.height() * 0.05),
                ],
                (1.5, p.text),
            );
            painter.text(
                egui::pos2(g.right() + 3.0 * scale, r.center().y),
                egui::Align2::LEFT_CENTER,
                c.text.replace('&', ""),
                font(scale),
                p.text,
            );
        }
        _ if is_edit => sunken(r),
        _ if is_static => {
            if c.w > 100 && c.h > 100 {
                painter.rect_filled(r, 0.0, p.body);
            }
            let align = if c.style & 0x200 != 0 {
                egui::Align2::CENTER_CENTER
            } else if c.style & 0x2 != 0 {
                egui::Align2::RIGHT_TOP
            } else if c.style & 0x1 != 0 {
                egui::Align2::CENTER_TOP
            } else {
                egui::Align2::LEFT_TOP
            };
            painter.text(
                align.pos_in_rect(&r),
                align,
                c.text.replace('&', ""),
                font(scale),
                p.text,
            );
        }
        "Button" => {
            let is_check =
                c.style & 0x0000_000F == 0x0000_0002 || c.style & 0x0000_000F == 0x0000_0003;
            let is_radio =
                c.style & 0x0000_000F == 0x0000_0004 || c.style & 0x0000_000F == 0x0000_0009;
            if is_check || is_radio {
                // Glyph box then caption, caption is the control text.
                let g = egui::Rect::from_min_size(r.min, egui::vec2(r.height(), r.height()));
                // A template records neither which radio starts nor whether a
                // box is ticked, so both are drawn empty rather than guessed.
                if is_radio {
                    painter.circle_stroke(g.center(), g.height() * 0.4, (1.0, p.shadow));
                } else {
                    sunken(g);
                }
                painter.text(
                    egui::pos2(g.right() + 3.0 * scale, r.center().y),
                    egui::Align2::LEFT_CENTER,
                    &c.text,
                    font(scale),
                    p.text,
                );
            } else if c.text.is_empty() {
                raised(r);
            } else if c.w <= 40 && c.h <= 24 {
                // Toolbar bitmap button: art is redrawn, never copied.
                raised(r);
                label(r.shrink(2.0 * scale), egui::Align2::CENTER_CENTER);
            } else {
                raised(r);
                label(r.shrink(2.0 * scale), egui::Align2::CENTER_CENTER);
            }
        }
        "Edit" => sunken(r),
        "Static" => {
            // SS_RIGHT = 0x2, SS_CENTER = 0x1, SS_CENTERIMAGE = 0x200.
            let align = if c.style & 0x200 != 0 {
                egui::Align2::CENTER_CENTER
            } else if c.style & 0x2 != 0 {
                egui::Align2::RIGHT_TOP
            } else if c.style & 0x1 != 0 {
                egui::Align2::CENTER_TOP
            } else {
                egui::Align2::LEFT_TOP
            };
            let text = c.text.replace('&', "");
            painter.text(align.pos_in_rect(&r), align, &text, font(scale), p.text);
        }
        "ComboBox" => {
            sunken(r);
            raised(egui::Rect::from_min_size(
                egui::pos2(r.right() - r.height() * 0.9, r.top() + 1.0),
                egui::vec2(r.height() * 0.9 - 1.0, r.height() - 2.0),
            ));
        }
        "ListBox" | "EListEdit" => {
            sunken(r);
            // Header row from a tab-separated caption, as the templates carry it.
            if c.text.contains('\t') {
                let hh = 11.0 * scale;
                let hdr = egui::Rect::from_min_size(r.min, egui::vec2(r.width(), hh));
                raised(hdr);
                let cols: Vec<&str> = c.text.split('\t').collect();
                let cw = r.width() / cols.len().max(1) as f32;
                for (i, name) in cols.iter().enumerate() {
                    let cr = egui::Rect::from_min_size(
                        egui::pos2(r.left() + i as f32 * cw, r.top()),
                        egui::vec2(cw, hh),
                    );
                    painter.text(
                        egui::pos2(cr.left() + 3.0 * scale, cr.center().y),
                        egui::Align2::LEFT_CENTER,
                        name,
                        font(scale),
                        p.text,
                    );
                    painter.line_segment([cr.left_top(), cr.left_bottom()], (1.0, p.shadow));
                }
                // Body rows: horizontal rules only, columns are drawn above.
                let body = egui::Rect::from_min_max(egui::pos2(r.left(), hdr.bottom()), r.max);
                let m = theme::DialogMetrics::at(scale);
                let rh = m.row_height;
                let mut y = body.top() + rh;
                while y < body.bottom() {
                    painter.line_segment(
                        [egui::pos2(body.left(), y), egui::pos2(body.right(), y)],
                        (m.border_width, m.grid_line),
                    );
                    y += rh;
                }
            }
        }
        _ => raised(r),
    }
}
