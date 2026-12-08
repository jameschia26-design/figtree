//! Maintain Units/Measures (dialog template `pawlegacy.dll:865`, 375 x 220).
//!
//! The window is the template's: the U/M ID box with its record arrows, the
//! description, the Inactive tick, the number of stocking units, the grid of
//! saved units, and Close/Save/Erase/Change ID/Ne/Help.
//!
//! Units are what an inventory item's "Stocking U/M" names, so the same rule
//! applies as everywhere else: an unknown or empty ID is refused, never
//! invented, and the refusal is a code because the reference's own sentence was
//! not captured.

pub const TITLE: &str = "Maintain Units/Measures";
pub const ID_LABEL: &str = "U/M I&D:";
pub const DESCRIPTION_LABEL: &str = "Descri&ption: ";
pub const INACTIVE_LABEL: &str = "Inactive";
pub const STOCKING_LABEL: &str = "N&umber of Stocking Units:";
pub const BUTTONS: [&str; 6] = ["Close", "Save", "Erase", "Change ID", "Ne", "Help"];

/// One saved unit of measure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub id: String,
    pub description: String,
    pub inactive: bool,
    /// How many of the base unit one stocking unit holds; 1 when unset.
    pub stocking_units: u32,
}

impl Unit {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            description: String::new(),
            inactive: false,
            stocking_units: 1,
        }
    }
}

/// Why a save was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    NoId,
    ZeroStockingUnits,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaintainUnits {
    pub units: Vec<Unit>,
    /// The unit being edited.
    pub draft: Unit,
    pub problem: Option<Problem>,
    pub save_requested: bool,
}

impl Default for Unit {
    fn default() -> Self {
        Self::new("")
    }
}

impl MaintainUnits {
    pub fn new() -> Self {
        Self::default()
    }

    /// Save the draft. An ID that is already in the list is the same unit being
    /// edited, so it is replaced; only an empty ID or a zero stocking count is
    /// refused.
    pub fn save(&mut self) -> bool {
        self.problem = None;
        let id = self.draft.id.trim().to_ascii_uppercase();
        if id.is_empty() {
            self.problem = Some(Problem::NoId);
            return false;
        }
        if self.draft.stocking_units == 0 {
            self.problem = Some(Problem::ZeroStockingUnits);
            return false;
        }
        let mut saved = self.draft.clone();
        saved.id = id.clone();
        match self
            .units
            .iter_mut()
            .find(|unit| unit.id.eq_ignore_ascii_case(&id))
        {
            Some(existing) => *existing = saved,
            None => self.units.push(saved),
        }
        true
    }

    /// Erase the unit with this ID. Returns whether anything was removed.
    pub fn erase(&mut self, id: &str) -> bool {
        let before = self.units.len();
        self.units
            .retain(|unit| !unit.id.eq_ignore_ascii_case(id.trim()));
        before != self.units.len()
    }

    /// Change a unit's ID, keeping its other fields. Fails when the new ID is
    /// taken or empty.
    pub fn change_id(&mut self, old: &str, new: &str) -> bool {
        let new = new.trim().to_ascii_uppercase();
        if new.is_empty() || self.units.iter().any(|unit| unit.id == new) {
            return false;
        }
        match self
            .units
            .iter_mut()
            .find(|unit| unit.id.eq_ignore_ascii_case(old.trim()))
        {
            Some(unit) => {
                unit.id = new;
                true
            }
            None => false,
        }
    }

    /// The unit an inventory item's stocking U/M refers to.
    pub fn lookup(&self, id: &str) -> Option<&Unit> {
        self.units
            .iter()
            .find(|unit| unit.id.eq_ignore_ascii_case(id.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_unit(id: &str) -> MaintainUnits {
        let mut list = MaintainUnits::new();
        list.draft = Unit::new(id);
        assert!(list.save());
        list
    }

    #[test]
    fn a_saved_unit_is_found_and_its_id_is_uppercased() {
        let mut list = MaintainUnits::new();
        list.draft = Unit::new("ea");
        list.draft.description = "Each".into();
        assert!(list.save());
        assert_eq!(list.units[0].id, "EA");
        assert_eq!(list.lookup("ea").map(|unit| unit.id.as_str()), Some("EA"));
    }

    #[test]
    fn an_empty_id_or_zero_stock_is_refused() {
        let mut list = MaintainUnits::new();
        assert!(!list.save());
        assert_eq!(list.problem, Some(Problem::NoId));
        list.draft = Unit::new("BOX");
        list.draft.stocking_units = 0;
        assert!(!list.save());
        assert_eq!(list.problem, Some(Problem::ZeroStockingUnits));
        assert!(list.units.is_empty());
        list.draft.stocking_units = 1;
        assert!(list.save());
        assert_eq!(list.units.len(), 1);
    }

    #[test]
    fn re_saving_the_same_unit_updates_rather_than_duplicates() {
        let mut list = with_unit("BOX");
        list.draft.description = "Box of 12".into();
        list.draft.stocking_units = 12;
        assert!(list.save());
        assert_eq!(list.units.len(), 1);
        assert_eq!(list.units[0].description, "Box of 12");
    }

    #[test]
    fn erase_and_change_id_work_on_the_saved_list() {
        let mut list = with_unit("BOX");
        assert!(list.change_id("BOX", "CTN"));
        assert_eq!(list.units[0].id, "CTN");
        assert!(!list.change_id("CTN", "CTN"));
        assert!(list.erase("ctn"));
        assert!(list.units.is_empty());
        assert!(!list.erase("CTN"));
    }
}
