use mtg_cards::{Catalog, Deck};
use mtg_replay::{Recording, Scenario};
use std::{env, fs, path::Path, time::Duration};

fn match_gauntlet(
    config: &str,
    catalog: Option<Catalog>,
    dir: &str,
    workers: &str,
    watchdog: &str,
) -> Result<(), String> {
    use mtg_runner::gauntlet;
    let config = serde_json::from_str(&read(config)?).map_err(|e| e.to_string())?;
    let workers = workers.parse::<usize>().map_err(|e| e.to_string())?;
    let watchdog = Duration::from_millis(watchdog.parse::<u64>().map_err(|e| e.to_string())?);
    let dir = Path::new(dir);
    let executable = env::current_exe().map_err(|e| e.to_string())?;
    let result = match catalog {
        Some(catalog) => {
            gauntlet::run_qualified_matches(config, catalog, dir, &executable, workers, watchdog)
        }
        None => gauntlet::run_matches(config, dir, &executable, workers, watchdog),
    }?;
    println!(
        "{}",
        serde_json::to_string(&result).map_err(|e| e.to_string())?
    );
    if result.cancelled || result.remaining > 0 {
        return Err(
            "campaign has unfinished jobs; technical incidents are not match results".into(),
        );
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, config, rest @ ..] if command == "match-preflight" && rest.len() <= 1 => {
            use mtg_runner::session::{Control, Session};
            let config = serde_json::from_str(&read(config)?).map_err(|e| e.to_string())?;
            let definitions = mtg_cards::turn_scenario_definitions();
            let controls = [Control::Bot; 2];
            if let [catalog] = rest {
                let catalog = serde_json::from_str(&read(catalog)?).map_err(|e| e.to_string())?;
                Session::new(config, &catalog, &definitions, controls)?;
                println!("Qualified match configuration accepted");
            } else {
                Session::development(config, &definitions, controls)?;
                println!("Development match configuration accepted");
            }
        }
        [command] if command == "deck-definitions" => {
            let definitions = mtg_cards::turn_scenario_definitions();
            for (name, definition) in definitions.iter() {
                if mtg_runner::matches::is_deck_definition(definition) {
                    println!("{name}");
                }
            }
        }
        [command,config,output] if command=="controlled-match"=>{
            let config:mtg_runner::matches::Config=serde_json::from_str(&read(config)?).map_err(|e|e.to_string())?;
            let definitions=mtg_cards::turn_scenario_definitions();
            let recording=mtg_runner::matches::play_development(config,&definitions)?;
            mtg_runner::matches::verify(&recording,&definitions)?;
            let data=serde_json::to_vec_pretty(&recording).map_err(|e|e.to_string())?;
            use std::io::Write;
            let mut file=fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e|e.to_string())?;
            file.write_all(&data).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
            println!("Development match completed and replay verified: {}",serde_json::to_string(&recording.result).map_err(|e|e.to_string())?);
        }
        [command,path] if command=="match-verify"=>{
            let recording:mtg_runner::matches::MatchRecording=serde_json::from_str(&read(path)?).map_err(|e|e.to_string())?;
            mtg_runner::matches::verify(&recording,&mtg_cards::turn_scenario_definitions())?;
            println!("Match replay verified");
        }
        [command,path,catalog] if command=="match-verify"=>{
            let recording = serde_json::from_str(&read(path)?).map_err(|e| e.to_string())?;
            let catalog = serde_json::from_str(&read(catalog)?).map_err(|e| e.to_string())?;
            mtg_runner::matches::verify_qualified(&recording, &mtg_cards::turn_scenario_definitions(), &catalog)?;
            println!("Match replay verified with catalog admission");
        }
        [command] if command=="gauntlet-worker"=>mtg_runner::gauntlet::worker()?,
        [command,dir] if command=="cancel-gauntlet"=>mtg_runner::gauntlet::cancel(Path::new(dir))?,
        [command,config,dir,workers,watchdog] if command=="match-gauntlet"=>{
            match_gauntlet(config, None, dir, workers, watchdog)?;
        }
        [command,config,catalog,dir,workers,watchdog] if command=="qualified-match-gauntlet"=>{
            let catalog = serde_json::from_str(&read(catalog)?).map_err(|e| e.to_string())?;
            match_gauntlet(config, Some(catalog), dir, workers, watchdog)?;
        }
        [command,config,dir,workers,watchdog] if command=="gauntlet"=>{
            let config:mtg_runner::gauntlet::Config=serde_json::from_str(&read(config)?).map_err(|e|e.to_string())?;
            let workers=workers.parse::<usize>().map_err(|e|e.to_string())?;
            let watchdog=std::time::Duration::from_millis(watchdog.parse::<u64>().map_err(|e|e.to_string())?);
            let result=mtg_runner::gauntlet::run(config,Path::new(dir),&env::current_exe().map_err(|e|e.to_string())?,workers,watchdog)?;
            println!("{}",serde_json::to_string(&result).map_err(|e|e.to_string())?);
            if result.cancelled || result.technical_failures>0 {return Err("campaign has unfinished jobs; technical incidents are not game results".into());}
        }
        [command,path,seed,output] if command=="seeded-self-play"=>{
            let case:mtg_replay::rules::Case=serde_json::from_str(&read(path)?).map_err(|e|e.to_string())?;
            let seed=seed.parse::<u64>().map_err(|e|e.to_string())?;
            let definitions=scenario_definitions(case.flow);
            let recording=mtg_runner::self_play_seeded(case,&definitions,seed,10000,10000)?;
            let data=serde_json::to_vec_pretty(&recording).map_err(|e|e.to_string())?;
            use std::io::Write;
            let mut file=fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e|e.to_string())?;
            file.write_all(&data).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
            println!("Seeded development self-play completed: {} decisions, {} recorded random outcomes; {}",recording.case.decisions.len(),recording.case.opening.as_ref().unwrap().random_outcomes.len(),mtg_core::RandomTape::SEEDED_ALGORITHM);
        }
        [command,path,output] if command=="controlled-self-play"=>{
            let case:mtg_replay::rules::Case=serde_json::from_str(&read(path)?).map_err(|e|e.to_string())?;
            let definitions=scenario_definitions(case.flow);
            let recording=mtg_runner::self_play(case,&definitions,10000,10000)?;
            let data=serde_json::to_vec_pretty(&recording).map_err(|e|e.to_string())?;
            use std::io::Write;
            let mut file=fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e|e.to_string())?;
            file.write_all(&data).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
            println!("Controlled self-play completed and replay verified: {} decisions",recording.case.decisions.len());
        }
        [command,path,output] if command=="rules-scenario"=>{
            let case:mtg_replay::rules::Case=serde_json::from_str(&read(path)?).map_err(|e|e.to_string())?;
            let recording=mtg_replay::rules::execute(&case,&scenario_definitions(case.flow))?;
            let data=serde_json::to_vec_pretty(&recording).map_err(|e|e.to_string())?;
            use std::io::Write;
            let mut file=fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e|e.to_string())?;
            file.write_all(&data).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
            println!("Recorded {} rules checkpoints",recording.checkpoints.len());
        }
        [command,path] if command=="rules-verify"=>{
            let recording:mtg_replay::rules::Recording=serde_json::from_str(&read(path)?).map_err(|e|e.to_string())?;
            mtg_replay::rules::verify(&recording,&scenario_definitions(recording.case.flow))?;
            println!("Rules replay verified");
        }

        [command,path] if command=="import"=>{
            let deck=Deck::parse(&read(path)?).map_err(|e|e.to_string())?;
            println!("{}",serde_json::to_string_pretty(&deck).map_err(|e|e.to_string())?);
            eprintln!("Parsed only; legality and playability have not been established.");
        }
        [command,path,catalog] if command=="validate"=>{
            let deck=Deck::parse(&read(path)?).map_err(|e|e.to_string())?;
            let catalog:Catalog=serde_json::from_str(&read(catalog)?).map_err(|e|e.to_string())?;
            deck.validate_for_play(&catalog).map_err(|e|e.to_string())?;
            println!("Deck passed catalog validation");
        }
        [command,path,output] if command=="scenario"=>{
            let scenario:Scenario=serde_json::from_str(&read(path)?).map_err(|e|e.to_string())?;
            let recording=mtg_replay::execute(&scenario)?;
            let data=serde_json::to_vec_pretty(&recording).map_err(|e|e.to_string())?;
            // Refuse to overwrite existing evidence.
            use std::io::Write;
            let mut file=fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e|e.to_string())?;
            file.write_all(&data).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
            println!("Recorded {} checkpoints",recording.checkpoints.len());
        }
        [command,path] if command=="verify"=>{
            let recording:Recording=serde_json::from_str(&read(path)?).map_err(|e|e.to_string())?;
            mtg_replay::verify(&recording)?;println!("Replay verified");
        }
        _=>return Err("usage: mtg-runner deck-definitions | match-preflight CONFIG [CATALOG] | import DECK | validate DECK CATALOG | scenario INPUT OUTPUT | verify RECORDING | rules-scenario INPUT OUTPUT | rules-verify RECORDING | controlled-self-play INPUT OUTPUT | seeded-self-play INPUT SEED OUTPUT | controlled-match CONFIG OUTPUT | match-verify RECORDING [CATALOG] | gauntlet CONFIG DIRECTORY WORKERS WATCHDOG_MS | match-gauntlet CONFIG DIRECTORY WORKERS WATCHDOG_MS | qualified-match-gauntlet CONFIG CATALOG DIRECTORY WORKERS WATCHDOG_MS | cancel-gauntlet DIRECTORY".into()),
    }
    Ok(())
}
fn read(path: impl AsRef<Path>) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| e.to_string())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1)
    }
}

fn scenario_definitions(flow: mtg_replay::rules::Flow) -> mtg_core::game::Definitions {
    match flow {
        mtg_replay::rules::Flow::DamageBoundary => mtg_cards::damage_scenario_definitions(),
        mtg_replay::rules::Flow::Turns
        | mtg_replay::rules::Flow::BeginningTurns
        | mtg_replay::rules::Flow::Opening => mtg_cards::turn_scenario_definitions(),
    }
}
