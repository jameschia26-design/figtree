//! The General Journal Entry window's draft model and post rules.
//!
//! Layout comes from the reference template `sppeachw.dll:138`; field wording
//! from `spec/screens/general-journal-entry.json`; save-time messages from
//! `spec/strings.json`.
use figtree_core::account::Chart;
use figtree_core::arap::Date;
use figtree_core::journal::{JournalEntry, JournalRow};
use figtree_core::money::Cents;
use figtree_core::period::{Period, PeriodSettings};
use figtree_store::CompanyInfo;
use uuid::Uuid;

/// One editable line. Amounts stay as text until they can be parsed, so a bad
/// keystroke is a message rather than a panic.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryLine {
    pub account: String,
    pub description: String,
    pub debit: String,
    pub credit: String,
    pub job: String,
}

/// Header and lines of the dialog. The reference shows ten empty lines when it
/// opens; the list grows from there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalDraft {
    /// `MM/DD/YY`, as the dialog shows it.
    pub date: String,
    pub reference: String,
    pub description: String,
    pub reversing: bool,
    pub lines: Vec<EntryLine>,
}

impl Default for JournalDraft {
    fn default() -> Self {
        Self::new()
    }
}

impl JournalDraft {
    pub fn new() -> Self {
        Self {
            date: figtree_core::arap::Date::today().us_short(),
            reference: String::new(),
            description: String::new(),
            reversing: false,
            lines: vec![EntryLine::default(); 10],
        }
    }

    pub fn add_line(&mut self) {
        self.lines.push(EntryLine::default());
    }

    /// Removes a line, keeping at least one row so the grid never disappears.
    pub fn remove_line(&mut self, index: usize) {
        if self.lines.len() > 1 {
            self.lines.remove(index.min(self.lines.len() - 1));
        }
    }

    /// Sets one side of a line. An out-of-range line index is ignored, never a
    /// panic, because the grid can shrink between a click and the update.
    pub fn set_amount(&mut self, line: usize, debit: bool, text: impl Into<String>) {
        let Some(entry) = self.lines.get_mut(line) else {
            return;
        };
        if debit {
            entry.debit = text.into();
        } else {
            entry.credit = text.into();
        }
    }

    /// Running debit and credit totals. Unparsable text counts as zero here;
    /// [`Self::validate`] turns it into a typed error.
    pub fn totals(&self) -> (Cents, Cents) {
        let mut debit = Cents::ZERO;
        let mut credit = Cents::ZERO;
        for line in &self.lines {
            if is_blank(line) {
                continue;
            }
            debit += parse_lenient(&line.debit);
            credit += parse_lenient(&line.credit);
        }
        (debit, credit)
    }

    pub fn out_of_balance(&self) -> Cents {
        let (debit, credit) = self.totals();
        debit - credit
    }

    /// Checks the lines the dialog can see: amounts, one side per line, account
    /// existence and activity. The date and closed period are checked by
    /// [`post`], which knows the company's fiscal year.
    pub fn validate(&self, chart: &Chart) -> Result<(), EntryError> {
        let rows = self.rows()?;
        if rows.is_empty() {
            return Err(EntryError::Empty);
        }
        let out = self.out_of_balance();
        if !out.is_zero() {
            return Err(EntryError::OutOfBalance(out));
        }
        if chart.retained_earnings().is_none() {
            return Err(EntryError::NoRetainedEarnings);
        }
        for row in &rows {
            let account = chart
                .get(&row.account)
                .ok_or_else(|| EntryError::NoAccount(row.account.clone()))?;
            if account.inactive {
                return Err(EntryError::InactiveAccount(row.account.clone()));
            }
        }
        Ok(())
    }

    fn rows(&self) -> Result<Vec<JournalRow>, EntryError> {
        let mut rows = Vec::new();
        for (index, line) in self.lines.iter().enumerate() {
            if is_blank(line) {
                continue;
            }
            let number = index + 1;
            let debit = parse_amount(&line.debit, number, "debit")?;
            let credit = parse_amount(&line.credit, number, "credit")?;
            // spec gap: spec/strings.json has the out-of-balance wording (id
            // 8114) but no message for a line with both or neither side, so
            // these are plain sentences that still name the line.
            if !debit.is_zero() && !credit.is_zero() {
                return Err(EntryError::BothSides { line: number });
            }
            if debit.is_zero() && credit.is_zero() {
                return Err(EntryError::NoAmount { line: number });
            }
            rows.push(JournalRow {
                account: line.account.trim().to_string(),
                description: line.description.clone(),
                debit,
                credit,
                job: Some(line.job.trim())
                    .filter(|j| !j.is_empty())
                    .map(str::to_string),
            });
        }
        Ok(rows)
    }
}

/// Post one draft. A fresh UUID and the period derived from the date make two
/// clicks on Post two distinct entries.
pub fn post(
    draft: &JournalDraft,
    chart: &Chart,
    company: &CompanyInfo,
    periods: &PeriodSettings,
) -> Result<JournalEntry, EntryError> {
    draft.validate(chart)?;
    let date = parse_date(&draft.date)?;
    let period = period_for(date.year, date.month, company.fiscal_start_month);
    if !periods.is_open(period) {
        return Err(EntryError::ClosedPeriod {
            date: draft.date.trim().to_string(),
            period,
        });
    }
    let rows = draft.rows()?;
    let description = if draft.description.trim().is_empty() {
        rows.first()
            .map(|r| r.description.clone())
            .unwrap_or_default()
    } else {
        draft.description.clone()
    };
    Ok(JournalEntry {
        id: Uuid::new_v4(),
        date: format!(
            "{:02}/{:02}/{:02}",
            date.month,
            date.day,
            date.year.rem_euclid(100)
        ),
        period,
        reference: draft.reference.clone(),
        description,
        reversing: draft.reversing,
        rows,
        posted: true,
    })
}

/// Fiscal-year period for a calendar date. Fiscal year `n` starts in
/// `fiscal_start_month` of calendar year `n`, matching `PeriodSettings`.
pub fn period_for(year: i32, month: u8, fiscal_start_month: u8) -> Period {
    let start = fiscal_start_month.clamp(1, 12);
    if month >= start {
        Period::new(year, month - start + 1)
    } else {
        Period::new(year - 1, month + 13 - start)
    }
}

fn is_blank(line: &EntryLine) -> bool {
    line.account.trim().is_empty()
        && line.description.trim().is_empty()
        && line.debit.trim().is_empty()
        && line.credit.trim().is_empty()
        && line.job.trim().is_empty()
}

fn parse_lenient(text: &str) -> Cents {
    Cents::from_str_amount(text).unwrap_or(Cents::ZERO)
}

fn parse_amount(text: &str, line: usize, field: &'static str) -> Result<Cents, EntryError> {
    if text.trim().is_empty() {
        return Ok(Cents::ZERO);
    }
    Cents::from_str_amount(text).map_err(|_| EntryError::BadAmount {
        line,
        field,
        text: text.trim().to_string(),
    })
}

fn parse_date(text: &str) -> Result<Date, EntryError> {
    let trimmed = text.trim();
    let bad = || EntryError::BadDate(trimmed.to_string());
    let mut parts = trimmed.split('/');
    let (Some(month), Some(day), Some(year), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(bad());
    };
    let month: u8 = month.parse().map_err(|_| bad())?;
    let day: u8 = day.parse().map_err(|_| bad())?;
    let year: i32 = year.parse().map_err(|_| bad())?;
    let year = if year < 100 { 2000 + year } else { year };
    // The civil-date parser rejects 02/30 and similar, which Peachtree's date
    // field also refuses.
    Date::parse(&format!("{year:04}-{month:02}-{day:02}")).map_err(|_| bad())
}

#[derive(Debug, PartialEq, Eq)]
pub enum EntryError {
    BadAmount {
        line: usize,
        field: &'static str,
        text: String,
    },
    BothSides {
        line: usize,
    },
    NoAmount {
        line: usize,
    },
    /// spec/strings.json id 8114.
    OutOfBalance(Cents),
    Empty,
    BadDate(String),
    ClosedPeriod {
        date: String,
        period: Period,
    },
    NoAccount(String),
    InactiveAccount(String),
    NoRetainedEarnings,
}

impl std::fmt::Display for EntryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadAmount { line, field, text } => {
                write!(f, "Line {line} is not a valid {field} amount: {text:?}.")
            }
            Self::BothSides { line } => {
                write!(f, "Line {line} has both a debit and a credit.")
            }
            Self::NoAmount { line } => {
                write!(f, "Line {line} has neither a debit nor a credit.")
            }
            Self::OutOfBalance(out) => write!(
                f,
                "An out-of-balance transaction cannot be posted. The transaction is out-of-balance by {out}."
            ),
            // No extracted message covers a completely empty entry, so this
            // stays a plain sentence rather than a quoted one.
            Self::Empty => f.write_str("You must enter at least one line before continuing."),
            Self::BadDate(date) => write!(f, "{date:?} is not a valid M/D/YY date"),
            // spec/strings.json id 8115.
            Self::ClosedPeriod { date, .. } => write!(
                f,
                "A transaction dated prior to the Figtree Current Accounting Period cannot be posted. \
                 To post this transaction, change the Current Accounting Period so that it includes {date}."
            ),
            // spec/strings.json id 8116.
            Self::NoAccount(account) | Self::InactiveAccount(account) => write!(
                f,
                "{account} is an invalid account.  This account may not be used for posting."
            ),
            Self::NoRetainedEarnings => f.write_str("unable to find the retained earnings account"),
        }
    }
}

/// State for the open window: the draft, the line a Remove click targets and
/// the result of the last Post attempt.
pub struct EntryState {
    pub draft: JournalDraft,
    pub dialog: figtree_ui::Dialog,
    pub selected: usize,
    pub error: Option<String>,
    pub post_requested: bool,
    pub cancel_requested: bool,
}

impl EntryState {
    pub fn new(draft: JournalDraft, dialog: figtree_ui::Dialog) -> Self {
        Self {
            draft,
            dialog,
            selected: 0,
            error: None,
            post_requested: false,
            cancel_requested: false,
        }
    }
}

/// Draws the dialog at the template's 559x291 dialog-unit proportions. The
/// template's Totals/Out-of-Balance statics sit inside the grid rectangle
/// (145,151 dlu); capture p-54 shows them under the grid, so they are stacked
/// below it here to keep every line visible.
pub fn draw_entry(ui: &mut egui::Ui, state: &mut EntryState) {
    use figtree_ui::{dlu_x, dlu_y, Palette};

    let scale = 1.0;
    let size = egui::vec2(
        dlu_x(state.dialog.cx, scale).max(760.0),
        dlu_y(state.dialog.cy, scale).max(460.0),
    );
    let face = Palette::default().face;
    ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.painter().rect_filled(ui.max_rect(), 0.0, face);
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            if ui.small_button("Cancel").clicked() {
                state.cancel_requested = true;
            }
            if ui.small_button("New").clicked() {
                state.draft = JournalDraft::new();
                state.error = None;
            }
            ui.add_enabled(false, egui::Button::new("List").small());
            if ui.small_button("Post").on_hover_text("PostGL&S").clicked() {
                state.post_requested = true;
            }
            if ui
                .small_button("Add row")
                .on_hover_text("Append a journal line")
                .clicked()
            {
                state.draft.add_line();
            }
            if ui
                .small_button("Remove row")
                .on_hover_text("Remove the selected line")
                .clicked()
            {
                state.draft.remove_line(state.selected);
            }
            ui.add_enabled(false, egui::Button::new("Recur").small());
            ui.add_enabled(false, egui::Button::new("Reports").small());
            ui.add_enabled(false, egui::Button::new("Help").small());
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Date:");
            ui.add(
                egui::TextEdit::singleline(&mut state.draft.date)
                    .desired_width(dlu_x(80, scale))
                    .hint_text("MM/DD/YY"),
            );
            ui.add_space(8.0);
            ui.label("Reference:");
            ui.add(
                egui::TextEdit::singleline(&mut state.draft.reference)
                    .desired_width(dlu_x(100, scale)),
            );
            ui.add_space(8.0);
            ui.checkbox(&mut state.draft.reversing, "Reverse Transaction");
        });

        ui.add_space(4.0);
        let row_height = 19.0;
        let widths = [
            dlu_x(22, scale),
            dlu_x(130, scale),
            dlu_x(150, scale),
            dlu_x(62, scale),
            dlu_x(60, scale),
            dlu_x(70, scale),
        ];
        egui::ScrollArea::vertical()
            .max_height(dlu_y(150, scale))
            .show(ui, |ui| {
                egui::Grid::new("journal_entry_grid")
                    .striped(true)
                    .min_col_width(row_height)
                    .show(ui, |ui| {
                        for title in ["#", "Account", "Description", "Debit", "Credit", "Job"] {
                            ui.strong(title);
                        }
                        ui.end_row();
                        for (index, line) in state.draft.lines.iter_mut().enumerate() {
                            if ui
                                .add_sized(
                                    [widths[0], row_height],
                                    egui::Button::selectable(
                                        state.selected == index,
                                        (index + 1).to_string(),
                                    ),
                                )
                                .clicked()
                            {
                                state.selected = index;
                            }
                            ui.add_sized(
                                [widths[1], row_height],
                                egui::TextEdit::singleline(&mut line.account)
                                    .id_salt(("account", index)),
                            );
                            ui.add_sized(
                                [widths[2], row_height],
                                egui::TextEdit::singleline(&mut line.description)
                                    .id_salt(("description", index)),
                            );
                            ui.add_sized(
                                [widths[3], row_height],
                                egui::TextEdit::singleline(&mut line.debit)
                                    .id_salt(("debit", index)),
                            );
                            ui.add_sized(
                                [widths[4], row_height],
                                egui::TextEdit::singleline(&mut line.credit)
                                    .id_salt(("credit", index)),
                            );
                            ui.add_sized(
                                [widths[5], row_height],
                                egui::TextEdit::singleline(&mut line.job).id_salt(("job", index)),
                            );
                            ui.end_row();
                        }
                    });
            });

        let (debit, credit) = state.draft.totals();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Totals:");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace(credit.display());
                ui.label("Credit");
                ui.add_space(12.0);
                ui.monospace(debit.display());
                ui.label("Debit");
            });
        });

        let out = state.draft.out_of_balance();
        if out.is_zero() {
            ui.colored_label(egui::Color32::from_rgb(0x2c, 0x46, 0x32), "Totals agree");
        } else {
            ui.colored_label(
                egui::Color32::from_rgb(0x80, 0x20, 0x20),
                format!("Out of balance: {}", out.display()),
            );
        }
        if let Some(error) = &state.error {
            ui.colored_label(egui::Color32::from_rgb(0x80, 0x20, 0x20), error);
        }
    });
}
