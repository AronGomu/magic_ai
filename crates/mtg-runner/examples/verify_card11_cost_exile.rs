fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("provide a CARD11 cost and exile rules recording")?;
    let record = serde_json::from_reader(std::fs::File::open(path)?)?;
    mtg_replay::rules::verify(&record, &mtg_cards::negation_companion_definitions())?;
    println!(
        "{} verified across {} checkpoints",
        record.case.name,
        record.checkpoints.len()
    );
    Ok(())
}
