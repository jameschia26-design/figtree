//! Account Register asks for its date, then its GL account, in the reference's
//! own words (captures p-543, p-544).
use figtree_app::register::RegisterDraft;

#[test]
fn the_register_asks_for_the_date_then_the_gl_account() {
    let mut draft = RegisterDraft {
        date: "99/99/99".into(),
        ..RegisterDraft::default()
    };
    assert_eq!(
        draft.entry("1010", figtree_core::period::Period::new(2026, 12)),
        Err("You must enter a date.".to_string())
    );
    draft.date = "12/07/26".into();
    assert_eq!(
        draft.entry("1010", figtree_core::period::Period::new(2026, 12)),
        Err("You must enter a GL account.".to_string())
    );
    draft.offset_account = "3920".into();
    draft.amount = "0.00".into();
    assert_eq!(
        draft.entry("1010", figtree_core::period::Period::new(2026, 12)),
        Err("The amount must be more than zero.".to_string())
    );
}
