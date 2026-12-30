//! Every menu leaf either opens a window or answers with a message. This is the
//! reach gate: no leaf may fall through silently.
use figtree_app::{load_menus, Shell};

#[test]
fn every_menu_leaf_opens_something_or_explains_itself() {
    let mut silent = Vec::new();
    for menu in &load_menus() {
        for item in &menu.items {
            let mut leaves = Vec::new();
            collect(item, &mut leaves);
            for leaf in leaves {
                if leaf.greyed {
                    continue;
                }
                let mut shell = Shell::synthetic();
                shell.open_screen_with_menu(&menu.text, &leaf.text);
                let opened = !shell.window_titles().is_empty();
                let said = !shell.status_message().trim().is_empty();
                if !opened && !said {
                    silent.push(format!("{} > {}", menu.text, leaf.text));
                }
            }
        }
    }
    assert!(silent.is_empty(), "leaves that did nothing: {silent:#?}");
}

fn collect(item: &figtree_app::MenuItem, out: &mut Vec<figtree_app::MenuItem>) {
    if item.items.is_empty() {
        out.push(item.clone());
    } else {
        for child in &item.items {
            collect(child, out);
        }
    }
}
