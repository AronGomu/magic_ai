//! Seed binding for already recorded decisions, without rerunning the policy.
use mtg_core::game::{Definitions, OpeningSetup, Progress};
use mtg_replay::rules::{self, Recording};
pub(crate) fn verify(
    opening: &OpeningSetup,
    seed: u64,
    max_decisions: usize,
    record: &Recording,
    definitions: &Definitions,
) -> Result<(), String> {
    if !opening.random_outcomes.is_empty() {
        return Err("seeded opening cannot also supply random outcomes".into());
    }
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
    // Verify checkpoints, assertions, and seed binding in one streaming pass.
    rules::verify_opening_seeded(record, definitions, seed)?;
    if !matches!(
        record.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(_) | Progress::Draw
    ) {
        return Err("recording has no game result".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_core::Player;
    use mtg_replay::rules::{Case, Flow, Source};

    fn sample_opening() -> OpeningSetup {
        OpeningSetup {
            starting_player: Player::One,
            decks: [vec!["Forest".into(); 7], vec!["Mountain".into(); 7]],
            random_outcomes: vec![],
        }
    }

    fn sample_case(opening: OpeningSetup) -> Case {
        Case {
            schema: 5,
            flow: Flow::Opening,
            name: "seeded-verify-unit".into(),
            source: Source {
                engine: "project".into(),
                revision: "test".into(),
                file: "crates/mtg-runner/src/seeded.rs".into(),
                method: "unit test".into(),
                license: "project".into(),
            },
            setup: None,
            opening: Some(opening),
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        }
    }

    #[test]
    fn fused_seeded_verify_rejects_wrong_seed_tampered_tape_observations_and_state_hash() {
        let defs = mtg_cards::turn_scenario_definitions_ref();
        let opening = sample_opening();
        let seed = 42;
        let record =
            crate::self_play_seeded(sample_case(opening.clone()), defs, seed, 1000, 10000).unwrap();
        verify(&opening, seed, 1000, &record, defs).unwrap();

        // Wrong seed rejected with message containing "seeded".
        let err = verify(&opening, seed + 1, 1000, &record, defs).unwrap_err();
        assert!(err.contains("seeded"), "{err}");

        // Tampered random outcome directly in record rejected.
        let mut tampered_tape = record.clone();
        let flipped = (tampered_tape.case.opening.as_ref().unwrap().random_outcomes[0] + 1) % 7;
        tampered_tape.case.opening.as_mut().unwrap().random_outcomes[0] = flipped;
        let err = verify(&opening, seed, 1000, &tampered_tape, defs).unwrap_err();
        assert!(err.contains("seeded"), "{err}");

        // Internally consistent recording generated from a tampered random tape passes unseeded
        // rules::verify, yet MUST be rejected by fused seeded::verify.
        let mut forged_case = sample_case(opening.clone());
        let mut forged_tape = record.case.opening.as_ref().unwrap().random_outcomes.clone();
        forged_tape[0] = (forged_tape[0] + 1) % 7;
        forged_case.opening.as_mut().unwrap().random_outcomes = forged_tape;
        let forged_record = crate::self_play(forged_case, defs, 1000, 10000).unwrap();
        rules::verify(&forged_record, defs).unwrap();
        let err = verify(&opening, seed, 1000, &forged_record, defs).unwrap_err();
        assert!(err.contains("seeded"), "{err}");

        // Internally consistent recording with an extra trailing random outcome passes unseeded
        // rules::verify, yet MUST be rejected by fused seeded::verify.
        let mut trailing_case = record.case.clone();
        trailing_case
            .opening
            .as_mut()
            .unwrap()
            .random_outcomes
            .push(0);
        let trailing_record = rules::execute(&trailing_case, defs).unwrap();
        rules::verify(&trailing_record, defs).unwrap();
        let err = verify(&opening, seed, 1000, &trailing_record, defs).unwrap_err();
        assert!(err.contains("seeded"), "{err}");

        // Truncated random tape (exhausted during opening shuffle) rejected with "seeded".
        let mut short_random = record.clone();
        short_random
            .case
            .opening
            .as_mut()
            .unwrap()
            .random_outcomes
            .truncate(5);
        let err = verify(&opening, seed, 1000, &short_random, defs).unwrap_err();
        assert!(err.contains("seeded"), "{err}");

        // Popping only the last random outcome changes checkpoint[0].state_hash and is rejected.
        let mut popped_random = record.clone();
        popped_random
            .case
            .opening
            .as_mut()
            .unwrap()
            .random_outcomes
            .pop();
        assert!(verify(&opening, seed, 1000, &popped_random, defs).is_err());

        // Tampered observation rejected.
        let mut bad_obs = record.clone();
        bad_obs.checkpoints[0].observations[0].state.life[0] = 99;
        assert!(verify(&opening, seed, 1000, &bad_obs, defs).is_err());

        // Tampered state_hash rejected.
        let mut bad_hash = record.clone();
        let last = bad_hash.checkpoints.len() - 1;
        bad_hash.checkpoints[last].state_hash = "f".repeat(64);
        assert!(verify(&opening, seed, 1000, &bad_hash, defs).is_err());

        // Exceeded max_decisions rejected.
        assert!(verify(&opening, seed, 0, &record, defs).is_err());

        // Wrong opening starting player rejected.
        let mut wrong_opening = opening.clone();
        wrong_opening.starting_player = Player::Two;
        assert!(verify(&wrong_opening, seed, 1000, &record, defs).is_err());

        // Explicit random outcomes on issued opening rejected.
        let mut explicit_opening = opening;
        explicit_opening.random_outcomes.push(0);
        assert!(verify(&explicit_opening, seed, 1000, &record, defs).is_err());
    }
}
