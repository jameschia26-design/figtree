use figtree_core::arap::{aging, apply_payment, ArapError, Date, Document, Party, Payment, Terms};
use figtree_core::money::Cents;

fn cents(s: &str) -> Cents {
    Cents::from_str_amount(s).unwrap()
}

fn date(s: &str) -> Date {
    Date::parse(s).unwrap()
}

#[test]
fn due_date_comes_from_the_terms() {
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    let invoice = Document::new(
        customer.id,
        date("2026-12-01"),
        &customer.terms,
        cents("100.00"),
    );
    assert_eq!(invoice.due_date, date("2026-12-31"));
    assert_eq!(invoice.outstanding(), cents("100.00"));
}

#[test]
fn dates_round_trip_across_month_and_year_ends() {
    assert_eq!(date("2026-03-01").add_days(-1), date("2026-02-28"));
    assert_eq!(date("2027-01-01").add_days(-1), date("2026-12-31"));
    assert_eq!(date("2026-12-31").days_until(date("2027-01-01")), 1);
    assert!(Date::parse("2026-02-30").is_err());
}

#[test]
fn over_application_is_rejected_and_writes_nothing() {
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    let invoice = Document::new(
        customer.id,
        date("2026-12-01"),
        &customer.terms,
        cents("100.00"),
    );
    let mut docs = vec![invoice];
    let mut payment = Payment::new(customer.id, date("2026-12-05"), cents("200.00"));
    payment.apply_to(docs[0].id, cents("100.01"));

    assert_eq!(
        apply_payment(&payment, &mut docs),
        Err(ArapError::OverApplication {
            document: docs[0].id,
            outstanding: cents("100.00"),
            requested: cents("100.01"),
        })
    );
    assert_eq!(docs[0].paid, Cents::ZERO);
    assert!(docs[0].applied.is_empty());
}

#[test]
fn payment_for_another_party_is_rejected() {
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    let other = Party::new("Synthetic Other Customer", Terms::net(30));
    let invoice = Document::new(
        customer.id,
        date("2026-12-01"),
        &customer.terms,
        cents("100.00"),
    );
    let mut docs = vec![invoice];
    let mut payment = Payment::new(other.id, date("2026-12-05"), cents("100.00"));
    payment.apply_to(docs[0].id, cents("100.00"));

    assert_eq!(
        apply_payment(&payment, &mut docs),
        Err(ArapError::MismatchedParty(docs[0].id))
    );
    assert_eq!(docs[0].paid, Cents::ZERO);
}

#[test]
fn unknown_document_is_rejected() {
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    let ghost = Document::new(
        customer.id,
        date("2026-12-01"),
        &customer.terms,
        cents("1.00"),
    );
    let mut docs = Vec::new();
    let mut payment = Payment::new(customer.id, date("2026-12-05"), cents("1.00"));
    payment.apply_to(ghost.id, cents("1.00"));

    assert_eq!(
        apply_payment(&payment, &mut docs),
        Err(ArapError::UnknownDocument(ghost.id))
    );
}

#[test]
fn one_payment_can_cover_several_invoices() {
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    let first = Document::new(
        customer.id,
        date("2026-12-01"),
        &customer.terms,
        cents("100.00"),
    );
    let second = Document::new(
        customer.id,
        date("2026-12-02"),
        &customer.terms,
        cents("50.00"),
    );
    let mut docs = vec![first, second];
    let mut payment = Payment::new(customer.id, date("2026-12-10"), cents("150.00"));
    payment.apply_to(docs[0].id, cents("100.00"));
    payment.apply_to(docs[1].id, cents("50.00"));

    apply_payment(&payment, &mut docs).unwrap();
    assert_eq!(docs[0].paid, cents("100.00"));
    assert_eq!(docs[1].paid, cents("50.00"));
    assert_eq!(docs[0].applied.len(), 1);
    assert_eq!(docs[1].applied[0].payment, payment.id);
}

#[test]
fn applications_cannot_exceed_the_payment_amount() {
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    let first = Document::new(
        customer.id,
        date("2026-12-01"),
        &customer.terms,
        cents("100.00"),
    );
    let second = Document::new(
        customer.id,
        date("2026-12-02"),
        &customer.terms,
        cents("100.00"),
    );
    let mut docs = vec![first, second];
    let mut payment = Payment::new(customer.id, date("2026-12-10"), cents("90.00"));
    payment.apply_to(docs[0].id, cents("60.00"));
    payment.apply_to(docs[1].id, cents("40.00"));

    assert_eq!(
        apply_payment(&payment, &mut docs),
        Err(ArapError::ExceedsPayment {
            amount: cents("90.00"),
            applied: cents("100.00"),
        })
    );
    assert_eq!(docs[0].paid, Cents::ZERO);
    assert_eq!(docs[1].paid, Cents::ZERO);
}

#[test]
fn partial_payment_leaves_the_rest_outstanding() {
    let customer = Party::new("Synthetic Customer", Terms::net(30));
    let invoice = Document::new(
        customer.id,
        date("2026-12-01"),
        &customer.terms,
        cents("100.00"),
    );
    let mut docs = vec![invoice];
    let mut payment = Payment::new(customer.id, date("2026-12-10"), cents("40.00"));
    payment.apply_to(docs[0].id, cents("40.00"));

    apply_payment(&payment, &mut docs).unwrap();
    assert_eq!(docs[0].outstanding(), cents("60.00"));
}

#[test]
fn aging_buckets_break_at_day_30_and_31() {
    let customer = Party::new("Synthetic Customer", Terms::net(0));
    let as_of = date("2026-06-30");
    let docs = vec![
        Document::new(
            customer.id,
            as_of.add_days(-30),
            &customer.terms,
            cents("100.00"),
        ),
        Document::new(
            customer.id,
            as_of.add_days(-31),
            &customer.terms,
            cents("200.00"),
        ),
    ];

    let report = aging(&docs, std::slice::from_ref(&customer), as_of);
    assert_eq!(report.rows.len(), 1);
    assert_eq!(report.rows[0].buckets.current, cents("100.00"));
    assert_eq!(report.rows[0].buckets.days_31_60, cents("200.00"));
    assert_eq!(report.total, cents("300.00"));
}

#[test]
fn aging_buckets_break_at_day_120_and_121() {
    let customer = Party::new("Synthetic Customer", Terms::net(0));
    let as_of = date("2026-06-30");
    let docs = vec![
        Document::new(
            customer.id,
            as_of.add_days(-120),
            &customer.terms,
            cents("300.00"),
        ),
        Document::new(
            customer.id,
            as_of.add_days(-121),
            &customer.terms,
            cents("400.00"),
        ),
    ];

    let report = aging(&docs, std::slice::from_ref(&customer), as_of);
    assert_eq!(report.rows[0].buckets.days_91_120, cents("300.00"));
    assert_eq!(report.rows[0].buckets.over_120, cents("400.00"));
    assert_eq!(report.rows[0].total, cents("700.00"));
}

#[test]
fn aging_totals_match_the_sum_of_rows() {
    let first = Party::new("Synthetic Customer One", Terms::net(30));
    let second = Party::new("Synthetic Customer Two", Terms::net(30));
    let as_of = date("2026-06-30");
    let settled = Document::new(first.id, as_of.add_days(-40), &first.terms, cents("10.00"));
    let mut docs = vec![
        Document::new(first.id, as_of.add_days(-10), &first.terms, cents("100.00")),
        settled,
        Document::new(
            second.id,
            as_of.add_days(-200),
            &second.terms,
            cents("50.00"),
        ),
    ];
    let mut payment = Payment::new(first.id, as_of, cents("10.00"));
    payment.apply_to(docs[1].id, cents("10.00"));
    apply_payment(&payment, &mut docs).unwrap();

    let report = aging(&docs, &[first, second], as_of);
    assert_eq!(report.rows.len(), 2);
    let sum = report.rows.iter().fold(Cents::ZERO, |s, r| s + r.total);
    assert_eq!(report.total, sum);
    assert_eq!(report.total, cents("150.00"));
    assert_eq!(report.totals.current, cents("100.00"));
    assert_eq!(report.totals.over_120, cents("50.00"));
    assert_eq!(
        report.totals.total(),
        report
            .rows
            .iter()
            .fold(Cents::ZERO, |s, r| s + r.buckets.total())
    );
}

#[test]
fn discount_applies_through_the_boundary_day() {
    let terms = Terms::with_discount(10, 2, 30);
    let invoice_date = date("2026-12-01");
    let amount = cents("10.25");

    assert_eq!(
        terms.discount(amount, invoice_date, invoice_date.add_days(10)),
        cents("0.21")
    );
    assert_eq!(
        terms.discount(amount, invoice_date, invoice_date.add_days(11)),
        Cents::ZERO
    );
}

#[test]
fn discount_rounds_half_away_from_zero() {
    let terms = Terms::with_discount(10, 2, 30);
    let invoice_date = date("2026-12-01");
    // 2% of 10.25 is 20.5 cents: half rounds away from zero to 21.
    assert_eq!(
        terms.discount(cents("10.25"), invoice_date, invoice_date),
        cents("0.21")
    );
    // 2% of 10.24 is 20.48 cents: rounds down to 20.
    assert_eq!(
        terms.discount(cents("10.24"), invoice_date, invoice_date),
        cents("0.20")
    );
}
