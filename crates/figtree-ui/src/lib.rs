//! Renders extracted Peachtree dialog templates with Win32-like metrics.
//!
//! Geometry comes from `spec/dialogs.json` (dialog units). Nothing here is
//! hand-placed: a template is the layout.

use serde::Deserialize;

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
    pub light: egui::Color32,
    pub shadow: egui::Color32,
    pub dark: egui::Color32,
    pub field: egui::Color32,
    pub text: egui::Color32,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            face: egui::Color32::from_rgb(0xD4, 0xD0, 0xC8),
            light: egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
            shadow: egui::Color32::from_rgb(0x80, 0x80, 0x80),
            dark: egui::Color32::from_rgb(0x40, 0x40, 0x40),
            field: egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
            text: egui::Color32::from_rgb(0x00, 0x00, 0x00),
        }
    }
}

fn font(scale: f32) -> egui::FontId {
    egui::FontId::proportional(11.0 * scale)
}

/// Control rectangles actually drawn, in dialog units: (id, x, y, w, h).
pub type Drawn = Vec<(u32, f32, f32, f32, f32)>;

/// Draw one dialog template into the current layer at origin (0,0).
pub fn render_dialog(ui: &mut egui::Ui, dlg: &Dialog, scale: f32) {
    render_dialog_traced(ui, dlg, scale, &mut Drawn::new());
}

/// Draw one dialog and record every control's unit rectangle as it is painted.
pub fn render_dialog_traced(ui: &mut egui::Ui, dlg: &Dialog, scale: f32, drawn: &mut Drawn) {
    let p = Palette::default();
    let w = dlu_x(dlg.cx, scale);
    let h = dlu_y(dlg.cy, scale);
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(w, h));
    let painter = ui.painter();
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
        let r = egui::Rect::from_min_size(
            rect.min + egui::vec2(dlu_x(c.x, scale), dlu_y(c.y, scale)),
            egui::vec2(dlu_x(c.w, scale), dlu_y(c.h, scale)),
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
        painter.text(
            align.pos_in_rect(&r),
            align,
            &c.text,
            font(scale),
            p.text,
        );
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

    if class.to_ascii_uppercase().contains("BUTTON") {
        let is_check = c.style & 0x0000_000F == 0x0000_0002
            || c.style & 0x0000_000F == 0x0000_0003;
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
            let is_check = c.style & 0x0000_000F == 0x0000_0002
                || c.style & 0x0000_000F == 0x0000_0003;
            let is_radio = c.style & 0x0000_000F == 0x0000_0004
                || c.style & 0x0000_000F == 0x0000_0009;
            if is_check || is_radio {
                // Glyph box then caption, caption is the control text.
                let g = egui::Rect::from_min_size(r.min, egui::vec2(r.height(), r.height()));
                if is_radio {
                    painter.circle_stroke(g.center(), g.height() * 0.4, (1.0, p.shadow));
                    painter.circle_filled(g.center(), g.height() * 0.18, p.text);
                } else {
                    sunken(g);
                    painter.line_segment(
                        [g.left_top() + g.size() * 0.2, g.left_bottom() + g.size() * 0.2],
                        (1.5, p.text),
                    );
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
            painter.text(
                align.pos_in_rect(&r),
                align,
                &text,
                font(scale),
                p.text,
            );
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
                let rh = 13.0 * scale;
                let mut y = body.top() + rh;
                while y < body.bottom() {
                    painter.line_segment(
                        [egui::pos2(body.left(), y), egui::pos2(body.right(), y)],
                        (1.0, egui::Color32::from_rgb(0xE0, 0xE0, 0xE0)),
                    );
                    y += rh;
                }
            }
        }
        _ => raised(r),
    }
}
