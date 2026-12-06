//! The two date forms the reference's windows use, and today's date.
use figtree_core::arap::Date;

#[test]
fn the_journal_window_shows_the_short_form_and_the_invoice_windows_the_long_one() {
    let d = Date::parse("2026-12-06").unwrap();
    assert_eq!(d.us_short(), "12/6/26");
    assert_eq!(d.us_long(), "12/6/2026");
}

#[test]
fn today_is_a_real_date_this_century() {
    let today = Date::today();
    assert!((2024..2100).contains(&today.year), "{today:?}");
    assert!((1..=12).contains(&today.month));
    assert!((1..=31).contains(&today.day));
}
