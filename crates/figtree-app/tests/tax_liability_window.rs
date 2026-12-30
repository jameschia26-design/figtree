//! The Tax Liability Report opens from the selector and prints its columns.
use figtree_app::Shell;

#[test]
fn the_tax_liability_report_opens_with_its_columns() {
    let mut shell = Shell::synthetic();
    shell.open_report_selector(Some("Payroll"));
    shell.select_report_for_test("Payroll", "Tax Liability Report");
    shell.display_selected_report_for_test();
    let text = shell.report_text_for_test("Tax Liability Report");
    for title in ["Tax Liability Report", "Adj Gross", "CPF", "SDL", "SHG"] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}
