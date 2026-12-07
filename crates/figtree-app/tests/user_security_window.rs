//! Maintain > Users > Set Up Security: the User Security window.
use figtree_app::users;

#[test]
fn every_button_but_new_user_waits_for_a_user_to_be_picked() {
    let mut window = users::UsersWindow::default();
    assert!(window.enabled("New User"));
    assert!(!window.enabled("Delete User"));
    assert!(!window.enabled("Password Options"));
    window.selected = Some(0);
    assert!(window.enabled("Delete User"));
    assert!(window.enabled("Reset Password"));
    assert_eq!(users::TABS, ["User List", "Crystal Reports/Data Access"]);
    assert!(users::NOTE_EMPTY.ends_with("click the \"New user\" button."));
}
