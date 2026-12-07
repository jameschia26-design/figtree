//! File > New Company walks the reference's pages and creates a company.
use figtree_app::Shell;

#[test]
fn the_wizard_opens_on_the_introduction_page() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "New Company...");
    assert_eq!(
        shell.window_titles(),
        vec!["Create a New Company - Introduction".to_string()]
    );
}

#[test]
fn finishing_creates_the_named_company_with_its_chart() {
    let mut shell = Shell::default();
    shell.open_screen_with_menu("File", "New Company...");
    // Introduction, then the product choice, then the page that wants a name.
    shell
        .new_company_next_for_test()
        .expect("to the product page");
    shell
        .new_company_next_for_test()
        .expect("to the information page");
    assert_eq!(
        shell.new_company_next_for_test(),
        Err("You must enter a value in the Company Name field before continuing.".to_string())
    );
    shell.set_new_company_name_for_test("JAMES TRADING");
    for _ in 0..7 {
        shell.new_company_next_for_test().expect("next");
    }
    shell.finish_new_company_for_test();
    assert_eq!(shell.company_name_for_test(), "JAMES TRADING");
    assert!(shell.chart_size_for_test() >= 8);
}
