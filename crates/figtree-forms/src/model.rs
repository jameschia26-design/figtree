//! Typed model for `spec/forms.json` (FRM OLE streams from the reference CD).
//!
//! The extractor emits one entry per form file, each with a page description and
//! a stream-ordered item list. Item `kind` is the only type marker present
//! (`text` / `data`); numeric type codes are not extracted yet, so any other
//! code is kept as `ItemKind::Other` together with its raw string and
//! geometry rather than dropped.
use serde::Deserialize;
use std::collections::BTreeMap;

/// All forms keyed by file name, in spec order.
pub type Forms = BTreeMap<String, Form>;

#[derive(Debug, Clone, Deserialize)]
pub struct Form {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub form_type: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub page: PageSpec,
    #[serde(default)]
    pub items: Vec<Item>,
}

/// Page size in 1/100 inch ("raw form units"): 850 x 1100 for US Letter.
#[derive(Debug, Clone, Deserialize)]
pub struct PageSpec {
    #[serde(default = "letter_width")]
    pub width_units: i32,
    #[serde(default = "letter_height")]
    pub height_units: i32,
    #[serde(default)]
    pub orientation: String,
    #[serde(default)]
    pub unit_note: String,
}

const fn letter_width() -> i32 {
    850
}

const fn letter_height() -> i32 {
    1100
}

impl Default for PageSpec {
    fn default() -> Self {
        Self {
            width_units: letter_width(),
            height_units: letter_height(),
            orientation: String::new(),
            unit_note: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Rect {
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub w: i32,
    #[serde(default)]
    pub h: i32,
}

/// Geometry is absent for some items; the raw item is still kept.
#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    #[serde(rename = "kind", default)]
    pub kind_code: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub layer: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub align: Option<String>,
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default)]
    pub font_height: Option<i32>,
    #[serde(default)]
    pub rect: Option<Rect>,
    #[serde(default)]
    pub confidence: String,
}

impl Item {
    /// Typed kind, derived from the raw code every time so the raw string is
    /// never lost.
    pub fn kind(&self) -> ItemKind {
        ItemKind::from_code(&self.kind_code)
    }

    /// Layer/band name; the spec uses null for ungrouped items.
    pub fn layer(&self) -> &str {
        self.layer.as_deref().unwrap_or("")
    }

    pub fn align(&self) -> Align {
        match self.align.as_deref().map(str::trim) {
            Some("Right") => Align::Right,
            Some("Center") | Some("Centre") => Align::Center,
            _ => Align::Left,
        }
    }

    /// Field reference for a data item: the spec names it in `name`
    /// (e.g. "Vendor Name"). Text items carry no field reference.
    pub fn field_ref(&self) -> Option<&str> {
        if self.kind() == ItemKind::Data && !self.name.is_empty() {
            Some(&self.name)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Text,
    Data,
    /// Unmapped type code: numeric code, or a stable hash for non-numeric codes.
    Other(u16),
}

impl ItemKind {
    pub fn from_code(code: &str) -> Self {
        match code.trim() {
            "text" | "Text" | "TEXT" => ItemKind::Text,
            "data" | "Data" | "DATA" => ItemKind::Data,
            other => match other.parse::<u16>() {
                Ok(n) => ItemKind::Other(n),
                // spec gap: item type codes are not extracted yet, so unknown
                // textual codes are hashed only to keep them distinguishable.
                Err(_) => ItemKind::Other(fnv1a_16(other)),
            },
        }
    }
}

fn fnv1a_16(s: &str) -> u16 {
    let mut hash: u32 = 0x811c_9dc5;
    for b in s.as_bytes() {
        hash ^= u32::from(*b);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    (hash & 0xffff) as u16
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Parse the extracted forms spec.
pub fn load(forms_json: &str) -> Result<Forms, serde_json::Error> {
    serde_json::from_str(forms_json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_codes_map_and_fall_back_to_other() {
        assert_eq!(ItemKind::from_code("text"), ItemKind::Text);
        assert_eq!(ItemKind::from_code("data"), ItemKind::Data);
        assert_eq!(ItemKind::from_code("31"), ItemKind::Other(31));
        assert!(matches!(
            ItemKind::from_code("widget"),
            ItemKind::Other(n) if n != 0
        ));
    }
}
