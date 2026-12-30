//! The program starts on its startup screen, and File > Close Company puts the
//! shell back on it.
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::Shell;

#[test]
fn a_fresh_launch_shows_the_chooser_with_no_company() {
    let shell = Shell::default();
    assert!(!shell.company_open);
    assert!(!shell.read_only_for_test());
    assert!(shell.window_titles().is_empty());
    assert_eq!(shell.status_for_test(), (String::new(), String::new()));
    assert_eq!(shell.company_name_for_test(), "");
    assert_eq!(shell.chart_size_for_test(), 0);
    assert_eq!(shell.record_counts_for_test(), [0; 5]);
    assert!(shell.party_codes_for_test().is_empty());

    let mut harness = Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    for word in [
        "Open an existing company",
        "Create a new company",
        "Other Tasks:",
        "\u{25b8} Explore a sample company",
        "\u{25b8} Convert from another accounting program",
        "File",
    ] {
        assert!(harness.query_by_label(word).is_some(), "no {word}");
    }
    for word in [
        "Business Status",
        "Reports & Forms",
        "SYNTHETIC PARITY FIXTURE",
    ] {
        assert!(harness.query_by_label(word).is_none(), "{word} is drawn");
    }
    assert!(!harness.state().company_open);
}

#[test]
fn closing_the_company_returns_to_the_startup_words() {
    let mut shell = Shell::synthetic();
    assert!(shell.company_open);
    shell.open_screen_with_menu("File", "Close Company");
    assert!(!shell.company_open);
    assert!(shell.window_titles().is_empty());
}

#[test]
fn open_previous_company_says_when_there_is_none() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "Open Previous Company");
    assert_eq!(
        shell.status_message(),
        "There is no previous company to open."
    );
    assert!(!shell.company_open);
}

#[test]
fn the_startup_screen_carries_only_its_own_four_menus() {
    let shell = Shell::default();
    assert_eq!(
        shell.startup_menus_for_test(),
        ["File", "Options", "Services", "Help"]
    );
    assert_eq!(
        shell.startup_words_for_test(),
        [
            "Figtree Accounting",
            "Open an existing company",
            "Create a new company",
            "Other Tasks:",
            "Explore a sample company",
            "Convert from another accounting program",
        ]
    );
}
