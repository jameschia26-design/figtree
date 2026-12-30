//! A hub page's links open the windows and reports their captions name.
use figtree_app::Shell;

#[test]
fn the_status_page_links_open_their_targets() {
    for (link, expected) in [
        ("View Account List", "Account List"),
        ("View Sales Invoices List", "Sales/Invoicing"),
        ("View Purchases List", "Purchases/Receive Inventory"),
        ("Receive Money", "Select a Cash Account"),
        ("Make a Payment", "Select a Cash Account"),
        ("Set up a Budget", "Maintain Budgets"),
        (
            "Reconcile Accounts and Import Bank Statements",
            "Account Reconciliation - Cash on Hand",
        ),
    ] {
        let mut shell = Shell::synthetic();
        shell.open_link(link);
        assert_eq!(
            shell.window_titles().first().map(String::as_str),
            Some(expected),
            "{link}"
        );
    }
}

#[test]
fn a_report_link_opens_the_report_chooser() {
    let mut shell = Shell::synthetic();
    shell.open_link("View Balance Sheet");
    assert!(
        shell
            .window_titles()
            .iter()
            .any(|title| title.contains("Select a Report")),
        "titles: {:?}",
        shell.window_titles()
    );
}

#[test]
fn a_link_the_pages_do_not_have_only_says_its_name() {
    let mut shell = Shell::synthetic();
    shell.open_link("Checks & Forms");
    assert!(shell.window_titles().is_empty());
    assert_eq!(shell.status_message(), "Checks & Forms");
}
