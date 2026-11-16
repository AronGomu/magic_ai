//! P02B bounded preservation capture. Creates fresh output; never updates recordings.
use mtg_replay::rules::{self, Case, Flow};
use std::{fs, path::Path};
fn visit(path: &Path, files: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(path)? {
        let path = entry?.path();
        if path.is_dir() {
            visit(&path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "json") {
            files.push(path);
        }
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).expect("fresh output directory");
    let out = Path::new(&out);
    fs::create_dir(out)?;
    let previous = std::env::args().nth(2);
    let turns = mtg_cards::turn_scenario_definitions();
    let damage = mtg_cards::damage_scenario_definitions();
    fs::write(
        out.join("turn-definitions.json"),
        serde_json::to_vec(&turns)?,
    )?;
    fs::write(
        out.join("damage-definitions.json"),
        serde_json::to_vec(&damage)?,
    )?;
    let mut files = vec![];
    visit(Path::new("fixtures"), &mut files)?;
    files.sort();
    let mut results = std::collections::BTreeMap::new();
    for path in files {
        // Non-rules fixtures have separate formats and are outside this capture.
        let Ok(case) = serde_json::from_slice::<Case>(&fs::read(&path)?) else {
            continue;
        };
        let defs = if case.flow == Flow::DamageBoundary {
            &damage
        } else {
            &turns
        };
        match rules::execute(&case, defs) {
            Ok(recording) => {
                rules::verify(&recording, defs)?;
                if let Some(previous) = &previous {
                    let old: rules::Recording =
                        serde_json::from_slice(&fs::read(Path::new(previous).join(&path))?)?;
                    assert_ne!(old.engine_source_hash, recording.engine_source_hash);
                    assert!(
                        rules::verify(&old, defs).is_err(),
                        "old identity must fail closed"
                    );
                    // Bounded preservation comparison, never a playback migration.
                    let mut comparison = serde_json::to_value(&recording)?;
                    let mut original = serde_json::to_value(&old)?;
                    comparison
                        .as_object_mut()
                        .unwrap()
                        .remove("engine_source_hash");
                    original
                        .as_object_mut()
                        .unwrap()
                        .remove("engine_source_hash");
                    assert_eq!(comparison, original, "replay changed: {}", path.display());
                }
                let target = out.join(&path);
                fs::create_dir_all(target.parent().unwrap())?;
                fs::write(target, serde_json::to_vec(&recording)?)?;
                results.insert(path.display().to_string(), "verified".to_owned());
            }
            Err(error) => {
                results.insert(
                    path.display().to_string(),
                    format!("execute failed: {error}"),
                );
            }
        }
    }
    fs::write(
        out.join("results.json"),
        serde_json::to_vec_pretty(&results)?,
    )?;
    let mut admission = std::collections::BTreeMap::new();
    for entry in fs::read_dir("docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks")? {
        let path = entry?.path();
        let deck = mtg_cards::Deck::parse(&fs::read_to_string(&path)?)?;
        admission.insert(
            path.display().to_string(),
            format!(
                "{:?}",
                deck.validate_for_play(&mtg_cards::Catalog::default())
            ),
        );
    }
    fs::write(
        out.join("admission.json"),
        serde_json::to_vec_pretty(&admission)?,
    )?;
    if let Some(previous) = &previous {
        for file in [
            "turn-definitions.json",
            "damage-definitions.json",
            "results.json",
            "admission.json",
        ] {
            assert_eq!(
                fs::read(out.join(file))?,
                fs::read(Path::new(previous).join(file))?,
                "changed {file}"
            );
        }
    }
    println!(
        "captured {} rules cases and {} strict admission results; engine {}",
        results.len(),
        admission.len(),
        rules::engine_source_hash()
    );
    Ok(())
}
