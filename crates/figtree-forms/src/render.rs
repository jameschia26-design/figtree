//! Rebranding and print backends.
//!
//! Every string that reaches a page goes through `Rebrand::apply` — the single
//! rewrite point. Rules come from `spec/rebrand.json`.
use crate::layout::{Document, Page, PlacedItem};
use crate::model::Align;
use crate::rebrand::Rebrand;

// ---------------------------------------------------------------- plain text

/// 10 cpi / 6 lpi pagination. Columns and rows are derived from the page size
/// instead of hard-coded, so a Letter page gives 85 columns x 66 rows.
pub fn text_page_layout(page: &Page) -> (usize, usize) {
    let cols = (page.width_pt * 10 / 72).max(1) as usize;
    let rows = (page.height_pt * 6 / 72).max(1) as usize;
    (cols, rows)
}

fn put(
    grid: &mut [Vec<char>],
    row: usize,
    col: usize,
    text: &str,
    align: Align,
    width_chars: usize,
) {
    if row >= grid.len() || col >= grid[row].len() {
        return;
    }
    let width = width_chars.min(grid[row].len() - col).max(1);
    let mut chars: Vec<char> = text.chars().collect();
    chars.truncate(width);
    let start = match align {
        Align::Left => col,
        Align::Right => col + width.saturating_sub(chars.len()),
        Align::Center => col + width.saturating_sub(chars.len()) / 2,
    };
    for (i, ch) in chars.into_iter().enumerate() {
        if let Some(cell) = grid.get_mut(row).and_then(|r| r.get_mut(start + i)) {
            *cell = ch;
        }
    }
}

/// Render one text page: item text on a fixed character grid, then the footer
/// with the form name and `Page n of m`.
pub fn render_text_page(
    page: &Page,
    form_name: &str,
    total: usize,
    rebrand: &Rebrand,
) -> Vec<String> {
    let (cols, rows) = text_page_layout(page);
    let mut grid = vec![vec![' '; cols]; rows];
    for item in &page.items {
        if !item.has_geometry {
            continue;
        }
        let text = rebrand.apply(&item.text);
        let row = (item.rect.y * 6 / 72).clamp(0, i32::MAX) as usize;
        let col = (item.rect.x * 10 / 72).max(0) as usize;
        let width = (item.rect.w * 10 / 72).max(0) as usize;
        put(&mut grid, row, col, &text, item.align, width);
    }
    let mut lines: Vec<String> = grid
        .into_iter()
        .map(|r| r.into_iter().collect::<String>().trim_end().to_string())
        .collect();
    let footer = format!(
        "{}   Page {} of {}",
        rebrand.apply(form_name),
        page.number + 1,
        total
    );
    lines.push(footer);
    lines
}

/// Whole document as plain text, pages separated by a form feed.
pub fn render_text(doc: &Document, rebrand: &Rebrand) -> String {
    let total = doc.pages.len();
    let mut out = String::new();
    for (i, page) in doc.pages.iter().enumerate() {
        if i > 0 {
            out.push('\u{c}');
        }
        out.push_str(&render_text_page(page, &doc.form, total, rebrand).join("\n"));
    }
    out
}

// ---------------------------------------------------------------------- svg

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn anchor(align: Align) -> &'static str {
    match align {
        Align::Left => "start",
        Align::Center => "middle",
        Align::Right => "end",
    }
}

/// `font_height` is a LOGFONT-style pixel height (13 for body text); the exact
/// units are not decoded, so treat it as pixels at 96 dpi.
fn font_size_pt(item: &PlacedItem) -> i32 {
    let px = item.item.font_height.unwrap_or(13).abs().max(1);
    (px * 72 / 96).max(4)
}

pub fn render_svg_page(page: &Page, rebrand: &Rebrand) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n",
        w = page.width_pt,
        h = page.height_pt
    ));
    out.push_str("<g fill=\"#000000\">\n");
    for item in &page.items {
        if !item.has_geometry {
            continue;
        }
        let size = font_size_pt(item);
        let r = item.rect;
        out.push_str(&format!(
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#999999\"/>\n",
            r.x, r.y, r.w, r.h
        ));
        let text = escape(&rebrand.apply(&item.text));
        if text.is_empty() {
            continue;
        }
        let baseline = r.y + size * 8 / 10;
        let x = match item.align {
            Align::Left => r.x,
            Align::Center => r.x + r.w / 2,
            Align::Right => r.x + r.w,
        };
        out.push_str(&format!(
            "  <text x=\"{x}\" y=\"{baseline}\" font-size=\"{size}\" text-anchor=\"{anchor}\">{text}</text>\n",
            anchor = anchor(item.align)
        ));
    }
    out.push_str("</g>\n</svg>\n");
    out
}

/// One well-formed SVG document per page (no external assets).
pub fn render_svg(doc: &Document, rebrand: &Rebrand) -> Vec<String> {
    doc.pages
        .iter()
        .map(|p| render_svg_page(p, rebrand))
        .collect()
}
