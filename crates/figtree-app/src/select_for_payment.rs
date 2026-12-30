//! Select for Payment.
//!
//! Two windows: the filter selection (capture p-269) and the list of bills it
//! produces (capture p-270). The list prints only what the filters let through
//! and says so plainly when nothing matches: "There are no outstanding invoices
//! that meet the filter criteria."

use figtree_core::arap::Date;
use figtree_core::money::Cents;

pub const TOOLBAR: [&str; 8] = [
    "Close",
    "Select",
    "Print",
    "All",
    "Unselect All",
    "Detail",
    "Help",
    "",
];

pub const COLUMNS: [&str; 8] = [
    "Inv. Date",
    "Due Date",
    "Vendor Name",
    "Invoice#",
    "Balance",
    "Discount Amt",
    "Pay Amount",
    "Pay",
];

pub const BANNER: &str = "These Invoices are: 1) For all Invoice amounts 2) For all Vendors 3) and Discounts expire on the discount date.";

pub const NO_MATCH: &str = "There are no outstanding invoices that meet the filter criteria.";

/// The filter window's own choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentFilter {
    pub check_date: String,
    pub due_before: String,
    pub discounts_lost_by: String,
    /// All invoices, or only those past due by the given days.
    pub all_invoices: bool,
    pub days_past_due: String,
    pub balances_over: String,
    pub all_vendors: bool,
    pub vendor_from: String,
    pub vendor_to: String,
    pub type_mask: String,
    pub always_take_discounts: bool,
    /// True when the company ages its invoices by invoice date, which changes
    /// the wording of the days line (pawlegacy.dll:409).
    pub by_invoice_date: bool,
}

impl Default for PaymentFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl PaymentFilter {
    pub fn new() -> Self {
        let today = Date::today().us_long();
        Self {
            check_date: today.clone(),
            due_before: today.clone(),
            discounts_lost_by: today,
            all_invoices: true,
            days_past_due: String::new(),
            balances_over: String::new(),
            all_vendors: true,
            vendor_from: String::new(),
            vendor_to: String::new(),
            type_mask: String::new(),
            always_take_discounts: false,
            by_invoice_date: false,
        }
    }

    /// The date bills are checked against; a bad date is refused rather than
    /// silently treated as today.
    pub fn date(&self) -> Result<Date, String> {
        Date::parse(self.check_date.trim()).map_err(|_| "Invalid date".to_string())
    }
}

/// One outstanding bill, as the list prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayableLine {
    pub invoice_date: String,
    pub due_date: String,
    pub vendor: String,
    pub number: String,
    pub balance: Cents,
    pub discount: Cents,
    pub pay_amount: Cents,
    pub ticked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectForPaymentWindow {
    pub filter: PaymentFilter,
    pub lines: Vec<PayableLine>,
    pub message: Option<String>,
    pub filter_open: bool,
    pub filter_ok_requested: bool,
    pub filter_cancel_requested: bool,
    /// Set by the list's Select box, read by the shell.
    pub select_requested: bool,
    /// The bank account the checks will come out of, and the account discounts
    /// go to (capture p-310 shows both boxes empty on a fresh window).
    pub cash_account: String,
    pub discount_account: String,
    pub sort_by: String,
    /// The bank account's balance, so the footer can show what is left after
    /// the ticked checks (capture p-270).
    pub cash_balance: Cents,
}

impl Default for SelectForPaymentWindow {
    fn default() -> Self {
        Self {
            filter: PaymentFilter::new(),
            lines: Vec::new(),
            message: None,
            filter_open: true,
            filter_ok_requested: false,
            filter_cancel_requested: false,
            select_requested: false,
            cash_account: String::new(),
            discount_account: String::new(),
            sort_by: "Inv. Date".to_string(),
            cash_balance: Cents::ZERO,
        }
    }
}

impl SelectForPaymentWindow {
    /// Applies the filter to the open bills the company holds.
    pub fn apply(&mut self, bills: Vec<PayableLine>) {
        let over = Cents::from_str_amount(self.filter.balances_over.trim()).unwrap_or(Cents::ZERO);
        let from = self.filter.vendor_from.trim().to_ascii_uppercase();
        let to = self.filter.vendor_to.trim().to_ascii_uppercase();
        let due_before = Date::parse(self.filter.due_before.trim()).ok();
        self.lines = bills
            .into_iter()
            .filter(|line| {
                self.filter.all_vendors || {
                    let name = line.vendor.to_ascii_uppercase();
                    (from.is_empty() || name >= from) && (to.is_empty() || name <= to)
                }
            })
            .filter(|line| over.is_zero() || line.balance >= over)
            .filter(|line| match due_before {
                Some(limit) if !self.filter.all_invoices => Date::parse(&line.due_date)
                    .map(|due| due <= limit)
                    .unwrap_or(true),
                _ => true,
            })
            .collect();
        self.message = if self.lines.is_empty() {
            Some(NO_MATCH.to_string())
        } else {
            None
        };
    }

    pub fn tick_all(&mut self, ticked: bool) {
        for line in &mut self.lines {
            line.ticked = ticked;
        }
    }

    /// What would be paid, and what discount it takes.
    pub fn selected(&self) -> (Cents, Cents) {
        let mut pay = Cents::ZERO;
        let mut discount = Cents::ZERO;
        for line in self.lines.iter().filter(|line| line.ticked) {
            pay += line.pay_amount;
            discount += line.discount;
        }
        (pay, discount)
    }
}

pub fn draw_filter(ui: &mut egui::Ui, window: &mut SelectForPaymentWindow) {
    let form = &mut window.filter;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            window.filter_ok_requested |= ui.button("OK").clicked();
            window.filter_cancel_requested |= ui.button("Cancel").clicked();
            let _ = ui.button("Help");
        });
        egui::Grid::new("payment-filter-head")
            .num_columns(2)
            .show(ui, |ui| {
                for (label, field) in [
                    ("Check Date:", &mut form.check_date),
                    ("Invoices Due Before:", &mut form.due_before),
                    ("or Discounts Lost By:", &mut form.discounts_lost_by),
                ] {
                    ui.label(label);
                    ui.text_edit_singleline(field);
                    ui.end_row();
                }
            });
    });
    ui.group(|ui| {
        ui.label("Include Invoices");
        ui.radio_value(&mut form.all_invoices, true, "All Invoices");
        ui.horizontal(|ui| {
            ui.radio_value(&mut form.all_invoices, false, "Only Invoices");
            ui.text_edit_singleline(&mut form.days_past_due);
            // The template carries both statics on one line and the window
            // prints the one that matches how the company ages its invoices.
            ui.label(if form.by_invoice_date {
                "days past Inv. Date"
            } else {
                "days past Due Date"
            });
        });
        ui.horizontal(|ui| {
            ui.label("with balances over:");
            ui.text_edit_singleline(&mut form.balances_over);
        });
    });
    ui.group(|ui| {
        ui.label("Include Vendors");
        ui.radio_value(&mut form.all_vendors, true, "All Vendors");
        ui.horizontal(|ui| {
            ui.radio_value(&mut form.all_vendors, false, "From:");
            ui.text_edit_singleline(&mut form.vendor_from);
        });
        ui.horizontal(|ui| {
            ui.label("To:");
            ui.text_edit_singleline(&mut form.vendor_to);
        });
        ui.horizontal(|ui| {
            ui.label("Type Mask:");
            ui.text_edit_singleline(&mut form.type_mask);
        });
    });
    ui.checkbox(
        &mut form.always_take_discounts,
        "Always Take Discounts regardless of due date",
    );
}

pub fn draw_payments(ui: &mut egui::Ui, window: &mut SelectForPaymentWindow) {
    ui.horizontal(|ui| {
        ui.label("Check Date:");
        ui.text_edit_singleline(&mut window.filter.check_date);
        ui.label("Cash Acct:");
        ui.text_edit_singleline(&mut window.cash_account);
        ui.label("Discount Acct:");
        ui.text_edit_singleline(&mut window.discount_account);
        ui.label("Sort By:");
        ui.text_edit_singleline(&mut window.sort_by);
    });
    ui.label(BANNER);
    egui::Grid::new("payment-lines")
        .num_columns(COLUMNS.len())
        .striped(true)
        .show(ui, |ui| {
            for heading in COLUMNS {
                ui.strong(heading);
            }
            ui.end_row();
            for line in &mut window.lines {
                ui.label(line.invoice_date.clone());
                ui.label(line.due_date.clone());
                ui.label(line.vendor.clone());
                ui.label(line.number.clone());
                ui.label(line.balance.display());
                ui.label(line.discount.display());
                ui.label(line.pay_amount.display());
                ui.checkbox(&mut line.ticked, "");
                ui.end_row();
            }
        });
    if let Some(message) = &window.message {
        ui.label(message.clone());
    }
    ui.horizontal(|ui| {
        if ui.button("Select").clicked() {
            window.select_requested = true;
        }
        if ui.button("All").clicked() {
            window.tick_all(true);
        }
        if ui.button("Unselect All").clicked() {
            window.tick_all(false);
        }
    });
    let (pay, discount) = window.selected();
    ui.horizontal(|ui| {
        ui.label("Pay Amount:");
        ui.label(pay.display());
        ui.label("Discount:");
        ui.label(discount.display());
    });
    // The footer figures the template prints (pawlegacy.dll:410, capture p-270).
    let ticked = window.lines.iter().filter(|line| line.ticked).count();
    ui.label("(Includes Unposted Transactions)");
    ui.horizontal(|ui| {
        ui.label("as of: ");
        ui.label(window.filter.check_date.clone());
        ui.label("Total Checks:");
        ui.monospace(ticked.to_string());
    });
    ui.horizontal(|ui| {
        ui.label("Balance After Checks:");
        ui.monospace((window.cash_balance - pay).display());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amount(text: &str) -> Cents {
        Cents::from_str_amount(text).expect("amount")
    }

    fn line(vendor: &str, number: &str, balance: &str, due: &str) -> PayableLine {
        PayableLine {
            invoice_date: "12/1/2026".into(),
            due_date: due.into(),
            vendor: vendor.into(),
            number: number.into(),
            balance: amount(balance),
            discount: Cents::ZERO,
            pay_amount: amount(balance),
            ticked: false,
        }
    }

    #[test]
    fn the_filter_window_opens_on_today_with_all_invoices_and_vendors() {
        let form = PaymentFilter::new();
        assert!(form.all_invoices);
        assert!(form.all_vendors);
        assert!(!form.always_take_discounts);
        assert_eq!(form.check_date, form.due_before);
    }

    #[test]
    fn all_filters_let_every_bill_through() {
        let mut window = SelectForPaymentWindow::default();
        window.apply(vec![
            line("Synthetic Vendor One", "B-1", "500.00", "12/31/2026"),
            line("Synthetic Vendor Two", "B-2", "250.00", "12/15/2026"),
        ]);
        assert_eq!(window.lines.len(), 2);
        assert_eq!(window.message, None);
    }

    #[test]
    fn a_vendor_range_and_a_balance_limit_narrow_the_list() {
        let mut window = SelectForPaymentWindow::default();
        window.filter.all_vendors = false;
        window.filter.vendor_from = "Synthetic Vendor Two".into();
        window.apply(vec![
            line("Synthetic Vendor One", "B-1", "500.00", "12/31/2026"),
            line("Synthetic Vendor Two", "B-2", "250.00", "12/15/2026"),
        ]);
        assert_eq!(window.lines.len(), 1);
        assert_eq!(window.lines[0].number, "B-2");

        let mut limited = SelectForPaymentWindow::default();
        limited.filter.balances_over = "400.00".into();
        limited.apply(vec![
            line("Synthetic Vendor One", "B-1", "500.00", "12/31/2026"),
            line("Synthetic Vendor Two", "B-2", "250.00", "12/15/2026"),
        ]);
        assert_eq!(limited.lines.len(), 1);
    }

    #[test]
    fn an_empty_result_says_so_in_the_reference_words() {
        let mut window = SelectForPaymentWindow::default();
        window.filter.balances_over = "9000.00".into();
        window.apply(vec![line(
            "Synthetic Vendor One",
            "B-1",
            "500.00",
            "12/31/2026",
        )]);
        assert!(window.lines.is_empty());
        assert_eq!(window.message, Some(NO_MATCH.to_string()));
    }

    #[test]
    fn only_the_ticked_bills_count_towards_the_payment() {
        let mut window = SelectForPaymentWindow::default();
        window.apply(vec![
            line("Synthetic Vendor One", "B-1", "500.00", "12/31/2026"),
            line("Synthetic Vendor Two", "B-2", "250.00", "12/15/2026"),
        ]);
        window.tick_all(true);
        assert_eq!(window.selected().0, amount("750.00"));
        window.lines[0].ticked = false;
        assert_eq!(window.selected().0, amount("250.00"));
    }
}
