//! Verify a recorded Session with the test-only Stack Lens definition.
#[path = "../tests/support/card11_stack_lens.rs"]
mod stack_lens;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("provide a rules recording")?;
    let recording = serde_json::from_reader(std::fs::File::open(path)?)?;
    mtg_replay::rules::verify(&recording, &stack_lens::definitions())?;
    println!("Rules replay verified");
    Ok(())
}
