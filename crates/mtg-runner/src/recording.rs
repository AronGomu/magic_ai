//! One live-observation/re-execution check for automated and interactive games.
use mtg_core::{
    Player,
    game::{Definitions, Game, Progress, View},
};
use mtg_replay::rules::{self, Case, Decision, Expected, Recording};

pub(crate) struct GameLog {
    case: Case,
    observed: Vec<String>,
}
fn observation_hash(game: &Game<'_>) -> Result<String, String> {
    mtg_replay::hash(&[game.observe(Player::One), game.observe(Player::Two)])
        .map_err(|e| e.to_string())
}
impl GameLog {
    pub(crate) fn new(mut case: Case, game: &Game<'_>) -> Result<Self, String> {
        case.decisions.clear();
        case.assertions.clear();
        Ok(Self {
            case,
            observed: vec![observation_hash(game)?],
        })
    }
    pub(crate) fn len(&self) -> usize {
        self.case.decisions.len()
    }
    pub(crate) fn push(&mut self, decision: Decision, game: &Game<'_>) -> Result<(), String> {
        let observed = observation_hash(game)?;
        self.case.decisions.push(decision);
        self.observed.push(observed);
        Ok(())
    }
    pub(crate) fn finish(
        &self,
        game: &Game<'_>,
        definitions: &Definitions,
        export_random: bool,
        human: bool,
    ) -> Result<Recording, String> {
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
        self.finish_case(case, view, definitions)
    }

    /// Seal a prepared original at its scripted stop, including midgame stops.
    #[cfg(test)]
    pub(crate) fn finish_prepared(
        &self,
        game: &Game<'_>,
        definitions: &Definitions,
    ) -> Result<Recording, String> {
        self.finish_case(self.case.clone(), game.observe(Player::One), definitions)
    }

    fn finish_case(
        &self,
        mut case: Case,
        view: View,
        definitions: &Definitions,
    ) -> Result<Recording, String> {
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
        let recording = rules::execute(&case, definitions)?;
        if recording.checkpoints.len() != self.observed.len() {
            return Err("self-play checkpoint count changed".into());
        }
        for (index, (checkpoint, expected)) in
            recording.checkpoints.iter().zip(&self.observed).enumerate()
        {
            if mtg_replay::hash(&checkpoint.observations).map_err(|e| e.to_string())? != *expected {
                return Err(format!(
                    "self-play replay observation mismatch at checkpoint {index}"
                ));
            }
        }
        rules::verify(&recording, definitions)?;
        Ok(recording)
    }
}
