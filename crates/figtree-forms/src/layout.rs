//! Layout: raw form units -> printable points, page assignment, z-order.
//!
//! The spec stores geometry in **1/100 inch** (page is 850 x 1100 for US
//! Letter, i.e. 8.5 x 11 in; `unit_note` says the same). There are 72 points to
//! the inch, so `points = units * 72 / 100` (integer, sub-point dropped).
//! Y is negative and measured from the page bottom, so
//! `y_from_top = page_height + y`.
use crate::model::{Align, Form, Item, ItemKind};
use crate::FieldSource;
use std::collections::BTreeMap;

pub const UNITS_PER_INCH: i32 = 100;
pub const POINTS_PER_INCH: i32 = 72;

pub fn units_to_points(units: i32) -> i32 {
    units * POINTS_PER_INCH / UNITS_PER_INCH
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone)]
pub struct PlacedItem {
    pub item: Item,
    /// Points, origin top-left of the page.
    pub rect: PointRect,
    /// False when the spec has no rect for this item (kept, not dropped).
    pub has_geometry: bool,
    /// Stream index; the spec has no explicit z field, so stream order is the
    /// only ordering evidence (later items paint over earlier ones).
    pub z: usize,
    /// Literal text, bound field value, or `{{field}}` when unbound.
    pub text: String,
    pub align: Align,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub number: usize,
    pub width_pt: i32,
    pub height_pt: i32,
    pub items: Vec<PlacedItem>,
}

#[derive(Debug, Clone)]
pub struct Document {
    pub form: String,
    pub pages: Vec<Page>,
}

/// Repeated bands: layer name -> number of copies printed down the form.
#[derive(Debug, Clone, Default)]
pub struct LayoutOptions {
    pub repeat_bands: BTreeMap<String, usize>,
}

const MAX_BAND_COPIES: usize = 64;

/// Resolve an item's printable string.
///
/// Only data items carry a field reference (their `name`), so only those consult
/// the source. Text items are literal labels: `{{...}}` inside them is not
/// substituted. Unbound data fields keep a visible `{{field}}` placeholder.
pub fn resolve(item: &Item, source: &FieldSource) -> String {
    match item.field_ref() {
        Some(field) => source
            .value(field)
            .unwrap_or_else(|| format!("{{{{{field}}}}}")),
        None => item.text.clone().unwrap_or_else(|| item.name.clone()),
    }
}

fn band_height_units(form: &Form, layer: &str) -> i32 {
    let mut top = i32::MIN;
    let mut bottom = i32::MAX;
    for item in form.items.iter().filter(|i| i.layer() == layer) {
        if let Some(r) = item.rect {
            top = top.max(r.y + r.h);
            bottom = bottom.min(r.y);
        }
    }
    if top == i32::MIN {
        0
    } else {
        (top - bottom).max(1)
    }
}

pub fn layout(name: &str, form: &Form, source: &FieldSource, options: &LayoutOptions) -> Document {
    let page_h = form.page.height_units.max(1);
    let page_w = form.page.width_units.max(1);
    let mut block_heights: BTreeMap<String, i32> = BTreeMap::new();
    let mut placed: Vec<(usize, PlacedItem)> = Vec::new();

    for (z, item) in form.items.iter().enumerate() {
        let copies = options
            .repeat_bands
            .get(item.layer())
            .copied()
            .unwrap_or(1)
            .clamp(1, MAX_BAND_COPIES);
        let block_h = if copies > 1 {
            *block_heights
                .entry(item.layer().to_string())
                .or_insert_with(|| band_height_units(form, item.layer()))
        } else {
            0
        };
        let text = resolve(item, source);
        for copy in 0..copies {
            let mut p = PlacedItem {
                item: item.clone(),
                rect: PointRect::default(),
                has_geometry: item.rect.is_some(),
                z,
                text: text.clone(),
                align: item.align(),
            };
            let (page, y_units) = match item.rect {
                None => (0, 0),
                Some(r) => {
                    // Continuous paper: repeated bands walk down the sheet and
                    // the page break falls where it falls.
                    let abs_y = page_h + r.y + copy as i32 * block_h;
                    let page = abs_y.max(0) / page_h;
                    (page as usize, abs_y.max(0) % page_h)
                }
            };
            if let Some(r) = item.rect {
                p.rect = PointRect {
                    x: units_to_points(r.x),
                    y: units_to_points(y_units),
                    w: units_to_points(r.w),
                    h: units_to_points(r.h),
                };
            }
            placed.push((page, p));
        }
    }

    let page_count = placed.iter().map(|(p, _)| *p + 1).max().unwrap_or(1);
    let mut pages: Vec<Page> = (0..page_count)
        .map(|n| Page {
            number: n,
            width_pt: units_to_points(page_w),
            height_pt: units_to_points(page_h),
            items: Vec::new(),
        })
        .collect();
    // Stable sort keeps stream order (z) inside each page.
    placed.sort_by_key(|(page, p)| (*page, p.z));
    for (page, p) in placed {
        pages[page].items.push(p);
    }
    Document {
        form: name.to_string(),
        pages,
    }
}

/// All item strings, for the rebrand test and for callers that only need text.
pub fn is_data(item: &Item) -> bool {
    item.kind() == ItemKind::Data
}
