//! Moves a whole company between its database file and the exchange document.
//!
//! `exchange export <company.db> [out.json]` writes the document, and
//! `exchange import <in.json> <company.db>` builds a company from one. Both
//! refuse rather than write a half company.

use figtree_core::period::{Period, PeriodSettings};
use figtree_store::exchange::Exchange;
use figtree_store::CompanyDb;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [what, from] if what == "export" => export(from, &format!("{from}.json")),
        [what, from, to] if what == "compare" => comparison(from, to),
        [what, from, to] if what == "csv" => csv(from, to),
        [what, from, to] if what == "export" => export(from, to),
        [what, from, to] if what == "import" => import(from, to),
        _ => Err("usage: exchange export <company.db> [out.json]\n       \
             exchange compare <company.db> <out.json>\n       \
             exchange csv <company.db> <dir>\n       \
             exchange import <in.json> <company.db>"
            .into()),
    }
}

fn export(from: &str, to: &str) -> Result<(), String> {
    let db = CompanyDb::open(from).map_err(|e| e.to_string())?;
    db.company_name()
        .map_err(|_| format!("no company in {from}"))?;
    let json = Exchange::read(&db)
        .and_then(|document| document.to_json())
        .map_err(|e| e.to_string())?;
    std::fs::write(to, json).map_err(|e| e.to_string())?;
    println!("wrote {to}");
    Ok(())
}

fn comparison(from: &str, to: &str) -> Result<(), String> {
    let db = CompanyDb::open(from).map_err(|e| e.to_string())?;
    db.company_name()
        .map_err(|_| format!("no company in {from}"))?;
    let json = Exchange::read(&db)
        .and_then(|document| document.to_comparison_json())
        .map_err(|e| e.to_string())?;
    std::fs::write(to, json).map_err(|e| e.to_string())?;
    println!("wrote {to}");
    Ok(())
}

fn csv(from: &str, dir: &str) -> Result<(), String> {
    let db = CompanyDb::open(from).map_err(|e| e.to_string())?;
    let document = Exchange::read(&db).map_err(|e| e.to_string())?;
    let written = document
        .write_csv_dir(std::path::Path::new(dir))
        .map_err(|e| e.to_string())?;
    println!(
        "{} -> {} files in {dir}",
        document.csv_summary(),
        written.len()
    );
    Ok(())
}

fn import(from: &str, to: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(from).map_err(|e| e.to_string())?;
    let document = Exchange::from_json(&text).map_err(|e| e.to_string())?;
    let mut db = CompanyDb::open(to).map_err(|e| e.to_string())?;
    let today = figtree_core::arap::Date::today();
    db.create_company(
        &document.company,
        &PeriodSettings::new(1, Period::new(today.year, today.month)),
        true,
        true,
    )
    .map_err(|e| e.to_string())?;
    document.write(&mut db).map_err(|e| e.to_string())?;
    println!(
        "imported {} accounts, {} journals, {} parties into {to}",
        document.accounts.len(),
        document.journals.len(),
        document.parties.len()
    );
    Ok(())
}
