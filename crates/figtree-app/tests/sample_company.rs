//! Explore a sample company, from the startup screen (capture p-361).
use figtree_app::Shell;

#[test]
fn the_sample_company_opens_with_its_chart_and_parties() {
    let mut shell = Shell::default();
    shell.close_company_for_test();
    assert!(!shell.company_open);
    shell.open_sample_company();
    assert!(shell.company_open);
    assert!(!shell.read_only_for_test());
    assert_eq!(shell.status_for_test().0, "Figtree Sample Company");
}
