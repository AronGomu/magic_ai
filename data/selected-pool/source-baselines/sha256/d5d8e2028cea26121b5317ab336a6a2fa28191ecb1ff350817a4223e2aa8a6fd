//! Generate exclusively new local fixtures after checking their semantic outcomes.
#[path = "../tests/common/graveyard_replacements_native.rs"]
mod scenarios;
use std::io::Write;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).expect("new output directory");
    std::fs::create_dir(&out)?;
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs) {
        let record = mtg_replay::rules::execute(&case, &defs)?;
        mtg_replay::rules::verify(&record, &defs)?;
        let path = std::path::Path::new(&out).join(format!("{}.json", case.name));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(&serde_json::to_vec_pretty(&case)?)?;
        file.write_all(b"\n")?;
        println!("{}: {} decisions", case.name, case.decisions.len());
    }
    Ok(())
}
