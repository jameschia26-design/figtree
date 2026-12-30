//! The Reports & Forms menu opens the reference's selector and routes reports
//! with a builder to their own window.
use figtree_app::{MenuItem, Shell};

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: "p-124-reports-forms-menu-company.png".into(),
    }
}

#[test]
fn the_selector_opens_from_the_reports_menu() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    assert_eq!(shell.window_titles(), vec!["Select a Report or Form"]);
}

#[test]
fn selecting_a_report_with_a_builder_opens_that_report() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Aged Payables");
    let message = shell.display_selected_report_for_test();
    assert!(message.contains("Displaying Aged Payables"), "{message}");
    assert!(shell.window_titles().contains(&"Aged Payables".into()));
}

#[test]
fn a_report_with_an_empty_result_opens_with_the_reference_empty_message() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Check Register");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Check Register"
    );
    assert!(shell
        .report_text_for_test("Check Register")
        .contains("This report contains no data."));
}

#[test]
fn the_vendor_list_lists_the_vendors_in_the_demo_file() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Vendor List");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Vendor List"
    );
    let text = shell.report_text_for_test("Vendor List");
    assert!(text.contains("Synthetic Vendor One"), "{text}");
    assert!(
        text.contains("Filter Criteria includes: Report order is by ID."),
        "{text}"
    );
}

#[test]
fn cash_requirements_shows_the_outstanding_bill_with_its_due_date() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Payable", "Cash Requirements");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Cash Requirements"
    );
    let text = shell.report_text_for_test("Cash Requirements");
    assert!(text.contains("B-1"), "{text}");
    assert!(text.contains("500.00"), "{text}");
    assert!(text.contains("As of "), "{text}");
}

#[test]
fn the_customer_list_and_ledgers_open_with_the_reference_empty_sentence() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Receivable", "Customer List");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Customer List"
    );
    let text = shell.report_text_for_test("Customer List");
    assert!(
        text.contains("1) Customers only. Report order is by ID."),
        "{text}"
    );
    assert!(text.contains("Customer ID"), "{text}");

    shell.select_report_for_test("Accounts Receivable", "Customer Ledgers");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Customer Ledgers"
    );
    let text = shell.report_text_for_test("Customer Ledgers");
    assert!(!text.contains("Paid"), "{text}");
    assert!(text.contains("Customer ID"), "{text}");
}

#[test]
fn the_invoice_register_matches_the_reference_fixture_invoice() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Receivable", "Invoice Register");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Invoice Register"
    );
    let text = shell.report_text_for_test("Invoice Register");
    assert!(text.contains("INV-1"), "{text}");
    assert!(text.contains("12/6/26"), "{text}");
    assert!(text.contains("1,000.00"), "{text}");
}

#[test]
fn aged_receivables_shows_the_fixture_invoice_in_the_first_bucket() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("Accounts Receivable", "Aged Receivables");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Aged Receivables"
    );
    let text = shell.report_text_for_test("Aged Receivables");
    assert!(text.contains("SYN-C1"), "{text}");
    assert!(text.contains("INV-1"), "{text}");
    assert!(text.contains("1,000.00"), "{text}");
    assert!(text.contains("Customer ID"), "{text}");
    assert!(text.contains("Bill To Contact"), "{text}");
}

#[test]
fn the_chart_of_accounts_report_prints_the_reference_chart() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("General Ledger", "Chart of Accounts");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Chart of Accounts"
    );
    let text = shell.report_text_for_test("Chart of Accounts");
    assert!(text.contains("Cash on Hand"), "{text}");
    assert!(text.contains("Equity-doesn't close"), "{text}");
    assert!(text.contains("Accounts Receivable"), "{text}");
}

#[test]
fn the_cash_account_register_runs_a_balance_from_the_general_journal() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("General Ledger", "Cash Account Register");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying Cash Account Register"
    );
    let text = shell.report_text_for_test("Cash Account Register");
    assert!(text.contains("1010 - Cash on Hand"), "{text}");
    assert!(text.contains("5,000.00"), "{text}");
    assert!(text.contains("3,000.00"), "{text}");
}

#[test]
fn a_non_january_income_statement_splits_the_month_from_the_fiscal_year_to_date() {
    use figtree_core::account::{AccountType, Chart};
    use figtree_core::journal::{JournalEntry, JournalRow};
    use figtree_core::money::Cents;
    use figtree_core::period::{Period, PeriodSettings};
    use figtree_store::CompanyDb;
    use uuid::Uuid;

    let dir = std::env::temp_dir().join(format!("figtree-income-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("fiscal.figtree");
    {
        let mut db = CompanyDb::open(&path).unwrap();
        db.create_company(
            "Synthetic Fiscal Year",
            &PeriodSettings::new(4, Period::new(2027, 1)),
            true,
            true,
        )
        .unwrap();
        for (number, description, kind) in [
            ("1010", "Cash on Hand", AccountType::Cash),
            (
                "1100",
                "Accounts Receivable",
                AccountType::AccountsReceivable,
            ),
            ("2000", "Accounts Payable", AccountType::AccountsPayable),
            (
                "3100",
                "Retained Earnings",
                AccountType::EquityRetainedEarnings,
            ),
            ("4000", "Sales", AccountType::Income),
            ("5000", "Cost of Sales", AccountType::CostOfSales),
            ("6000", "Rent", AccountType::Expenses),
        ] {
            db.add_account(&Chart::new_account(number, description, kind))
                .unwrap();
        }
        // Fiscal 2026 runs April 2026 to March 2027, so January 2027 is its
        // tenth period.
        for (date, period, posted, debit, credit, text) in [
            ("03/10/26", (2025, 12), true, "1100", "4000", "888.00"),
            ("05/10/26", (2026, 2), true, "1100", "4000", "1,000.00"),
            ("01/15/27", (2026, 10), true, "1100", "4000", "400.00"),
            ("01/16/27", (2026, 10), true, "5000", "2000", "100.00"),
            ("01/17/27", (2026, 10), true, "6000", "2000", "50.00"),
            ("01/18/27", (2026, 10), false, "1100", "4000", "999.00"),
            ("02/10/27", (2026, 11), true, "1100", "4000", "700.00"),
        ] {
            let amount = Cents::from_str_amount(text).unwrap();
            db.save_journal(&JournalEntry {
                id: Uuid::new_v4(),
                date: date.into(),
                period: Period::new(period.0, period.1),
                reference: String::new(),
                description: String::new(),
                reversing: false,
                rows: vec![
                    JournalRow::debit(debit, "", amount),
                    JournalRow::credit(credit, "", amount),
                ],
                posted,
            })
            .unwrap();
        }
    }

    let mut shell = Shell::default();
    shell.close_company_for_test();
    shell.open_company_picker_in(&dir);
    shell.open_chosen_company(0);
    assert_eq!(shell.company_name_for_test(), "Synthetic Fiscal Year");

    shell.open_report_selector(Some("Financial Statements"));
    shell.select_report_for_test("Financial Statements", "<Standard> Income Stmnt");
    shell.display_selected_report_for_test();
    let text = shell.report_text_for_test("Income Statement");
    assert!(
        text.contains("For the Twelve Months Ending Jan 31, 2027"),
        "{text}"
    );
    assert!(text.contains("Current Month"), "{text}");
    assert!(text.contains("Year to Date"), "{text}");
    let cell = |line: &str, index: usize| {
        let (start, width) = [(0, 34), (35, 13), (49, 8), (58, 13), (72, 8)][index];
        line.chars()
            .skip(start)
            .take(width)
            .collect::<String>()
            .trim()
            .to_string()
    };
    let line = |label: &str| {
        text.lines()
            .find(|line| line.trim_start().starts_with(label))
            .unwrap_or_else(|| panic!("no {label} row in\n{text}"))
    };
    for (label, current, current_pct, ytd, ytd_pct) in [
        ("Total Revenues", "400.00", "100.00", "1,400.00", "100.00"),
        ("Total Cost of Sales", "100.00", "25.00", "100.00", "7.14"),
        ("Gross Profit", "300.00", "75.00", "1,300.00", "92.85"),
        ("Total Expenses", "50.00", "12.50", "50.00", "3.57"),
        ("Net Income", "250.00", "62.50", "1,250.00", "89.28"),
    ] {
        let row = line(label);
        assert_eq!(cell(row, 1), current, "{label} current month");
        assert_eq!(cell(row, 2), current_pct, "{label} current percent");
        assert_eq!(cell(row, 3), ytd, "{label} year to date");
        assert_eq!(cell(row, 4), ytd_pct, "{label} year to date percent");
    }
    drop(shell);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn the_trial_balance_reproduces_the_reference_figures_to_the_cent() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Select a Report or Form...")));
    shell.select_report_for_test("General Ledger", "General Ledger Trial Balance");
    assert_eq!(
        shell.display_selected_report_for_test(),
        "Displaying General Ledger Trial Balance"
    );
    let text = shell.report_text_for_test("General Ledger Trial Balance");
    for expected in [
        "3,000.00", "2,250.00", "2,000.00", "500.00", "5,000.00", "7,750.00",
    ] {
        assert!(text.contains(expected), "missing {expected} in\n{text}");
    }
    assert!(text.contains("Total:"), "{text}");
}
