//! Seed binding for already recorded decisions, without rerunning the policy.
use mtg_core::{
    Player,
    game::{Definitions, Game, OpeningSetup, Progress},
};
use mtg_replay::rules::{self, Recording};
pub(crate) fn verify(
    opening: &OpeningSetup,
    seed: u64,
    max_decisions: usize,
    record: &Recording,
    definitions: &Definitions,
) -> Result<(), String> {
    rules::verify(record, definitions)?;
    let recorded = record
        .case
        .opening
        .as_ref()
        .ok_or("missing recorded opening")?;
    if opening.decks != recorded.decks
        || opening.starting_player != recorded.starting_player
        || record.case.decisions.len() > max_decisions
    {
        return Err("recording differs from issued job".into());
    }
    // Replay the submitted decisions with the issued seed. This verifies seed
    // binding without invoking or changing policy work during resume.
    let mut game = Game::start_seeded(definitions, opening, seed).map_err(|e| e.to_string())?;
    for (index, checkpoint) in record.checkpoints.iter().enumerate() {
        if index > 0 {
            let decision = &record.case.decisions[index - 1];
            game.act(decision.actor, &decision.action)
                .map_err(|e| e.to_string())?;
        }
        if checkpoint.observations != [game.observe(Player::One), game.observe(Player::Two)] {
            return Err(format!("seeded observation mismatch at {index}"));
        }
    }
    if game.recorded_random_outcomes() != recorded.random_outcomes {
        return Err("seeded random outcomes differ".into());
    }
    if !matches!(
        record.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(_) | Progress::Draw
    ) {
        return Err("recording has no game result".into());
    }
    Ok(())
}
