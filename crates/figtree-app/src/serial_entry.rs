//! Serial Number Entry (dialog template `pawlegacy.dll:27440`, 264 x 290).
//!
//! Built from the template: the prompt, the number box, Add/Remove, the
//! "A&dd [n] consecutive serial numbers." row with its spin control, the list,
//! and the four buttons. The list is what the item window's Serial No button
//! would show for a serialised line; the template is the source, so nothing
//! here is claimed as observed.

pub const TITLE: &str = "Serial Number Entry";
pub const PROMPT: &str = "&Enter a serial number to add.";
pub const CONSECUTIVE: &str = "consecutive serial numbers.";
pub const BUTTONS: [&str; 4] = ["&OK", "OK / &Next", "&Cancel", "&Help"];

/// Why an Add did nothing, kept as a variant rather than a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The number is already in the list.
    Duplicate(String),
    /// The number has no trailing digits, so a run cannot continue.
    NoTrailingDigits(String),
}

/// The dialog's contents.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SerialEntry {
    pub entry: String,
    /// The spin box: how many consecutive numbers to add at once.
    pub consecutive: u16,
    pub serials: Vec<String>,
    /// What went wrong, as a variant. The reference's own wording for the
    /// message line was not captured, so no sentence is put into the UI here.
    pub problem: Option<Problem>,
    pub ok_requested: bool,
    pub next_requested: bool,
}

impl SerialEntry {
    pub fn new() -> Self {
        Self {
            consecutive: 1,
            ..Self::default()
        }
    }

    /// Add the typed number, or a run of them when the spin box is above one.
    /// Returns how many numbers were added.
    pub fn add(&mut self) -> usize {
        let text = self.entry.trim().to_string();
        if text.is_empty() {
            return 0;
        }
        let count = self.consecutive.max(1);
        let mut added = 0;
        for step in 0..count {
            let next = if step == 0 {
                Some(text.clone())
            } else {
                bump(&text, step)
            };
            match next {
                Some(number) if !self.serials.contains(&number) => {
                    self.serials.push(number);
                    added += 1;
                }
                Some(number) => {
                    self.problem = Some(Problem::Duplicate(number));
                }
                None => {
                    // Trailing digits were exhausted; nothing more can follow.
                    self.problem = Some(Problem::NoTrailingDigits(text.clone()));
                    break;
                }
            }
        }
        added
    }

    /// Remove the serial at `index`, if there is one.
    pub fn remove(&mut self, index: usize) -> bool {
        if index < self.serials.len() {
            self.serials.remove(index);
            true
        } else {
            false
        }
    }
}

/// Raise the trailing digits of `serial` by `step`, keeping the leading text,
/// so `A-0009` + 1 is `A-0010` and `100` + 2 is `102`.
fn bump(serial: &str, step: u16) -> Option<String> {
    let split = serial
        .char_indices()
        .rev()
        .find(|(_, c)| !c.is_ascii_digit())
        .map(|(index, c)| index + c.len_utf8())
        .unwrap_or(0);
    let (head, digits) = serial.split_at(split);
    if digits.is_empty() {
        return None;
    }
    let value: u64 = digits.parse().ok()?;
    let widened = value.checked_add(u64::from(step))?;
    Some(format!("{head}{widened:0width$}", width = digits.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_number_adds_one_entry() {
        let mut entry = SerialEntry::new();
        entry.entry = "SN-0001".into();
        assert_eq!(entry.add(), 1);
        assert_eq!(entry.serials, vec!["SN-0001".to_string()]);
        assert!(entry.problem.is_none());
    }

    #[test]
    fn the_spin_box_adds_a_run_of_consecutive_numbers() {
        let mut entry = SerialEntry::new();
        entry.entry = "A-0008".into();
        entry.consecutive = 3;
        assert_eq!(entry.add(), 3);
        assert_eq!(entry.serials, vec!["A-0008", "A-0009", "A-0010"]);
    }

    #[test]
    fn an_empty_box_adds_nothing_and_a_duplicate_is_reported() {
        let mut entry = SerialEntry::new();
        assert_eq!(entry.add(), 0);
        entry.entry = "7".into();
        assert_eq!(entry.add(), 1);
        entry.consecutive = 3;
        assert_eq!(entry.add(), 2, "7 is a duplicate, 8 and 9 are new");
        assert_eq!(entry.serials, vec!["7", "8", "9"]);
        entry.consecutive = 1;
        entry.entry = "7".into();
        assert_eq!(entry.add(), 0);
        assert_eq!(entry.problem, Some(Problem::Duplicate("7".to_string())));
    }

    #[test]
    fn a_serial_without_digits_cannot_be_incremented() {
        let mut entry = SerialEntry::new();
        entry.entry = "ABC".into();
        entry.consecutive = 2;
        assert_eq!(entry.add(), 1);
        assert_eq!(entry.serials, vec!["ABC".to_string()]);
        assert_eq!(
            entry.problem,
            Some(Problem::NoTrailingDigits("ABC".to_string()))
        );
    }

    #[test]
    fn remove_takes_the_entry_at_the_index() {
        let mut entry = SerialEntry::new();
        entry.entry = "1".into();
        entry.add();
        entry.entry = "2".into();
        entry.add();
        assert!(entry.remove(0));
        assert_eq!(entry.serials, vec!["2".to_string()]);
        assert!(!entry.remove(5));
    }
}
