//! Print what a `.ptb` says in the shape the compatibility harness compares.
//!
//!   cargo run -p figtree-app --example sheet -- backup.ptb
//!
//! Read-only: the same reader the restore wizard uses, never a write.
//!
//!   cargo run -p figtree-app --example sheet -- backup.ptb --rows
//!
//! `--rows` lists every row the reader decoded, with its transaction and
//! account, which is what a missing figure is looked for in.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: sheet <backup.ptb> [--rows]")?;
    if std::env::args().any(|a| a == "--rows") {
        let backup = figtree_ptb::Ptb::open(std::path::Path::new(&path))?;
        let rows = backup.journal_rows()?;
        println!(
            "rows {} without an account {}",
            rows.len(),
            rows.iter().filter(|r| r.account.is_none()).count()
        );
        let chart = backup.table("CHART.DAT")?;
        println!("chart ids {}", chart.account_ids().len());
        for row in rows {
            println!(
                "trx {:>4} id {:>3} {:>6} {:>10}.{:02} {}",
                row.transaction,
                row.account_id,
                row.account.unwrap_or_default(),
                row.cents / 100,
                row.cents % 100,
                if row.credit { "credit" } else { "debit" },
            );
        }
        return Ok(());
    }
    if std::env::args().any(|a| a == "--headers") {
        let backup = figtree_ptb::Ptb::open(std::path::Path::new(&path))?;
        for journal in backup.journals()? {
            let trx: Vec<u32> = journal.rows.iter().map(|r| r.transaction).collect();
            println!(
                "{} {:?} lines {} rows {:?}",
                journal.date,
                journal.reference,
                journal.lines.len(),
                trx
            );
        }
        return Ok(());
    }
    if let Some(at) = std::env::args().position(|a| a == "--write") {
        // The restore path itself, into a named database file: the same company
        // the wizard builds, so the exchange CSVs can be taken from it.
        let target = std::env::args()
            .nth(at + 1)
            .ok_or("--write needs a database path")?;
        let (db, written) = figtree_app::restore::company_from_backup(
            std::path::Path::new(&path),
            "COMPAT SYNTH8",
            &figtree_core::period::PeriodSettings::new(
                1,
                figtree_core::period::Period::new(2026, 12),
            ),
        )?;
        db.save_copy(&target)?;
        println!("wrote {written} entries into {target}");
        let document = figtree_store::exchange::Exchange::read(&db)?;
        println!("{}", document.csv_summary());
        return Ok(());
    }
    let sheet = figtree_app::restore::backup_comparison(std::path::Path::new(&path))?;
    println!("{}", serde_json::to_string_pretty(&sheet)?);
    Ok(())
}
