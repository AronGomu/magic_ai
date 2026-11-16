#[path = "../tests/common/mill_watchers.rs"]
mod scenarios;
use std::io::Write;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output directory"));
    std::fs::create_dir(&out)?;
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs) {
        let record = mtg_replay::rules::execute(&case, &defs)?;
        mtg_replay::rules::verify(&record, &defs)?;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(out.join(format!("{}.json", case.name)))?;
        f.write_all(&serde_json::to_vec_pretty(&case)?)?;
        f.write_all(b"\n")?;
        println!("{}: {} decisions", case.name, case.decisions.len());
    }
    Ok(())
}
