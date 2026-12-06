//! Form (FRM) rendering: spec model -> laid-out pages -> text or SVG.
//!
//! Money is `figtree_core::money::Cents`. Output goes through
//! `rebrand::Rebrand::apply` exactly once per string.
pub mod layout;
pub mod model;
pub mod rebrand;
pub mod render;

use figtree_core::money::Cents;
use std::collections::BTreeMap;

pub use layout::{layout, Document, LayoutOptions, Page, PlacedItem, PointRect};
pub use model::{load, Form, Forms, Item, ItemKind, PageSpec, Rect};
pub use rebrand::Rebrand;
pub use render::{render_svg, render_text};

/// A printable field value: text as-is, or cents rendered `1,250.00`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    Text(String),
    Money(Cents),
}

impl FieldValue {
    pub fn display(&self) -> String {
        match self {
            FieldValue::Text(s) => s.clone(),
            FieldValue::Money(c) => c.display(),
        }
    }
}

/// Field name -> value. Names are the spec's data-item names
/// (e.g. "Vendor Name", "Check Amount").
#[derive(Debug, Clone, Default)]
pub struct FieldSource {
    values: BTreeMap<String, FieldValue>,
}

impl FieldSource {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, name: &str, value: impl Into<String>) -> &mut Self {
        self.values
            .insert(name.to_string(), FieldValue::Text(value.into()));
        self
    }

    pub fn set_money(&mut self, name: &str, value: Cents) -> &mut Self {
        self.values
            .insert(name.to_string(), FieldValue::Money(value));
        self
    }

    pub fn value(&self, name: &str) -> Option<String> {
        self.values.get(name).map(FieldValue::display)
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}
