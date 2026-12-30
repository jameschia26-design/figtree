//! Four everyday workflows driven only by what a person can do: pointer clicks
//! and typing on `Shell::ui`. The shell's `_for_test` methods set a fixture up
//! or read a result back; none of them fills a form, raises a request or runs
//! a handler.
//!
//! A target of its own, so it has its own process: opening a company resets the
//! process-wide system date, and unit tests in the library set that date. No
//! case here sets one, and every posting date is typed.
mod common;

use egui::accesskit::Role;
use egui_kittest::{kittest::Queryable, Harness, Node};
use figtree_app::Shell;
use figtree_core::account::{AccountType, Chart};
use figtree_core::arap::Date;
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::subledger::DocumentKind;
use figtree_store::CompanyDb;
use std::path::{Path, PathBuf};

type Desktop = Harness<'static, Shell>;

fn desktop(shell: Shell) -> Desktop {
    let mut desktop = Harness::builder()
        .with_size(egui::vec2(1600.0, 1200.0))
        .with_max_steps(16)
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    desktop.run();
    desktop
}

/// Clicks the one button with this caption, then draws a frame with no input so
/// what the click changed is on screen.
fn click(desktop: &mut Desktop, caption: &str) {
    let button = desktop.get_by_role_and_label(Role::Button, caption);
    button.click();
    desktop.run();
    desktop.step();
}

/// The text field on a caption's own row, nearest to its right. The forms do
/// not tie their captions to their fields, so the layout has to.
fn field_beside<'a>(desktop: &'a Desktop, caption: &'a str) -> Node<'a> {
    let caption_rect = desktop.get_by_role_and_label(Role::Label, caption).rect();
    desktop
        .query_all_by_role(Role::TextInput)
        .filter(|field| {
            let rect = field.rect();
            let same_row = rect.y_range().contains(caption_rect.center().y);
            same_row && rect.left() >= caption_rect.right()
        })
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("no field beside {caption}"))
}

/// The first text field under a grid heading.
fn field_under<'a>(desktop: &'a Desktop, heading: &'a str) -> Node<'a> {
    let heading_rect = desktop.get_by_role_and_label(Role::Label, heading).rect();
    desktop
        .query_all_by_role(Role::TextInput)
        .filter(|field| {
            let rect = field.rect();
            rect.top() >= heading_rect.center().y
                && rect.x_range().contains(heading_rect.left() + 4.0)
        })
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("no field under {heading}"))
}

/// Clicks a field and types over whatever it holds.
fn enter(
    desktop: &mut Desktop,
    find: for<'a> fn(&'a Desktop, &'a str) -> Node<'a>,
    caption: &str,
    text: &str,
) {
    find(desktop, caption).click();
    desktop.run();
    desktop.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    desktop.run();
    find(desktop, caption).type_text(text);
    desktop.run();
    assert_eq!(
        find(desktop, caption).value().as_deref(),
        Some(text),
        "{caption}"
    );
}

/// The stored journal lines with this reference, each as its date, account,
/// debit cents and credit cents.
fn postings(shell: &Shell, reference: &str) -> Vec<String> {
    shell
        .general_journal_rows()
        .into_iter()
        .filter(|row| row.number == reference)
        .map(|row| {
            let (debit, credit) = (row.debit.cents(), row.credit.cents());
            format!("{} {} {debit} {credit}", row.date, row.account_id)
        })
        .collect()
}

/// How many drawn labels read exactly as `line`, however it is spaced.
fn drawn(desktop: &Desktop, line: &str) -> usize {
    desktop
        .query_all_by_role(Role::Label)
        .filter_map(|label| label.value())
        .filter(|text| text.split_whitespace().eq(line.split_whitespace()))
        .count()
}

#[test]
fn invoice_save_posts_once() {
    let mut desktop = desktop(Shell::synthetic());
    click(&mut desktop, "Tasks");
    click(&mut desktop, "Sales/Invoicing...");
    assert_eq!(desktop.state().window_titles(), ["Sales/Invoicing"]);

    let before = desktop.state().record_counts_for_test();
    for (caption, text) in [
        ("Customer ID:", "Synthetic Customer One"),
        ("Date:", "12/21/2026"),
        ("Invoice No.", "SMOKE-INV"),
    ] {
        enter(&mut desktop, field_beside, caption, text);
    }
    for (heading, text) in [
        ("Quantity", "2"),
        ("Description", "Synthetic service"),
        ("Unit Price", "625.00"),
    ] {
        enter(&mut desktop, field_under, heading, text);
    }
    assert_eq!(
        desktop.state().record_counts_for_test(),
        before,
        "typing posts nothing"
    );

    click(&mut desktop, "Save");
    let shell = desktop.state();
    assert!(
        shell.window_titles().is_empty(),
        "a posted invoice closes its window: {:?}",
        shell.invoice_error_for_test()
    );
    let after = shell.record_counts_for_test();
    assert_eq!(
        after[..3],
        [before[0] + 1, before[1] + 1, before[2] + 1],
        "one document, one journal, one item line"
    );
    let invoice = shell.document_for_test("SMOKE-INV").expect("invoice");
    let customers = shell.parties_named_for_test("Synthetic Customer One");
    assert_eq!(invoice.kind, DocumentKind::Invoice);
    assert_eq!(invoice.document.party, customers[0].party.id);
    assert_eq!(invoice.document.date, Date::parse("2026-12-21").unwrap());
    assert_eq!(invoice.document.amount, Cents::from_cents(125_000));
    // The journal carries the document's own short id as its reference.
    let reference = &invoice.document.id.to_string()[..8];
    assert_eq!(
        postings(shell, reference),
        ["12/21/26 1100 125000 0", "12/21/26 4000 0 125000"]
    );

    desktop.step();
    assert_eq!(desktop.state().record_counts_for_test(), after);
}

#[test]
fn write_checks_save_posts_once() {
    let mut desktop = desktop(Shell::synthetic());
    click(&mut desktop, "Tasks");
    click(&mut desktop, "Write Checks...");
    assert_eq!(desktop.state().window_titles(), ["Write Checks"]);

    let before = desktop.state().record_counts_for_test();
    for (caption, text) in [
        ("Vendor ID:", "SYN-V1"),
        ("Check number:", "SMOKE-CHK"),
        ("Date:", "12/20/2026"),
        ("Dollars", "500.00"),
        ("Cash account:", "1020"),
        ("Expense account:", "6300"),
    ] {
        enter(&mut desktop, field_beside, caption, text);
    }
    assert_eq!(
        desktop.state().record_counts_for_test(),
        before,
        "typing posts nothing"
    );

    click(&mut desktop, "Save");
    assert_eq!(drawn(&desktop, "Check posted"), 1);
    let shell = desktop.state();
    let after = shell.record_counts_for_test();
    assert_eq!(after[1], before[1] + 1, "one journal");
    assert_eq!(
        postings(shell, "SMOKE-CHK"),
        ["12/20/26 6300 50000 0", "12/20/26 1020 0 50000"]
    );
    let vendors = shell.parties_named_for_test("Synthetic Vendor One");
    let payments = shell.payments_for_test();
    let [check] = payments.as_slice() else {
        panic!("expected one check, got {payments:?}");
    };
    assert_eq!(check.kind, "check");
    assert_eq!(check.party, vendors[0].party.id);
    assert_eq!(check.number, "SMOKE-CHK");
    assert_eq!(check.date, "2026-12-20");
    assert_eq!(check.amount, Cents::from_cents(50_000));
    assert_eq!(check.cash_account, "1020");

    desktop.step();
    assert_eq!(desktop.state().record_counts_for_test(), after);
}

/// A company file whose one journal is recognisable by its reference.
fn company_file(dir: &Path, file: &str, name: &str, reference: &str) -> PathBuf {
    let path = dir.join(file);
    let mut db = CompanyDb::open(&path).unwrap();
    let period = Period::new(2026, 7);
    db.create_company(name, &PeriodSettings::new(1, period), true, true)
        .unwrap();
    for (number, description, kind) in [
        ("1020", "Checking Account", AccountType::Cash),
        (
            "3910",
            "Retained Earnings",
            AccountType::EquityRetainedEarnings,
        ),
        ("3920", "Paid-In Capital", AccountType::EquityDoesntClose),
    ] {
        db.add_account(&Chart::new_account(number, description, kind))
            .unwrap();
    }
    let amount = Cents::from_cents(74_700);
    db.save_journal(&JournalEntry {
        id: uuid::Uuid::new_v4(),
        date: "07/15/26".into(),
        period,
        reference: reference.into(),
        description: "Capital".into(),
        reversing: false,
        rows: vec![
            JournalRow::debit("1020", "Capital", amount),
            JournalRow::credit("3920", "Capital", amount),
        ],
        posted: true,
    })
    .unwrap();
    path
}

#[test]
fn company_picker_ok_opens_selected_file() {
    let dir = common::temp_dir();
    let first = company_file(&dir, "first.figtree", "A Smoke Company", "FIRST");
    let second = company_file(&dir, "second.figtree", "Z Smoke Company", "SECOND");
    let mut shell = Shell::default();
    shell.set_companies_dir_for_test(&dir);
    assert_eq!(shell.chart_size_for_test(), 0);

    let mut desktop = desktop(shell);
    click(&mut desktop, "Open an existing company");
    assert_eq!(desktop.state().window_titles(), ["Open Company"]);
    // The picker starts on the first row, so OK alone would open that one.
    click(&mut desktop, "Z Smoke Company");
    assert!(!desktop.state().company_open);
    click(&mut desktop, "OK");

    let shell = desktop.state();
    assert!(shell.company_open);
    assert!(shell.window_titles().is_empty(), "the picker closes");
    assert_eq!(shell.company_name_for_test(), "Z Smoke Company");
    assert_eq!(shell.chart_size_for_test(), 3);
    assert_eq!(shell.record_counts_for_test()[1], 1);
    assert_eq!(
        postings(shell, "SECOND"),
        ["7/15/26 1020 74700 0", "7/15/26 3920 0 74700"]
    );
    assert!(desktop
        .query_by_role_and_label(Role::Button, "Open an existing company")
        .is_none());
    assert!(desktop
        .query_by_role_and_label(Role::Button, "Tasks")
        .is_some());

    // The shell now writes to the chosen file: it noted the opening there, and
    // left the other one alone.
    let recent = |path: &Path| {
        CompanyDb::open_read_only(path)
            .unwrap()
            .setting("recent.companies")
            .unwrap()
    };
    let noted = recent(&second).expect("the opening is noted");
    assert!(noted.contains("second.figtree"), "{noted}");
    assert_eq!(recent(&first), None);
}

#[test]
fn report_display_opens_trial_balance() {
    const SELECTOR: &str = "Select a Report or Form";
    const TITLE: &str = "General Ledger Trial Balance";
    const CAPITAL: &str = "3920 Paid-In Capital 5,000.00";
    const TOTAL: &str = "Total: 7,750.00 7,750.00";

    let mut desktop = desktop(Shell::synthetic());
    // `spec/menus/app.json` has no "Select a Report or Form" entry of its own.
    // "General Ledger..." should open that window on its category, but the menu
    // bar passes its caption without the ampersand, `open_screen_with_menu` does
    // not recognise it, and the ledger report opens instead. "Report Groups..."
    // still reaches the window.
    click(&mut desktop, &figtree_app::clean("Reports & Forms"));
    click(&mut desktop, "Report Groups...");
    assert_eq!(desktop.state().window_titles(), [SELECTOR]);
    click(&mut desktop, "General Ledger");
    click(&mut desktop, TITLE);
    assert_eq!(drawn(&desktop, CAPITAL), 0);
    assert_eq!(drawn(&desktop, TOTAL), 0);

    // The window has two buttons of this name; the one under the description
    // is the one that prints the report.
    desktop
        .get_all_by_role_and_label(Role::Button, "Display")
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("Display")
        .click();
    desktop.run();
    desktop.step();

    assert_eq!(desktop.state().window_titles(), [SELECTOR, TITLE]);
    assert_eq!(drawn(&desktop, CAPITAL), 1);
    assert_eq!(drawn(&desktop, TOTAL), 1);
}
