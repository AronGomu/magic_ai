//! Diagnostic entry point for the verified presentation model, not the GUI.
use mtg_core::Player;
use mtg_desktop::live::{State, Worker};
use mtg_desktop::replay::load_development;
use mtg_runner::session::{Control, Status};
use std::time::{Duration, Instant};

fn check_development(path: &str) -> Result<(), String> {
    use std::sync::{Arc, Condvar, Mutex};
    let prepared = mtg_desktop::selection::development(path.into(), Player::One)?;
    let identity = prepared.files()[0].sha256.clone();
    let signal = Arc::new((Mutex::new(0u64), Condvar::new()));
    let wake_signal = Arc::clone(&signal);
    let worker = Worker::prepared(prepared, move || {
        let (lock, condvar) = &*wake_signal;
        let mut generation = lock.lock().unwrap_or_else(|p| p.into_inner());
        *generation += 1;
        condvar.notify_all();
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    let (lock, condvar) = &*signal;
    let mut last_sequence = None;
    let result = loop {
        let seen_signal = *lock.lock().unwrap_or_else(|p| p.into_inner());
        let update = match last_sequence {
            None => Some(worker.snapshot()),
            Some(seq) => worker.snapshot_if_newer(seq),
        };
        if let Some(update) = update {
            last_sequence = Some(update.sequence);
            if let Some(error) = update.error {
                break Err(error);
            }
            if let Some(frame) = update.frame
                && matches!(
                    frame.status,
                    Status::Decision {
                        actor: Player::One,
                        control: Control::Human
                    }
                )
            {
                break Ok(());
            }
            if !matches!(update.state, State::Starting | State::Running) {
                break Err(format!(
                    "Development worker ended before a human choice: {:?}",
                    update.state
                ));
            }
        }
        if Instant::now() >= deadline {
            break Err("Timed out waiting for a human choice. Check the matching desktop worker and try the bundled fixture.".into());
        }
        let mut guard = lock.lock().unwrap_or_else(|p| p.into_inner());
        while *guard == seen_signal {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            guard = condvar
                .wait_timeout(guard, remaining)
                .unwrap_or_else(|p| p.into_inner())
                .0;
        }
    };
    worker.cancel();
    let joined = worker.join();
    result?;
    joined?;
    println!(
        "Development fixture reached a human choice and the worker was reaped (fixture SHA-256 {identity})"
    );
    Ok(())
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or(
        "usage: mtg-desktop RECORDING.json [--frame N | --game N --checkpoint N] [--player one|two] [--inspect]\n       mtg-desktop --check-development MATCH_CONFIG.json\n       mtg-desktop --version",
    )?;
    if path == "--check-development" {
        let fixture = args.next().ok_or("Expected a development fixture path")?;
        if args.next().is_some() {
            return Err("usage: mtg-desktop --check-development MATCH_CONFIG.json".into());
        }
        return check_development(&fixture);
    }
    let mut frame = None;
    let mut game = None;
    let mut checkpoint = None;
    let mut player = Player::One;
    let mut inspect = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--frame" if frame.is_none() => {
                frame = Some(
                    args.next()
                        .ok_or("missing frame")?
                        .parse::<usize>()
                        .map_err(|_| "invalid frame")?,
                )
            }
            "--game" if game.is_none() => {
                game = Some(
                    args.next()
                        .ok_or("missing game")?
                        .parse::<u32>()
                        .map_err(|_| "invalid game")?,
                )
            }
            "--checkpoint" if checkpoint.is_none() => {
                checkpoint = Some(
                    args.next()
                        .ok_or("missing checkpoint")?
                        .parse::<usize>()
                        .map_err(|_| "invalid checkpoint")?,
                )
            }
            "--player" => {
                player = match args.next().as_deref() {
                    Some("one") => Player::One,
                    Some("two") => Player::Two,
                    _ => return Err("player must be one or two".into()),
                }
            }
            "--inspect" => inspect = true,
            _ => return Err(format!("unknown or duplicate option: {arg}")),
        }
    }
    if frame.is_some() && (game.is_some() || checkpoint.is_some()) {
        return Err("choose either --frame or --game/--checkpoint".into());
    }
    if checkpoint.is_some() && game.is_none() {
        return Err("--checkpoint requires --game".into());
    }
    let input = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let mut replay = load_development(&input).map_err(|e| e.to_string())?;
    if let Some(game) = game {
        replay
            .seek_game(game, checkpoint.unwrap_or(0))
            .map_err(|e| e.to_string())?;
    } else if let Some(frame) = frame {
        replay.seek(frame).map_err(|e| e.to_string())?;
    }
    replay.set_perspective(player);
    replay.set_inspection(inspect);
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "verified": true,
            "games": replay.game_count(),
            "frame": replay.frame(),
            "inspection": replay.inspection(),
        }))
        .map_err(|e| e.to_string())?
    );
    Ok(())
}
fn main() {
    if mtg_desktop::version_requested() {
        mtg_desktop::print_version();
        return;
    }
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
