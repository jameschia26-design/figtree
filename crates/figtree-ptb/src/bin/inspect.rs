//! `inspect` — read a `.ptb` backup and report its tables, read-only.
//!
//!   cargo run -p figtree-ptb --bin inspect -- backup.ptb
//!
//! It prints names, page sizes and record counts only. Field values stay in
//! the file; the importer opens nothing for writing.
use figtree_ptb::Ptb;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: inspect <backup.ptb>")?;
    let backup = Ptb::open(std::path::Path::new(&path))?;
    let names: Vec<&str> = backup.names().collect();
    if std::env::args().any(|a| a == "--company") {
        match backup.read_company() {
            Ok(company) => println!(
                "company: {} accounts, {} journals, {} parties",
                company.accounts.len(),
                company.journals.len(),
                company.parties.len()
            ),
            Err(why) => println!("company: refused - {why}"),
        }
        return Ok(());
    }
    if std::env::args().any(|a| a == "--counts") {
        // Counts only: the shapes the importer recognises, never a value.
        let accounts = backup.accounts().unwrap_or_default();
        let numeric = accounts
            .iter()
            .filter(|a| a.number.chars().all(|c| c.is_ascii_digit()))
            .count();
        println!("accounts {} (all-digit numbers {numeric})", accounts.len());
        return Ok(());
    }
    if std::env::args().any(|a| a == "--accounts") {
        // Number and heading only, as JSON: the shape both sides compare.
        let accounts = backup.accounts().unwrap_or_default();
        let rows: Vec<String> = accounts
            .iter()
            .map(|a| {
                format!(
                    "{{\"number\":\"{}\",\"name\":\"{}\"}}",
                    a.number,
                    a.description.replace('\\', "\\\\").replace('"', "\\\"")
                )
            })
            .collect();
        println!("[{}]", rows.join(","));
        return Ok(());
    }
    println!("members {}", names.len());
    for summary in backup.summary() {
        println!(
            "{:<16} page {:>5}  records {:>7}  bad {:>3}  dup {:>3}  pages {}/{}",
            summary.name,
            summary.page_size,
            summary.records,
            summary.bad_records,
            summary.duplicates,
            summary.data_pages,
            summary.pages
        );
    }
    Ok(())
}
