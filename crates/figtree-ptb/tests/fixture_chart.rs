//! The decoder against the fixture, checked by the reference's own export.
//!
//! Both files stay in the local cache because they are not ours to publish, so
//! the test reports that it ran nothing when they are absent rather than
//! pretending to pass.

use figtree_ptb::Ptb;

#[test]
fn every_decoded_account_matches_the_reference_export() {
    let home = std::env::var("HOME").expect("HOME");
    let ptb = std::path::PathBuf::from(&home).join(".cache/figtree-ptb-local/synth-parity.ptb");
    let csv = std::path::PathBuf::from(&home).join(".cache/figtree-ptb-local/CHART.CSV");
    if !ptb.is_file() || !csv.is_file() {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    }

    let exported = std::fs::read_to_string(&csv).expect("chart export");
    let mut known = std::collections::HashMap::new();
    for line in exported.lines().filter(|l| !l.trim().is_empty()) {
        let mut cols = line.split(',');
        let (Some(number), Some(description), Some(kind)) = (cols.next(), cols.next(), cols.next())
        else {
            continue;
        };
        if let Ok(kind) = kind.trim().parse::<u16>() {
            known.insert(
                number.trim().to_string(),
                (description.trim().to_string(), kind),
            );
        }
    }
    assert!(
        known.len() > 40,
        "the export should list the whole chart, got {}",
        known.len()
    );

    let backup = Ptb::open(&ptb).expect("fixture opens");
    let accounts = backup.accounts().expect("chart decodes");
    let missing: Vec<&String> = known
        .keys()
        .filter(|number| !accounts.iter().any(|a| &a.number == *number))
        .collect();
    assert!(
        missing.is_empty(),
        "decoded {} of {} accounts; missing {missing:?}",
        accounts.len(),
        known.len()
    );

    let mut wrong = Vec::new();
    for account in &accounts {
        match known.get(&account.number) {
            None => wrong.push(format!("{} is not in the export", account.number)),
            Some((description, kind)) => {
                if description != &account.description || kind != &account.kind {
                    wrong.push(format!(
                        "{} decoded as {:?}/{} but the export says {:?}/{}",
                        account.number, account.description, account.kind, description, kind
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "decoder disagrees with the export: {wrong:#?}"
    );
}

/// The backup names one synthetic customer and one vendor; both must come out
/// of the address records without borrowing the stale copies' mangled text.
#[test]
fn the_fixture_parties_come_out_of_its_address_records() {
    let home = std::env::var("HOME").expect("HOME");
    let ptb = std::path::PathBuf::from(&home).join(".cache/figtree-ptb-local/synth-parity.ptb");
    if !ptb.is_file() {
        eprintln!("fixture not in the cache; nothing checked");
        return;
    }
    let backup = Ptb::open(&ptb).expect("fixture opens");
    let parties = backup.parties().expect("parties decode");
    let customer = parties
        .iter()
        .find(|p| p.customer)
        .unwrap_or_else(|| panic!("a customer; parties were {parties:?}"));
    let vendor = parties.iter().find(|p| !p.customer).expect("a vendor");
    assert!(
        customer.name.starts_with("Synthetic Customer"),
        "customer name reads {:?}",
        customer.name
    );
    assert_eq!(vendor.name, "Synthetic Vendor One");
}
