//! Time & Expense.
//!
//! Three windows, all captured: Time Tickets (p-296), the weekly timesheet
//! (p-297) and Expense Tickets (p-298). A ticket names whose time or expense it
//! is, why it is recorded, the activity or charge it belongs to and how it bills.
//! Tickets are documents until they are applied to an invoice or to payroll.

use figtree_core::arap::Date;
use figtree_core::money::Cents;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Time,
    Expense,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Time => "Time Tickets",
            Self::Expense => "Expense Tickets",
        }
    }

    pub fn form_title(self) -> &'static str {
        match self {
            Self::Time => "Time Ticket",
            Self::Expense => "Expense Ticket",
        }
    }

    /// "Whose time is to be billed?" for time, "whose expense is being
    /// recorded?" for an expense (captures p-296 and p-298).
    pub fn party_question(self) -> &'static str {
        match self {
            Self::Time => "Whose Time Is To Be Billed?",
            Self::Expense => "Whose Expense Is Being Recorded?",
        }
    }

    pub fn item_label(self) -> &'static str {
        match self {
            Self::Time => "* Activity Item:",
            Self::Expense => "* Charge Item:",
        }
    }

    pub fn item_name_label(self) -> &'static str {
        match self {
            Self::Time => "Activity name:",
            Self::Expense => "Charge name:",
        }
    }
}

pub const APPLIED_QUESTION: &str = "Has this ticket been applied to an invoice?";
pub const BILLING_STATUSES: [&str; 3] = ["Billable", "Non-billable", "No charge"];
pub const BILLING_TYPES: [&str; 3] = ["Employee Rate", "Activity Rate", "Fixed Amount"];
pub const TO_APPLY: [&str; 2] = ["To a Customer Invoice", "To Payroll"];
pub const TIMESHEET_NOTE: &str = "Each row in the Weekly Timesheet represents a week of daily tickets. To see the detail of a particular saved time ticket, use the List button to display all saved time tickets, and then open the ticket you wish to view from there.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub number: String,
    pub kind: Kind,
    pub vendor: bool,
    pub employee_id: String,
    pub employee_name: String,
    pub apply_to: usize,
    pub customer_id: String,
    pub customer_name: String,
    pub item: String,
    pub item_name: String,
    pub invoice_description: String,
    pub date: String,
    pub duration: String,
    pub quantity: String,
    pub unit_price: String,
    pub billing_status: usize,
    pub billing_type: usize,
    pub billing_rate: String,
    pub unit_duration: String,
    pub billing_amount: Cents,
    pub reimbursable: bool,
    pub pay_level: String,
    pub applied_to_invoice: bool,
    pub applied_to_payroll: bool,
    pub error: Option<String>,
}

impl Ticket {
    pub fn new(kind: Kind, number: &str) -> Self {
        Self {
            number: number.to_string(),
            kind,
            vendor: false,
            employee_id: String::new(),
            employee_name: String::new(),
            apply_to: 0,
            customer_id: String::new(),
            customer_name: String::new(),
            item: String::new(),
            item_name: String::new(),
            invoice_description: String::new(),
            date: Date::today().us_short(),
            duration: "0:00".to_string(),
            quantity: "0.00".to_string(),
            unit_price: "0.00".to_string(),
            billing_status: 0,
            billing_type: 0,
            billing_rate: "0.00".to_string(),
            unit_duration: "0.00".to_string(),
            billing_amount: Cents::ZERO,
            reimbursable: false,
            pay_level: String::new(),
            applied_to_invoice: false,
            applied_to_payroll: false,
            error: None,
        }
    }

    /// Hours as a decimal, read from the "H:MM" duration field.
    pub fn hours(&self) -> f64 {
        let (hours, minutes) = self
            .duration
            .split_once(':')
            .map(|(h, m)| (h.trim(), m.trim()))
            .unwrap_or((self.duration.trim(), "0"));
        hours.parse::<f64>().unwrap_or(0.0) + minutes.parse::<f64>().unwrap_or(0.0) / 60.0
    }

    /// Billing amount: rate times hours for a time ticket, quantity times unit
    /// price for an expense ticket, rounded to the cent.
    pub fn computed_amount(&self) -> Cents {
        match self.kind {
            Kind::Time => {
                let rate = self.billing_rate.trim().parse::<f64>().unwrap_or(0.0);
                Cents::from_cents((rate * self.hours() * 100.0).round() as i64)
            }
            Kind::Expense => {
                let quantity = self.quantity.trim().parse::<f64>().unwrap_or(0.0);
                let price = self.unit_price.trim().parse::<f64>().unwrap_or(0.0);
                Cents::from_cents((quantity * price * 100.0).round() as i64)
            }
        }
    }

    pub fn check(&self) -> Result<(), String> {
        if self.employee_id.trim().is_empty() && !self.vendor {
            return Err("You must enter an employee ID.".to_string());
        }
        if self.item.trim().is_empty() {
            return Err(match self.kind {
                Kind::Time => "You must enter an activity item.".to_string(),
                Kind::Expense => "You must enter a charge item.".to_string(),
            });
        }
        if Date::parse(&self.date).is_err() {
            return Err("You must enter a valid M/D/YY date.".to_string());
        }
        if self.kind == Kind::Time && self.hours() <= 0.0 {
            return Err("The duration must be more than zero.".to_string());
        }
        if self.kind == Kind::Expense && self.computed_amount() <= Cents::ZERO {
            return Err("You must enter a quantity and unit price.".to_string());
        }
        Ok(())
    }
}

/// The saved tickets, numbered in sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TicketBook {
    pub tickets: Vec<Ticket>,
}

impl TicketBook {
    pub fn load(db: &figtree_store::CompanyDb) -> Self {
        let mut book = Self::default();
        if let Ok(Some(text)) = db.setting("time.tickets") {
            if let Ok(saved) = serde_json::from_str::<TicketBook>(&text) {
                book = saved;
            }
        }
        book
    }

    pub fn store(&self, db: &figtree_store::CompanyDb) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        db.set_setting("time.tickets", &text)
            .map_err(|error| error.to_string())
    }

    /// The next ticket number, as six digits like 000001.
    pub fn next_number(&self) -> String {
        format!("{:06}", self.tickets.len() + 1)
    }

    /// Saves a ticket, replacing one with the same number.
    pub fn save(&mut self, mut ticket: Ticket) -> Result<String, String> {
        ticket.check()?;
        if ticket.number.trim().is_empty() {
            ticket.number = self.next_number();
        }
        ticket.billing_amount = ticket.computed_amount();
        ticket.error = None;
        let number = ticket.number.clone();
        self.tickets.retain(|saved| saved.number != number);
        self.tickets.push(ticket);
        self.tickets.sort_by(|a, b| a.number.cmp(&b.number));
        Ok(number)
    }

    pub fn of_kind(&self, kind: Kind) -> Vec<&Ticket> {
        self.tickets.iter().filter(|t| t.kind == kind).collect()
    }
}

/// One week of daily hours for an employee, as the timesheet grid shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Week {
    pub monday: Option<Date>,
    pub rows: Vec<WeekRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WeekRow {
    pub customer: String,
    pub customer_id: String,
    pub item: String,
    pub billing_status: usize,
    pub billing_type: usize,
    pub rate: String,
    pub pay_level: String,
    pub days: [String; 7],
}

impl WeekRow {
    pub fn total(&self) -> f64 {
        self.days
            .iter()
            .map(|day| day.trim().parse::<f64>().unwrap_or(0.0))
            .sum()
    }
}

impl Week {
    /// The week that includes `date`, running Monday to Sunday as the capture
    /// shows (p-297: week including Sunday 12/6/2026 starts Monday 11/30).
    pub fn including(date: Date) -> Self {
        let weekday = date.weekday_sun0();
        let back = if weekday == 0 { 6 } else { weekday - 1 };
        let monday = date.add_days(-(back as i64));
        Self {
            monday: Some(monday),
            rows: vec![WeekRow::default()],
        }
    }

    /// The seven day labels, Monday first, as "11/30".
    pub fn day_labels(&self) -> [String; 7] {
        let Some(monday) = self.monday else {
            return Default::default();
        };
        std::array::from_fn(|day| {
            let date = monday.add_days(day as i64);
            format!("{}/{}", date.month, date.day)
        })
    }

    pub fn daily_totals(&self) -> [f64; 7] {
        let mut totals = [0.0; 7];
        for row in &self.rows {
            for (index, day) in row.days.iter().enumerate() {
                totals[index] += day.trim().parse::<f64>().unwrap_or(0.0);
            }
        }
        totals
    }

    pub fn total(&self) -> f64 {
        self.daily_totals().iter().sum()
    }
}

/// The list window's toolbar, sidebar and columns (capture p-319).
pub const LIST_TOOLBAR: [&str; 8] = [
    "Close", "New", "Open", "Print", "Settings", "Refresh", "Send To", "Help",
];

pub const LIST_COLUMNS: [&str; 9] = [
    "Ticket No.",
    "Date",
    "Employee/Vendor ID",
    "Activity Item ID",
    "Customer/Job ID",
    "Billing Status",
    "Invoiced?",
    "Duration",
    "Billing Amount",
];

pub const LIST_TASKS: [&str; 9] = [
    "Create time ticket",
    "Create weekly timesheet",
    "Create expense ticket",
    "Create sales invoice",
    "Create paycheck",
    "View all customers",
    "View all vendors",
    "View all employees",
    "View all jobs",
];

pub const SEARCH_FIELDS: [&str; 5] = [
    "Ticket No.",
    "Employee/Vendor ID",
    "Activity Item ID",
    "Customer/Job ID",
    "Billing Status",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketList {
    pub kind: Kind,
    pub range_label: String,
    pub from: Date,
    pub to: Date,
    pub search: String,
    pub search_field: usize,
    pub rows: Vec<Ticket>,
}

impl TicketList {
    pub fn new(kind: Kind, from: Date, to: Date) -> Self {
        Self {
            kind,
            range_label: "This Period".to_string(),
            from,
            to,
            search: String::new(),
            search_field: 0,
            rows: Vec::new(),
        }
    }

    /// Fills the list from the saved tickets, honouring the date range and the
    /// search box.
    pub fn fill(&mut self, book: &TicketBook) {
        let needle = self.search.trim().to_ascii_uppercase();
        self.rows = book
            .of_kind(self.kind)
            .into_iter()
            .filter(|ticket| {
                let Some(day) = Date::parse(&ticket.date).ok() else {
                    return false;
                };
                day >= self.from && day <= self.to
            })
            .filter(|ticket| {
                if needle.is_empty() {
                    return true;
                }
                let field = match self.search_field {
                    0 => &ticket.number,
                    1 => &ticket.employee_id,
                    2 => &ticket.item,
                    3 => &ticket.customer_id,
                    _ => &BILLING_STATUSES[ticket.billing_status.min(2)].to_string(),
                };
                field.to_ascii_uppercase().contains(&needle)
            })
            .cloned()
            .collect();
    }

    pub fn title(&self) -> &'static str {
        match self.kind {
            Kind::Time => "Time Tickets List",
            Kind::Expense => "Expense Tickets List",
        }
    }
}

pub fn draw_ticket_list(ui: &mut egui::Ui, list: &mut TicketList) {
    ui.horizontal(|ui| {
        for label in LIST_TOOLBAR {
            let _ = ui.button(label);
        }
    });
    ui.horizontal(|ui| {
        ui.label("Date Range:");
        ui.text_edit_singleline(&mut list.range_label);
        ui.label(format!("{} to {}", list.from.us_long(), list.to.us_long()));
        ui.heading(list.title());
    });
    ui.horizontal(|ui| {
        ui.label("Search for:");
        ui.text_edit_singleline(&mut list.search);
        ui.label("in");
        ui.text_edit_singleline(&mut SEARCH_FIELDS[list.search_field.min(4)].to_string());
        ui.label("Search");
        let _ = ui.button("Clear Search");
    });
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.strong("Tasks");
            for task in LIST_TASKS {
                let _ = ui.button(task);
            }
            ui.strong("Reports");
            let _ = ui.button("Aged Tickets");
            let _ = ui.button("More Shortcuts");
            let _ = ui.button("Employees & Payroll");
            ui.strong(format!(
                "{} listed: {}",
                list.title().split(" List").next().unwrap_or("Tickets"),
                list.rows.len()
            ));
        });
        egui::Grid::new("ticket-list")
            .num_columns(LIST_COLUMNS.len())
            .striped(true)
            .show(ui, |ui| {
                for column in LIST_COLUMNS {
                    ui.strong(column);
                }
                ui.end_row();
                for ticket in &list.rows {
                    ui.label(ticket.number.clone());
                    ui.label(ticket.date.clone());
                    ui.label(ticket.employee_id.clone());
                    ui.label(ticket.item.clone());
                    ui.label(ticket.customer_id.clone());
                    ui.label(BILLING_STATUSES[ticket.billing_status.min(2)]);
                    ui.label(if ticket.applied_to_invoice {
                        "Yes"
                    } else {
                        "No"
                    });
                    ui.label(ticket.duration.clone());
                    ui.label(ticket.billing_amount.display());
                    ui.end_row();
                }
            });
    });
}

pub fn draw_ticket(ui: &mut egui::Ui, ticket: &mut Ticket) {
    ui.horizontal(|ui| {
        for label in [
            "Close",
            "New",
            "List",
            "Save",
            "Delete",
            "Note",
            "Reports",
            "Attachments",
            "Help",
        ] {
            let _ = ui.button(label);
        }
    });
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label("◀");
            ui.label("▶");
            ui.heading(ticket.kind.form_title());
        });
    });
    ui.horizontal(|ui| {
        ui.label(format!("Ticket Number:  {}", ticket.number));
        ui.label(APPLIED_QUESTION);
        ui.label(if ticket.applied_to_invoice {
            "Yes"
        } else {
            "No"
        });
    });
    // The boxes sit two across, as the capture's four frames do (p-296, p-298).
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.label(ticket.kind.party_question());
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut ticket.vendor, false, "Employee");
                        ui.radio_value(&mut ticket.vendor, true, "Vendor");
                    });
                    ui.horizontal(|ui| {
                        ui.label("* Employee ID:");
                        ui.add(
                            egui::TextEdit::singleline(&mut ticket.employee_id)
                                .desired_width(140.0),
                        );
                        let _ = ui.button("..");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Employee name:");
                        ui.label(ticket.employee_name.clone());
                    });
                });
            });
        });
        ui.vertical(|ui| {
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.label("Why Is This Ticket Being Recorded?");
                    ui.horizontal(|ui| {
                        ui.label("To be applied:");
                        egui::ComboBox::from_id_salt("ticket-apply-to")
                            .width(150.0)
                            .selected_text(TO_APPLY[ticket.apply_to.min(TO_APPLY.len() - 1)])
                            .show_ui(ui, |ui| {
                                for (index, choice) in TO_APPLY.iter().enumerate() {
                                    ui.selectable_value(&mut ticket.apply_to, index, *choice);
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label("* Customer ID:");
                        ui.add(
                            egui::TextEdit::singleline(&mut ticket.customer_id)
                                .desired_width(140.0),
                        );
                        let _ = ui.button("..");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Customer name:");
                        ui.label(ticket.customer_name.clone());
                    });
                });
            });
        });
    });
    // Item Details and the invoice description share one frame, the item on its
    // left and the description box on its right (capture p-298).
    ui.group(|ui| {
        ui.vertical(|ui| {
            ui.label("Item Details");
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(ticket.kind.item_label());
                        ui.add(egui::TextEdit::singleline(&mut ticket.item).desired_width(140.0));
                        let _ = ui.button("..");
                    });
                    ui.horizontal(|ui| {
                        ui.label(ticket.kind.item_name_label());
                        ui.label(ticket.item_name.clone());
                    });
                });
                ui.vertical(|ui| {
                    ui.label("Invoice description:");
                    ui.add(
                        egui::TextEdit::multiline(&mut ticket.invoice_description)
                            .desired_width(160.0)
                            .desired_rows(3),
                    );
                });
            });
        });
    });
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.label("Ticket Details");
                    ui.horizontal(|ui| {
                        ui.label("* Ticket date:");
                        ui.add(egui::TextEdit::singleline(&mut ticket.date).desired_width(100.0));
                        let _ = ui.button("..");
                    });
                    match ticket.kind {
                        Kind::Time => {
                            ui.radio_value(&mut ticket.apply_to, 0, "Enter time");
                            ui.radio_value(&mut ticket.apply_to, 1, "Calculate time");
                            ui.horizontal(|ui| {
                                ui.label("Duration:");
                                ui.text_edit_singleline(&mut ticket.duration);
                            });
                            let _ = ui.button("Start Timer");
                        }
                        Kind::Expense => {
                            ui.checkbox(&mut ticket.reimbursable, "Reimbursable to employee?");
                        }
                    }
                });
            });
        });
        ui.vertical(|ui| {
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.label("Billing Details");
                    for (label, choice, words) in [
                        (
                            "Billing status:",
                            &mut ticket.billing_status,
                            BILLING_STATUSES,
                        ),
                        ("Billing type:", &mut ticket.billing_type, BILLING_TYPES),
                    ] {
                        if ticket.kind == Kind::Expense && label == "Billing type:" {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            ui.label(label);
                            egui::ComboBox::from_id_salt(label)
                                .width(140.0)
                                .selected_text(words[(*choice).min(words.len() - 1)])
                                .show_ui(ui, |ui| {
                                    for (index, word) in words.iter().enumerate() {
                                        ui.selectable_value(choice, index, *word);
                                    }
                                });
                        });
                    }
                    match ticket.kind {
                        Kind::Time => {
                            ui.horizontal(|ui| {
                                ui.label("Billing rate:");
                                ui.text_edit_singleline(&mut ticket.billing_rate);
                            });
                            ui.horizontal(|ui| {
                                ui.label("Unit duration:");
                                ui.text_edit_singleline(&mut ticket.unit_duration);
                            });
                        }
                        Kind::Expense => {
                            ui.horizontal(|ui| {
                                ui.label("Quantity:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut ticket.quantity)
                                        .desired_width(90.0),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label("Unit Price:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut ticket.unit_price)
                                        .desired_width(90.0),
                                );
                            });
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label("Billing amount:");
                        ui.monospace(ticket.computed_amount().display());
                    });
                });
            });
        });
    });
    ui.group(|ui| {
        ui.vertical(|ui| {
            ui.label("Payroll Details");
            ui.horizontal(|ui| {
                ui.label("Pay level:");
                ui.text_edit_singleline(&mut ticket.pay_level);
            });
            ui.horizontal(|ui| {
                ui.label("Has this ticket been applied to Payroll?");
                ui.checkbox(&mut ticket.applied_to_payroll, "");
            });
        });
    });
    if let Some(error) = &ticket.error {
        ui.colored_label(egui::Color32::from_rgb(0x99, 0x00, 0x00), error.clone());
    }
}

pub fn draw_timesheet(ui: &mut egui::Ui, week: &mut Week) {
    ui.horizontal(|ui| {
        for label in [
            "Close",
            "New",
            "List",
            "Save",
            "Save & New",
            "Print",
            "Settings",
            "Row",
            "Description",
            "Reports",
            "Help",
        ] {
            let _ = ui.button(label);
        }
    });
    ui.heading("Time Ticket Weekly Timesheet");
    ui.group(|ui| {
        ui.label("Whose Time Is To Be Billed?");
        ui.horizontal(|ui| {
            ui.label("Employee");
            ui.label("Vendor");
        });
        ui.horizontal(|ui| {
            ui.label("Employee ID:");
            ui.label("Employee name:");
        });
        let _ = ui.button("Copy Last Week");
    });
    ui.group(|ui| {
        ui.label("Timesheet Entry");
        ui.horizontal(|ui| {
            ui.label("Week including:");
            let _ = ui.button("<< Previous Week");
            let _ = ui.button("Next Week >>");
            ui.label("How do I change the first day of my work week?");
        });
        egui::Grid::new("timesheet")
            .num_columns(16)
            .striped(true)
            .show(ui, |ui| {
                // The capture wraps each heading over two or three lines.
                for heading in [
                    "Customer /\nJob /\nAdministrative?",
                    "Customer\n/ Job ID",
                    "Activity\nItem ID",
                    "Billing\nStatus",
                    "Billing\ntype",
                    "Billing\nrate /\namount",
                    "Pay level",
                ] {
                    ui.strong(heading);
                }
                for day in [
                    "Mon",
                    "Tue",
                    "Wed",
                    "Thu",
                    "Fri",
                    "Sat",
                    "Sun",
                    "Total Hours",
                ] {
                    ui.strong(day);
                }
                ui.end_row();
                for row in &mut week.rows {
                    for field in [&mut row.customer, &mut row.customer_id, &mut row.item] {
                        ui.add(egui::TextEdit::singleline(field).desired_width(70.0));
                    }
                    ui.label(BILLING_STATUSES[row.billing_status.min(2)]);
                    ui.label(BILLING_TYPES[row.billing_type.min(2)]);
                    ui.add(egui::TextEdit::singleline(&mut row.rate).desired_width(50.0));
                    ui.add(egui::TextEdit::singleline(&mut row.pay_level).desired_width(50.0));
                    for day in &mut row.days {
                        ui.add(egui::TextEdit::singleline(day).desired_width(38.0));
                    }
                    ui.monospace(format!("{:.2}", row.total()));
                    ui.end_row();
                }
                // The reference opens on an empty grid, so the spare rows are
                // drawn even when no ticket is listed (capture p-297).
                for _ in week.rows.len()..4 {
                    for _ in 0..12 {
                        ui.add(egui::TextEdit::singleline(&mut String::new()).desired_width(60.0));
                    }
                    ui.monospace("0.00");
                    ui.end_row();
                }
                ui.label("");
                for _ in 0..6 {
                    ui.label("");
                }
                ui.label("Daily Hours");
                for total in week.daily_totals() {
                    ui.monospace(format!("{total:.2}"));
                }
                ui.monospace(format!("{:.2}", week.total()));
                ui.end_row();
            });
        ui.label(TIMESHEET_NOTE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_ticket_bills_rate_times_hours() {
        let mut ticket = Ticket::new(Kind::Time, "000001");
        ticket.employee_id = "E1".into();
        ticket.item = "CONSULT".into();
        ticket.date = "12/6/26".into();
        ticket.duration = "1:30".into();
        ticket.billing_rate = "100.00".into();
        assert_eq!(ticket.hours(), 1.5);
        assert_eq!(ticket.computed_amount(), Cents::from_cents(15_000));
        assert_eq!(ticket.check(), Ok(()));
    }

    #[test]
    fn a_ticket_needs_an_employee_an_item_and_time() {
        let mut ticket = Ticket::new(Kind::Time, "");
        assert_eq!(
            ticket.check(),
            Err("You must enter an employee ID.".to_string())
        );
        ticket.employee_id = "E1".into();
        assert_eq!(
            ticket.check(),
            Err("You must enter an activity item.".to_string())
        );
        ticket.item = "CONSULT".into();
        assert_eq!(
            ticket.check(),
            Err("The duration must be more than zero.".to_string())
        );
        let mut expense = Ticket::new(Kind::Expense, "");
        expense.employee_id = "E1".into();
        expense.item = "MILEAGE".into();
        assert_eq!(
            expense.check(),
            Err("You must enter a quantity and unit price.".to_string())
        );
        expense.quantity = "10".into();
        expense.unit_price = "1.20".into();
        assert_eq!(expense.computed_amount(), Cents::from_cents(1_200));
        assert_eq!(expense.check(), Ok(()));
    }

    #[test]
    fn tickets_are_numbered_in_sequence_and_replaced_by_number() {
        let mut book = TicketBook::default();
        assert_eq!(book.next_number(), "000001");
        let mut ticket = Ticket::new(Kind::Time, "");
        ticket.employee_id = "E1".into();
        ticket.item = "CONSULT".into();
        ticket.duration = "2:00".into();
        ticket.date = "12/6/26".into();
        assert_eq!(book.save(ticket.clone()), Ok("000001".to_string()));
        assert_eq!(book.next_number(), "000002");
        let mut again = ticket;
        again.number = "000001".into();
        again.duration = "3:00".into();
        assert_eq!(book.save(again), Ok("000001".to_string()));
        assert_eq!(book.tickets.len(), 1);
        assert_eq!(book.tickets[0].hours(), 3.0);
    }

    #[test]
    fn the_list_shows_the_kind_inside_the_range_and_matching_the_search() {
        let mut book = TicketBook::default();
        let mut ticket = Ticket::new(Kind::Time, "");
        ticket.employee_id = "E1".into();
        ticket.item = "CONSULT".into();
        ticket.duration = "1:00".into();
        ticket.date = "12/6/26".into();
        book.save(ticket.clone()).expect("save");
        let mut other = Ticket::new(Kind::Expense, "");
        other.employee_id = "E1".into();
        other.item = "MILEAGE".into();
        other.quantity = "1".into();
        other.unit_price = "1.00".into();
        other.date = "12/6/26".into();
        book.save(other).expect("save");

        let mut list = TicketList::new(
            Kind::Time,
            Date::parse("12/1/26").expect("date"),
            Date::parse("12/31/26").expect("date"),
        );
        list.fill(&book);
        assert_eq!(list.rows.len(), 1);
        assert_eq!(list.title(), "Time Tickets List");

        list.search = "consult".into();
        list.search_field = 2;
        list.fill(&book);
        assert_eq!(list.rows.len(), 1);
        list.search = "nothing".into();
        list.fill(&book);
        assert!(list.rows.is_empty());
    }

    #[test]
    fn the_week_runs_monday_to_sunday_like_the_capture() {
        let sunday = Date::parse("12/6/26").expect("date");
        let week = Week::including(sunday);
        let labels = week.day_labels();
        assert_eq!(labels[0], "11/30");
        assert_eq!(labels[6], "12/6");
    }

    #[test]
    fn the_timesheet_adds_up_each_day_and_the_week() {
        let mut week = Week::including(Date::parse("12/6/26").expect("date"));
        week.rows[0].days = [
            "1.5".into(),
            "2".into(),
            "0".into(),
            "1".into(),
            "0".into(),
            "0".into(),
            "0".into(),
        ];
        assert_eq!(week.daily_totals()[0], 1.5);
        assert_eq!(week.total(), 4.5);
    }
}
