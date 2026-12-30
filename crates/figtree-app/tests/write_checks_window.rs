//! Write Checks: the window posts one balanced cheque.
mod common;
use egui_kittest::{kittest::Queryable, Harness};
use figtree_app::{MenuItem, Shell};
use figtree_core::account::{AccountType, Chart};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::CompanyDb;

fn item(text: &str) -> MenuItem {
    MenuItem {
        text: text.into(),
        greyed: false,
        popup: false,
        kind: "item".into(),
        items: Vec::new(),
        captured: true,
        source: String::new(),
    }
}

#[test]
fn the_window_opens_from_the_tasks_menu() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(shell.window_titles(), vec!["Write Checks".to_string()]);
}

#[test]
fn a_saved_cheque_moves_cash_out_of_the_bank_account() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(
        shell.save_check_for_test("1001", "Synthetic Vendor One", "5000", "500.00"),
        ""
    );
    // Cash started at 3,000.00 and the cheque takes 500.00 out of it.
    assert!(shell.open_menu_item(&item("Account Register...")));
    let register = shell.register_text_for_test();
    assert!(register.contains("1001"), "{register}");
    assert!(register.contains("500.00"), "{register}");
    assert!(register.contains("2,500.00"), "{register}");
}

#[test]
fn a_cheque_to_a_missing_expense_account_is_refused() {
    let mut shell = Shell::default();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    assert_eq!(
        shell.save_check_for_test("1002", "Synthetic Vendor One", "", "10.00"),
        "You must enter a value in the Expense Account field before continuing."
    );
}

#[test]
fn save_button_refuses_an_invalid_check_and_posts_the_repaired_check_once() {
    let _cwd = common::cwd_lock();
    let dir = std::env::temp_dir().join(format!("figtree-check-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("check.figtree");
    {
        let mut db = CompanyDb::open(&path).unwrap();
        db.create_company(
            "Synthetic Check Company",
            &PeriodSettings::new(1, Period::new(2026, 12)),
            true,
            true,
        )
        .unwrap();
        for (number, description, kind) in [
            ("1020", "Checking Account", AccountType::Cash),
            ("5000", "Supplies", AccountType::Expenses),
        ] {
            db.add_account(&Chart::new_account(number, description, kind))
                .unwrap();
        }
    }

    let mut shell = Shell::default();
    shell.close_company_for_test();
    common::open_company_picker_in_dir(&mut shell, &dir);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 900.0))
        .build_state(|ctx, shell: &mut Shell| shell.ui(ctx), shell);
    harness.run();
    harness.get_by_label("OK").click();
    harness.run();
    assert!(harness.state().company_open);
    let db = CompanyDb::open_read_only(&path).unwrap();
    let before = db.audit_count().unwrap();

    let shell = harness.state_mut();
    assert!(shell.open_menu_item(&item("Write Checks...")));
    shell.set_write_check_for_test("Synthetic Payee", "25.00", "");
    harness.run();
    harness.get_by_label("Save").click();
    harness.run();
    harness.step();
    assert!(harness
        .query_by_label("You must enter a value in the Expense Account field before continuing.")
        .is_some());
    assert!(db.journals().unwrap().is_empty());
    assert_eq!(db.audit_count().unwrap(), before);

    harness
        .state_mut()
        .set_write_check_for_test("Synthetic Payee", "25.00", "5000");
    harness.run();
    assert!(
        db.journals().unwrap().is_empty(),
        "editing must not retry Save"
    );
    harness.get_by_label("Save").click();
    harness.run();
    harness.run();
    harness.run();

    let entries = db.journals().unwrap();
    let [entry] = entries.as_slice() else {
        panic!("expected one check, got {entries:?}");
    };
    let amount = Cents::from_cents(2_500);
    assert_eq!(entry.date, figtree_core::arap::Date::today().us_short());
    assert_eq!(entry.totals(), (amount, amount));
    assert_eq!(entry.rows[0].account, "5000");
    assert_eq!(entry.rows[1].account, "1020");
    assert_eq!(db.audit_count().unwrap(), before + 1);
    let detail = entry.id.to_string();
    assert!(db
        .audit_rows()
        .unwrap()
        .iter()
        .any(|row| { row.action == "create" && row.subject == "journal" && row.detail == detail }));
    // A payee with no vendor record leaves no payment row, but the check is
    // still known for what it is.
    assert!(db.payments().unwrap().is_empty());
    let recorded = db.cash_transactions().unwrap().found;
    let [check] = recorded.as_slice() else {
        panic!("expected one check, got {recorded:?}");
    };
    assert_eq!(check.source, figtree_store::subledger::CashSource::Check);
    assert_eq!(check.party, None);
    assert_eq!(check.payee, "Synthetic Payee");
    assert_eq!(check.date, figtree_core::arap::Date::today());
    assert_eq!(check.entry.id, entry.id);
    drop(db);
    drop(harness);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
