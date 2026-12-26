//! One live-observation/re-execution check for automated and interactive games.
use mtg_core::{
    Player,
    game::{Definitions, Game, OpeningSetup, Progress, View},
};
use mtg_replay::rules::{self, Case, Decision, Expected, Recording};
use std::collections::VecDeque;

pub(crate) struct GameLog {
    case: Case,
    observed: VecDeque<[View; 2]>,
}
fn observe_both(game: &Game<'_>) -> [View; 2] {
    [game.observe(Player::One), game.observe(Player::Two)]
}
impl GameLog {
    pub(crate) fn new(mut case: Case, game: &Game<'_>) -> Result<Self, String> {
        case.decisions.clear();
        case.assertions.clear();
        let mut observed = VecDeque::new();
        observed.push_back(observe_both(game));
        Ok(Self { case, observed })
    }
    pub(crate) fn len(&self) -> usize {
        self.case.decisions.len()
    }
    pub(crate) fn push(&mut self, decision: Decision, game: &Game<'_>) -> Result<(), String> {
        self.case.decisions.push(decision);
        self.observed.push_back(observe_both(game));
        Ok(())
    }
    #[cfg(test)]
    pub(crate) fn finish(
        &self,
        game: &Game<'_>,
        definitions: &Definitions,
        export_random: bool,
        human: bool,
    ) -> Result<Recording, String> {
        let (case, view) = self.build_finished_case(game, export_random, human)?;
        self.finish_case_borrowing(case, view, definitions)
    }

    pub(crate) fn finish_consuming(
        &mut self,
        game: &Game<'_>,
        definitions: &Definitions,
        export_random: bool,
        seed: Option<u64>,
        human: bool,
    ) -> Result<Recording, String> {
        let (case, view) = self.build_finished_case(game, export_random, human)?;
        self.finish_case_consuming(case, view, definitions, seed)
    }

    fn build_finished_case(
        &self,
        game: &Game<'_>,
        export_random: bool,
        human: bool,
    ) -> Result<(Case, View), String> {
        let mut case = self.case.clone();
        if export_random {
            case.opening
                .as_mut()
                .ok_or("random export requires opening decks")?
                .random_outcomes = game.recorded_random_outcomes().to_vec();
        }
        let view = game.observe(Player::One);
        if !matches!(view.progress, Progress::Winner(_) | Progress::Draw) {
            return Err("self-play stopped without a game result".into());
        }
        if human {
            case.name = format!("{}-human-play", case.name);
            case.source.engine = "Magic_AI development human/bot session".into();
            case.source.file = "crates/mtg-runner/src/session.rs".into();
            case.source.method =
                "human/bot play; observed final state, not an independent oracle".into();
        } else {
            case.name = format!("{}-generalist-self-play", case.name);
            case.source.engine = "Magic_AI development policy".into();
            case.source.file = "crates/mtg-policy/src/generalist.rs".into();
            case.source.method =
                "generalist-self-play; observed final state, not an independent oracle".into();
        }
        case.source.revision = "development".into();
        case.source.license = "Project-owned scenario".into();
        Ok((case, view))
    }

    /// Finish a seeded match game in one canonical replay pass that binds both
    /// live observations and the issued opening/seed, matching `seeded::verify`.
    pub(crate) fn finish_seeded(
        &mut self,
        game: &Game<'_>,
        definitions: &Definitions,
        opening: &OpeningSetup,
        seed: u64,
        max_decisions: usize,
        human: bool,
    ) -> Result<Recording, String> {
        if !opening.random_outcomes.is_empty() {
            return Err("seeded opening cannot also supply random outcomes".into());
        }
        let recorded = self
            .case
            .opening
            .as_ref()
            .ok_or("missing recorded opening")?;
        if opening.decks != recorded.decks
            || opening.starting_player != recorded.starting_player
            || self.case.decisions.len() > max_decisions
        {
            return Err("recording differs from issued job".into());
        }
        self.finish_consuming(game, definitions, true, Some(seed), human)
    }

    /// Seal a prepared original at its scripted stop, including midgame stops.
    #[cfg(test)]
    pub(crate) fn finish_prepared(
        &self,
        game: &Game<'_>,
        definitions: &Definitions,
    ) -> Result<Recording, String> {
        self.finish_case_borrowing(self.case.clone(), game.observe(Player::One), definitions)
    }

    #[cfg(test)]
    fn finish_case_borrowing(
        &self,
        mut case: Case,
        view: View,
        definitions: &Definitions,
    ) -> Result<Recording, String> {
        push_final_assertion(&mut case, view);
        let expected_len = self.observed.len();
        let recording = rules::execute_with_observer(&case, definitions, None, |index, cp| {
            let Some(expected) = self.observed.get(index) else {
                return Err("self-play checkpoint count changed".into());
            };
            if cp.observations != *expected {
                return Err(format!(
                    "self-play replay observation mismatch at checkpoint {index}"
                ));
            }
            Ok(())
        })?;
        if recording.checkpoints.len() != expected_len {
            return Err("self-play checkpoint count changed".into());
        }
        Ok(recording)
    }

    fn finish_case_consuming(
        &mut self,
        mut case: Case,
        view: View,
        definitions: &Definitions,
        seed: Option<u64>,
    ) -> Result<Recording, String> {
        push_final_assertion(&mut case, view);
        let expected_len = self.observed.len();
        if expected_len != case.decisions.len() + 1 {
            return Err("self-play checkpoint count changed".into());
        }
        // Drain observed views as checkpoints are constructed so total live
        // views in memory stays bounded to one game rather than 2x.
        let mut observed = std::mem::take(&mut self.observed);
        let recording = rules::execute_with_observer(&case, definitions, seed, |index, cp| {
            let Some(expected) = observed.pop_front() else {
                return Err("self-play checkpoint count changed".into());
            };
            if cp.observations != expected {
                return Err(format!(
                    "self-play replay observation mismatch at checkpoint {index}"
                ));
            }
            Ok(())
        })?;
        if !observed.is_empty() || recording.checkpoints.len() != expected_len {
            return Err("self-play checkpoint count changed".into());
        }
        Ok(recording)
    }
}

fn push_final_assertion(case: &mut Case, view: View) {
    case.assertions.push(Expected {
        checkpoint: case.decisions.len(),
        life: view.state.life,
        stack_size: view.stack.len(),
        progress: view.progress,
        step: view.turn.map(|t| t.step),
        creatures: Some(view.creatures),
        hand_sizes: Some(view.state.hand_sizes),
        library_sizes: Some(view.state.library_sizes),
    });
}
