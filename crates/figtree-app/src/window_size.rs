//! The size each window opens at, measured from its capture.
//!
//! A window that sizes to its content opens shorter or narrower than the
//! reference, which keeps empty space: before this table every window floored at
//! one width and Company Information was 171 px too short. The numbers come from
//! `tools/parity/frames.py`, which reads the window's title bar and side border in
//! the capture and compares them with our render.

/// (window title, width, height) in pixels, as the capture measures the frame.
pub const MEASURED: [(&str, f32, f32); 14] = [
    ("Maintain Company Information", 532.0, 395.0),
    ("Void Existing Checks", 511.0, 286.0),
    ("General Ledger Defaults", 447.0, 382.0),
    ("Change Accounting Period", 445.0, 555.0),
    ("Job Defaults", 556.0, 364.0),
    ("Find Transactions", 626.0, 506.0),
    (
        "Select for Purchase Orders - Filter Selection",
        664.0,
        429.0,
    ),
    ("Statement/Invoices Defaults", 442.0, 452.0),
    ("Write Checks", 727.0, 421.0),
    ("Payments", 727.0, 483.0),
    ("Inventory Adjustments", 727.0, 324.0),
    ("Account Reconciliation", 727.0, 662.0),
    ("Account Register", 689.0, 430.0),
    ("Calculate Finance Charges", 412.0, 190.0),
];

/// The measured size for a window, or `None` when its capture has not been
/// measured yet.
pub fn measured(title: &str) -> Option<(f32, f32)> {
    MEASURED
        .iter()
        .find(|(name, _, _)| *name == title)
        .map(|(_, width, height)| (*width, *height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_measured_window_is_a_plausible_size() {
        for (name, width, height) in MEASURED {
            assert!(width >= 300.0 && width <= 900.0, "{name}: {width}");
            assert!(height >= 150.0 && height <= 700.0, "{name}: {height}");
        }
        assert_eq!(measured("Payments"), Some((727.0, 483.0)));
        assert_eq!(measured("Not a window"), None);
    }
}
