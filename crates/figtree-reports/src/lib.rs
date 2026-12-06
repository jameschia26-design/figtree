//! Report layout engine driven by the extracted VIEW definitions.
//!
//! A VIEW gives each report its columns, widths, alignment and titles; the
//! engine adds the reference page furniture (company name, report title,
//! period line) and renders rows.
use figtree_core::account::Chart;
use figtree_core::journal::{trial_balance, JournalEntry, TrialRow};
use figtree_core::money::Cents;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ViewField {
    pub title: String,
    #[serde(default)]
    pub width: String,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub decimals: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct View {
    #[serde(default)]
    pub fields: Vec<ViewField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub title: String,
    pub width: usize,
    pub align: Align,
    pub money: bool,
}

impl Column {
    /// Column widths come from the VIEW; money columns are right aligned and
    /// two-decimal, matching the reference report output.
    pub fn from_view(field: &ViewField) -> Self {
        let money = matches!(field.r#type.as_str(), "REAL_2" | "DECIMAL" | "MONEY");
        let width = field
            .width
            .trim()
            .parse::<usize>()
            .unwrap_or(12)
            .clamp(4, 60);
        Self {
            title: field.title.clone(),
            width,
            align: if money { Align::Right } else { Align::Left },
            money,
        }
    }
}

/// Column set for a named VIEW, in report order.
pub fn columns(views_json: &str, name: &str) -> Vec<Column> {
    let all: std::collections::BTreeMap<String, View> =
        serde_json::from_str(views_json).unwrap_or_default();
    all.get(name)
        .map(|v| v.fields.iter().map(Column::from_view).collect())
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportPage {
    pub lines: Vec<String>,
}

/// Text rendering used for tests and for the parity diff of report bodies.
pub fn render_text(
    company: &str,
    title: &str,
    period: &str,
    columns: &[Column],
    rows: &[Vec<String>],
) -> ReportPage {
    let mut lines = Vec::new();
    let width: usize = columns
        .iter()
        .map(|c| c.width + 1)
        .sum::<usize>()
        .saturating_sub(1);
    let centre = |text: &str| {
        let pad = width.saturating_sub(text.chars().count()) / 2;
        format!("{}{}", " ".repeat(pad), text)
    };
    lines.push(centre(company));
    lines.push(centre(title));
    lines.push(centre(period));
    lines.push(String::new());
    lines.push(join_row(
        columns,
        &columns.iter().map(|c| c.title.clone()).collect::<Vec<_>>(),
    ));
    lines.push("-".repeat(width));
    for row in rows {
        lines.push(join_row(columns, row));
    }
    ReportPage { lines }
}

fn join_row(columns: &[Column], cells: &[String]) -> String {
    let mut out = String::new();
    for (i, col) in columns.iter().enumerate() {
        let cell = cells.get(i).cloned().unwrap_or_default();
        let text = if col.money {
            Cents::from_str_amount(&cell)
                .map(|c| c.display())
                .unwrap_or_else(|_| cell.clone())
        } else {
            cell
        };
        let fit: String = text.chars().take(col.width).collect();
        let pad = col.width.saturating_sub(fit.chars().count());
        if i > 0 {
            out.push(' ');
        }
        match col.align {
            Align::Left => {
                out.push_str(&fit);
                out.push_str(&" ".repeat(pad));
            }
            Align::Right => {
                out.push_str(&" ".repeat(pad));
                out.push_str(&fit);
            }
        }
    }
    out.trim_end().to_string()
}

/// General Ledger Trial Balance rows shaped for the VIEW's column order.
pub fn trial_balance_rows(chart: &Chart, entries: &[JournalEntry]) -> Vec<Vec<String>> {
    trial_balance(chart, entries)
        .into_iter()
        .map(|r: TrialRow| {
            vec![
                r.account,
                r.description,
                r.debit.display(),
                r.credit.display(),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use figtree_core::account::AccountType;
    use figtree_core::journal::JournalRow;
    use figtree_core::period::Period;
    use uuid::Uuid;

    fn views() -> String {
        std::fs::read_to_string(format!(
            "{}/../../spec/views.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("spec/views.json")
    }

    #[test]
    fn gl_columns_come_from_the_view() {
        let cols = columns(&views(), "GLVIEW1");
        assert!(cols.len() >= 4, "{}", cols.len());
        assert_eq!(cols[0].title, "General Ledger Account ID");
        assert_eq!(cols[0].width, 15);
    }

    #[test]
    fn money_columns_are_right_aligned_and_formatted() {
        let cols = vec![
            Column {
                title: "Account".into(),
                width: 8,
                align: Align::Left,
                money: false,
            },
            Column {
                title: "Debit".into(),
                width: 12,
                align: Align::Right,
                money: true,
            },
        ];
        let page = render_text(
            "SYNTHETIC PARITY FIXTURE",
            "General Ledger Trial Balance",
            "As of Dec 31, 2026",
            &cols,
            &[vec!["1000".into(), "1250.00".into()]],
        );
        let row = page.lines.last().unwrap();
        assert!(row.ends_with("1,250.00"), "{row}");
        assert_eq!(row.find("1000"), Some(0));
    }

    #[test]
    fn trial_balance_rows_match_the_company_ledger() {
        let mut chart = Chart::default();
        chart
            .add(Chart::new_account(
                "1000",
                "Synthetic Cash",
                AccountType::Cash,
            ))
            .unwrap();
        chart
            .add(Chart::new_account(
                "3000",
                "Synthetic Capital",
                AccountType::EquityDoesntClose,
            ))
            .unwrap();
        let entry = JournalEntry {
            id: Uuid::new_v4(),
            date: "12/05/26".into(),
            period: Period::new(2026, 12),
            reference: String::new(),
            description: "Synthetic funding".into(),
            reversing: false,
            rows: vec![
                JournalRow::debit(
                    "1000",
                    "funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
                JournalRow::credit(
                    "3000",
                    "funding",
                    Cents::from_str_amount("1250.00").unwrap(),
                ),
            ],
            posted: true,
        };
        let rows = trial_balance_rows(&chart, &[entry]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][2], "1,250.00");
        assert_eq!(rows[1][3], "1,250.00");
    }
}
