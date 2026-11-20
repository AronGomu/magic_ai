//! Verify a Mistrise Village port with its original's named assertions.
#[path = "../tests/support/card11_mistrise.rs"]
mod original;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("provide a Mistrise Village rules recording")?;
    let record = serde_json::from_reader(std::fs::File::open(path)?)?;
    mtg_replay::rules::verify(&record, &mtg_cards::mistrise_original_definitions())?;
    original::verify_assertions(&record)?;
    println!(
        "{} verified across {} checkpoints",
        record.case.name,
        record.checkpoints.len()
    );
    Ok(())
}
