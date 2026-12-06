//! Turns documents into journal entries: invoices, receipts, bills, payments
//! and inventory adjustments all post through one small table of accounts.
use crate::journal::{JournalEntry, JournalRow};
use crate::money::Cents;
use crate::period::Period;
use crate::sales_tax::TaxBreakdown;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The control accounts a posting needs. Peachtree keeps these on the company
/// defaults page; the caller passes them so nothing is guessed here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostingAccounts {
    pub accounts_receivable: String,
    pub accounts_payable: String,
    pub sales: String,
    pub sales_tax: String,
    pub purchases: String,
    pub inventory: String,
    pub cost_of_sales: String,
    pub bank: String,
    pub discounts: String,
    pub inventory_adjustment: String,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PostingError {
    #[error("amount {0} must be positive")]
    NotPositive(Cents),
    #[error("entry does not balance by {0}")]
    Unbalanced(Cents),
}

fn check_positive(amount: Cents) -> Result<(), PostingError> {
    if amount <= Cents::ZERO {
        return Err(PostingError::NotPositive(amount));
    }
    Ok(())
}

fn finish(entry: JournalEntry) -> Result<JournalEntry, PostingError> {
    let (debit, credit) = entry.totals();
    if debit != credit {
        return Err(PostingError::Unbalanced(debit - credit));
    }
    Ok(entry)
}

fn entry(
    date: &str,
    period: Period,
    reference: &str,
    description: &str,
    rows: Vec<JournalRow>,
) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        date: date.to_string(),
        period,
        reference: reference.to_string(),
        description: description.to_string(),
        reversing: false,
        rows,
        posted: true,
    }
}

/// Sales invoice: debit AR for the invoice total, credit sales for the net and
/// the tax authority for the tax.
pub fn ar_invoice(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    customer: &str,
    net: Cents,
    tax: &TaxBreakdown,
) -> Result<JournalEntry, PostingError> {
    check_positive(net)?;
    let total = net + tax.total;
    let mut rows = vec![
        JournalRow::debit(&accounts.accounts_receivable, customer, total),
        JournalRow::credit(&accounts.sales, customer, net),
    ];
    if tax.total != Cents::ZERO {
        rows.push(JournalRow::credit(
            &accounts.sales_tax,
            "Sales tax",
            tax.total,
        ));
    }
    finish(entry(
        date,
        period,
        reference,
        &format!("Invoice {reference}"),
        rows,
    ))
}

/// Customer credit memo: the mirror of an invoice. Debits sales (and sales tax)
/// and credits accounts receivable, so the customer's balance falls.
pub fn ar_credit_memo(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    customer: &str,
    net: Cents,
    tax: &TaxBreakdown,
) -> Result<JournalEntry, PostingError> {
    check_positive(net)?;
    let mut rows = vec![
        JournalRow::debit(&accounts.sales, customer, net),
        JournalRow::credit(&accounts.accounts_receivable, customer, net + tax.total),
    ];
    if tax.total != Cents::ZERO {
        rows.push(JournalRow::debit(
            &accounts.sales_tax,
            "Sales tax",
            tax.total,
        ));
    }
    finish(entry(
        date,
        period,
        reference,
        &format!("Credit memo {reference}"),
        rows,
    ))
}

/// Customer receipt: debit bank for cash received plus the discount taken,
/// credit AR for the invoice amount.
pub fn ar_receipt(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    customer: &str,
    received: Cents,
    discount: Cents,
) -> Result<JournalEntry, PostingError> {
    check_positive(received + discount)?;
    let mut rows = vec![
        JournalRow::debit(&accounts.bank, customer, received),
        JournalRow::credit(&accounts.accounts_receivable, customer, received + discount),
    ];
    if discount != Cents::ZERO {
        rows.push(JournalRow::debit(&accounts.discounts, "Discount", discount));
    }
    finish(entry(
        date,
        period,
        reference,
        &format!("Receipt {reference}"),
        rows,
    ))
}

/// Vendor bill: credit AP for the total, debit purchases or inventory for the
/// net, and the tax account for recoverable tax.
// A bill needs the document header, the vendor, the net, the tax split and the
// destination account; grouping them into a struct would only move the noise.
#[allow(clippy::too_many_arguments)]
pub fn ap_bill(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    vendor: &str,
    net: Cents,
    tax: &TaxBreakdown,
    to_inventory: bool,
) -> Result<JournalEntry, PostingError> {
    check_positive(net)?;
    let debit_account = if to_inventory {
        &accounts.inventory
    } else {
        &accounts.purchases
    };
    let mut rows = vec![
        JournalRow::debit(debit_account, vendor, net),
        JournalRow::credit(&accounts.accounts_payable, vendor, net + tax.total),
    ];
    if tax.total != Cents::ZERO {
        rows.push(JournalRow::debit(
            &accounts.sales_tax,
            "Input tax",
            tax.total,
        ));
    }
    finish(entry(
        date,
        period,
        reference,
        &format!("Bill {reference}"),
        rows,
    ))
}

/// Vendor credit memo, the mirror of a bill: debits accounts payable and
/// credits purchases, so the vendor's balance falls.
pub fn ap_credit_memo(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    vendor: &str,
    net: Cents,
    tax: &TaxBreakdown,
) -> Result<JournalEntry, PostingError> {
    check_positive(net)?;
    // ponytail: a vendor credit always comes back against purchases; crediting
    // stock needs the item's own account, so add it when item credits land.
    let credit_account = &accounts.purchases;
    let mut rows = vec![
        JournalRow::debit(&accounts.accounts_payable, vendor, net + tax.total),
        JournalRow::credit(credit_account, vendor, net),
    ];
    if tax.total != Cents::ZERO {
        rows.push(JournalRow::credit(
            &accounts.sales_tax,
            "Input tax",
            tax.total,
        ));
    }
    finish(entry(
        date,
        period,
        reference,
        &format!("Vendor credit {reference}"),
        rows,
    ))
}

/// Vendor payment: debit AP for what the invoice carried, credit bank for cash
/// paid and discounts for the part taken off.
pub fn ap_payment(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    vendor: &str,
    paid: Cents,
    discount: Cents,
) -> Result<JournalEntry, PostingError> {
    check_positive(paid + discount)?;
    let mut rows = vec![
        JournalRow::debit(&accounts.accounts_payable, vendor, paid + discount),
        JournalRow::credit(&accounts.bank, vendor, paid),
    ];
    if discount != Cents::ZERO {
        rows.push(JournalRow::credit(
            &accounts.discounts,
            "Discount",
            discount,
        ));
    }
    finish(entry(
        date,
        period,
        reference,
        &format!("Payment {reference}"),
        rows,
    ))
}

/// Inventory adjustment: a positive value raises inventory and the adjustment
/// account takes the other side.
pub fn inventory_adjustment(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    item: &str,
    value_change: Cents,
) -> Result<JournalEntry, PostingError> {
    if value_change == Cents::ZERO {
        return Err(PostingError::NotPositive(value_change));
    }
    let rows = if value_change > Cents::ZERO {
        vec![
            JournalRow::debit(&accounts.inventory, item, value_change),
            JournalRow::credit(&accounts.inventory_adjustment, item, value_change),
        ]
    } else {
        vec![
            JournalRow::debit(
                &accounts.inventory_adjustment,
                item,
                Cents::ZERO - value_change,
            ),
            JournalRow::credit(&accounts.inventory, item, Cents::ZERO - value_change),
        ]
    };
    finish(entry(
        date,
        period,
        reference,
        &format!("Inventory adjustment {reference}"),
        rows,
    ))
}

/// Cost of sales for issues: debit cost of sales, credit inventory for the
/// exact issue cost the costing engine returned.
pub fn cost_of_sales(
    accounts: &PostingAccounts,
    date: &str,
    period: Period,
    reference: &str,
    item: &str,
    cost: Cents,
) -> Result<JournalEntry, PostingError> {
    check_positive(cost)?;
    finish(entry(
        date,
        period,
        reference,
        &format!("Cost of sales {reference}"),
        vec![
            JournalRow::debit(&accounts.cost_of_sales, item, cost),
            JournalRow::credit(&accounts.inventory, item, cost),
        ],
    ))
}
