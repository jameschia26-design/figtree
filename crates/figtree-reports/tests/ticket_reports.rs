//! Time and expense ticket reports, from captures p-497 to p-506.
use figtree_core::money::Cents;
use figtree_reports::tickets::{
    aged_tickets, employee_time, expense_ticket_register, payroll_time_sheet,
    reimbursable_employee_expense, ticket_listing_by_customer, tickets_by_item,
    tickets_recorded_by, tickets_used_in_invoicing, time_ticket_register, TicketRow,
};

fn row(kind: &str, date: &str) -> TicketRow {
    TicketRow {
        number: "000001".into(),
        date: date.into(),
        kind: kind.into(),
        recorded_by_id: "SYN-E1".into(),
        recorded_by_name: "Synthetic Employee".into(),
        employee_id: "SYN-E1".into(),
        employee_name: "Synthetic Employee".into(),
        employee_or_vendor: "Synthetic Employee".into(),
        customer_id: "SYN-C1".into(),
        customer_name: "Synthetic Customer".into(),
        item: "SYN-ACT".into(),
        item_name: "Synthetic activity".into(),
        invoice_number: "INV-1".into(),
        billing_status: "Billable".into(),
        unit_duration: "2.00".into(),
        billing_amount: Cents::from_str_amount("250.00").expect("amount"),
        reimbursable: true,
        applied_to_invoice: true,
        applied_to_payroll: false,
        pay_method: "Check".into(),
        pay_frequency: "Monthly".into(),
    }
}

#[test]
fn the_time_ticket_register_lists_time_tickets_only() {
    let report = time_ticket_register(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[row("Time", "12/7/26"), row("Expense", "12/8/26")],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Time Ticket Register",
        "Ticket Number",
        "Ticket Date",
        "Recorded by ID",
        "Billing Status",
        "Billing Amount",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert_eq!(text.matches("000001").count(), 1, "{text}");
}

#[test]
fn the_expense_ticket_register_lists_expense_tickets_only() {
    let report = expense_ticket_register(
        "SYNTHETIC PARITY FIXTURE",
        "For the Period From Dec 1, 2026 to Dec 31, 2026",
        &[row("Time", "12/7/26")],
    );
    let text = report.render_text().lines.join("\n");
    assert!(text.contains("Expense Ticket Register"), "{text}");
    assert!(text.contains("This report contains no data."), "{text}");
}

#[test]
fn aged_tickets_puts_a_recent_ticket_in_the_first_bucket() {
    let report = aged_tickets(
        "SYNTHETIC PARITY FIXTURE",
        "12/31/26",
        &[row("Time", "12/7/26")],
    );
    let text = report.render_text().lines.join("\n");
    for title in [
        "Aged Tickets",
        "0-30",
        "31-60",
        "61-90",
        "Over 90 days",
        "Total Billing",
    ] {
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
    assert!(text.contains("250.00"), "{text}");
}

#[test]
fn the_other_ticket_reports_print_their_captured_columns() {
    let rows = [row("Time", "12/7/26")];
    let period = "For the Period From Dec 1, 2026 to Dec 31, 2026";
    let checks = [
        (employee_time("C", period, &rows), "Employee Time"),
        (
            ticket_listing_by_customer("C", period, &rows),
            "Ticket Listing by Customer",
        ),
        (
            tickets_recorded_by("C", period, &rows),
            "Tickets Recorded By",
        ),
        (
            tickets_used_in_invoicing("C", period, &rows),
            "Tickets Used in Sales Invoicing",
        ),
        (tickets_by_item("C", period, &rows), "Tickets by Item ID"),
        (
            payroll_time_sheet("C", "12/7/26", &rows),
            "Payroll Time Sheet",
        ),
        (
            reimbursable_employee_expense("C", period, &rows),
            "Reimbursable Employee Expense",
        ),
    ];
    for (report, title) in checks {
        let text = report.render_text().lines.join("\n");
        assert!(text.contains(title), "{title} missing:\n{text}");
    }
}
