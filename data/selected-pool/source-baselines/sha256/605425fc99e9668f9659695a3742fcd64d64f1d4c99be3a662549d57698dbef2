//! Diagnostic entry point for the verified presentation model, not the GUI.
use mtg_core::Player;
use mtg_desktop::replay::load_development;

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or(
        "usage: mtg-desktop RECORDING.json [--frame N | --game N --checkpoint N] [--player one|two] [--inspect]",
    )?;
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
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
