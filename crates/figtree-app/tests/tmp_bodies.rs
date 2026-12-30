use figtree_app::{Shell, SCREENS};

#[test]
fn print_bodies() {
    for (label, _id) in SCREENS {
        let mut shell = Shell::synthetic();
        shell.open_screen_with_menu("Tasks", label);
        println!("{label} => {:?}", shell.window_titles());
    }
}
