//! Untimed first-to-two-wins matches and private between-game decisions.
//! Tournament clocks, penalties, concessions and intentional draws are separate.
use mtg_cards::{Catalog, Deck};
use mtg_core::{
    Player,
    game::{Definition, Definitions, OpeningSetup, Progress},
};
use mtg_policy::match_play::{Action, Plan, Prompt, View};
use mtg_replay::rules::{self, Case, Flow, Recording, Source};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub decks: [Deck; 2],
    pub first_chooser: Player,
    pub seed: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub setup: Setup,
    pub plans: [Plan; 2],
    pub max_games: u32,
    pub max_decisions: usize,
    pub work_per_decision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    ChooseStarter { chooser: Player },
    Sideboarding { chooser: Player },
    Playing { chooser: Player, starter: Player },
    Finished { winner: Player },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    registered: Setup,
    decks: [Deck; 2],
    proposed: [Option<Deck>; 2],
    phase: Phase,
    wins: [u8; 2],
    draws: u32,
    games: u32,
    seen_opponent: [BTreeSet<String>; 2],
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    pub wins: [u8; 2],
    pub draws: u32,
    pub games: u32,
    pub winner: Option<Player>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRequest {
    pub number: u32,
    pub seed: u64,
    pub opening: OpeningSetup,
}
pub struct Match<'a> {
    definitions: &'a Definitions,
    state: State,
}
/// Whether a runtime definition can appear in a registered deck pool.
pub fn is_deck_definition(definition: &Definition) -> bool {
    !definition.is_token()
        && !matches!(
            definition,
            Definition::CreatureFixture { .. }
                | Definition::GraveyardFixture { .. }
                | Definition::PlaneswalkerBackFace { .. }
                | Definition::CreatureBackFace { .. }
                | Definition::SplitSpellHalf { .. }
        )
}

impl<'a> Match<'a> {
    pub fn new(
        setup: Setup,
        catalog: &Catalog,
        definitions: &'a Definitions,
    ) -> Result<Self, String> {
        for deck in &setup.decks {
            deck.validate_for_play(catalog).map_err(|e| e.to_string())?;
        }
        Self::initialize(setup, definitions)
    }
    /// Explicit fixture path. Does not establish Legacy legality or certification.
    pub fn development(setup: Setup, definitions: &'a Definitions) -> Result<Self, String> {
        for deck in &setup.decks {
            let mut names = BTreeSet::new();
            names.extend(deck.main.keys());
            names.extend(deck.sideboard.keys());
            for name in names {
                let count = u64::from(deck.main.get(name).copied().unwrap_or(0))
                    + u64::from(deck.sideboard.get(name).copied().unwrap_or(0));
                if count > 4 && !matches!(definitions.get(name), Some(Definition::BasicLand { .. }))
                {
                    return Err(format!(
                        "{name}: development pool exceeds ordinary copy limit"
                    ));
                }
            }
        }
        Self::initialize(setup, definitions)
    }
    fn initialize(setup: Setup, definitions: &'a Definitions) -> Result<Self, String> {
        for deck in &setup.decks {
            if deck
                .sideboarded(deck.main.clone())
                .map_err(|e| e.to_string())?
                != *deck
            {
                return Err("registered partition mismatch".into());
            }
            for name in deck.main.keys().chain(deck.sideboard.keys()) {
                if !definitions.get(name).is_some_and(is_deck_definition) {
                    return Err(format!("{name}: no supported game definition"));
                }
            }
        }
        Ok(Self {
            definitions,
            state: State {
                decks: setup.decks.clone(),
                phase: Phase::ChooseStarter {
                    chooser: setup.first_chooser,
                },
                registered: setup,
                proposed: [None, None],
                wins: [0; 2],
                draws: 0,
                games: 0,
                seen_opponent: Default::default(),
            },
        })
    }
    pub fn phase(&self) -> &Phase {
        &self.state.phase
    }
    /// Privileged inspector, never passed to between-game policies.
    pub fn inspector(&self) -> &State {
        &self.state
    }
    pub fn summary(&self) -> Summary {
        Summary {
            wins: self.state.wins,
            draws: self.state.draws,
            games: self.state.games,
            winner: match self.state.phase {
                Phase::Finished { winner } => Some(winner),
                _ => None,
            },
        }
    }
    pub fn observe(&self, actor: Player) -> View {
        let i = actor.index();
        let own = self.state.proposed[i]
            .as_ref()
            .unwrap_or(&self.state.decks[i]);
        View {
            actor,
            wins: self.state.wins,
            draws: self.state.draws,
            completed_games: self.state.games,
            main_sizes: self
                .state
                .decks
                .each_ref()
                .map(|d| d.main.values().map(|n| u64::from(*n)).sum()),
            sideboard_sizes: self
                .state
                .decks
                .each_ref()
                .map(|d| d.sideboard.values().map(|n| u64::from(*n)).sum()),
            own_main: own.main.clone(),
            own_sideboard: own.sideboard.clone(),
            registered_main: self.state.registered.decks[i].main.clone(),
            registered_sideboard: self.state.registered.decks[i].sideboard.clone(),
            seen_opponent: self.state.seen_opponent[i].clone(),
        }
    }
    pub fn prompt(&self, actor: Player) -> Option<Prompt> {
        match self.state.phase {
            Phase::ChooseStarter { chooser } if actor == chooser => {
                Some(Prompt::ChooseStarter { actor })
            }
            Phase::Sideboarding { .. } if self.state.proposed[actor.index()].is_none() => {
                Some(Prompt::Sideboard { actor })
            }
            _ => None,
        }
    }
    pub fn act(&mut self, actor: Player, action: &Action) -> Result<(), String> {
        let prompt = self
            .prompt(actor)
            .ok_or("no match decision for this actor")?;
        let mut next = self.state.clone();
        match (prompt, action) {
            (Prompt::ChooseStarter { .. }, Action::ChooseStarter { starter }) => {
                next.phase = Phase::Playing {
                    chooser: actor,
                    starter: *starter,
                }
            }
            (Prompt::Sideboard { .. }, Action::Sideboard { main }) => {
                next.proposed[actor.index()] = Some(
                    next.registered.decks[actor.index()]
                        .sideboarded(main.clone())
                        .map_err(|e| e.to_string())?,
                );
                if next.proposed.iter().all(Option::is_some) {
                    let Phase::Sideboarding { chooser } = next.phase else {
                        unreachable!()
                    };
                    next.decks = next.proposed.clone().map(Option::unwrap);
                    next.proposed = [None, None];
                    next.phase = Phase::ChooseStarter { chooser };
                }
            }
            _ => return Err("wrong match decision kind".into()),
        }
        self.state = next;
        Ok(())
    }
    pub fn game_request(&self) -> Result<Option<GameRequest>, String> {
        let Phase::Playing { starter, .. } = self.state.phase else {
            return Ok(None);
        };
        let number = self
            .state
            .games
            .checked_add(1)
            .ok_or("match game counter exhausted")?;
        let mut stream = Sha256::new();
        stream.update(b"Magic_AI match game seed v1\0");
        stream.update(self.state.registered.seed.to_le_bytes());
        stream.update(number.to_le_bytes());
        let seed = u64::from_le_bytes(stream.finalize()[..8].try_into().unwrap());
        let decks = self
            .state
            .decks
            .iter()
            .map(|d| {
                let count = d.main.values().map(|n| u64::from(*n)).sum::<u64>();
                let count = usize::try_from(count).map_err(|_| "deck size capacity")?;
                let mut cards = Vec::new();
                cards.try_reserve_exact(count).map_err(|e| e.to_string())?;
                for (card, count) in &d.main {
                    cards.extend(std::iter::repeat_n(card.clone(), *count as usize));
                }
                Ok(cards)
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Some(GameRequest {
            number,
            seed,
            opening: OpeningSetup {
                starting_player: starter,
                decks: decks.try_into().unwrap(),
                random_outcomes: vec![],
            },
        }))
    }
    pub fn accept_game(&mut self, record: &Recording) -> Result<(), String> {
        let request = self.game_request()?.ok_or("match is not awaiting a game")?;
        crate::seeded::verify(
            &request.opening,
            request.seed,
            usize::MAX,
            record,
            self.definitions,
        )?;
        self.accept_game_inner(record)
    }
    /// Accept a game recording that was just produced and seed-verified against
    /// this match's current `GameRequest` by `GameLog::finish_seeded`.
    pub(crate) fn accept_verified_game(&mut self, record: &Recording) -> Result<(), String> {
        let _ = self.game_request()?.ok_or("match is not awaiting a game")?;
        self.accept_game_inner(record)
    }
    fn accept_game_inner(&mut self, record: &Recording) -> Result<(), String> {
        let mut next = self.state.clone();
        for checkpoint in &record.checkpoints {
            for actor in [Player::One, Player::Two] {
                for object in &checkpoint.observations[actor.index()].state.public_objects {
                    if object.owner == actor.opponent() {
                        let card = match self.definitions.get(&object.card) {
                            Some(Definition::SplitSpellHalf { card, .. }) => card,
                            _ => &object.card,
                        };
                        next.seen_opponent[actor.index()].insert(card.clone());
                    }
                }
            }
        }
        finish_game(
            &mut next,
            &record
                .checkpoints
                .last()
                .ok_or("empty game recording")?
                .observations[0]
                .progress,
        )?;
        self.state = next;
        Ok(())
    }
}
fn finish_game(state: &mut State, result: &Progress) -> Result<(), String> {
    let Phase::Playing { chooser, .. } = state.phase else {
        return Err("no pending game".into());
    };
    let next_chooser = match result {
        Progress::Winner(winner) => {
            state.wins[winner.index()] += 1;
            winner.opponent()
        }
        Progress::Draw => {
            state.draws = state.draws.checked_add(1).ok_or("draw counter exhausted")?;
            chooser
        }
        _ => return Err("technical stop cannot become a match result".into()),
    };
    state.games = state
        .games
        .checked_add(1)
        .ok_or("match game counter exhausted")?;
    state.phase = if let Some(winner) = [Player::One, Player::Two]
        .into_iter()
        .find(|p| state.wins[p.index()] == 2)
    {
        Phase::Finished { winner }
    } else {
        Phase::Sideboarding {
            chooser: next_chooser,
        }
    };
    Ok(())
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Decision { actor: Player, action: Action },
    Game(Box<Recording>),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchRecording {
    pub schema: u32,
    pub match_source_hash: String,
    pub engine_source_hash: String,
    pub content_hash: String,
    pub config: Config,
    pub events: Vec<Event>,
    pub result: Summary,
}
pub(crate) fn source_hash_str() -> &'static str {
    static HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HASH.get_or_init(|| {
        mtg_replay::hash(&[
            include_str!("matches.rs"),
            include_str!("seeded.rs"),
            include_str!("session.rs"),
            include_str!("recording.rs"),
            include_str!("../../mtg-cards/src/lib.rs"),
            include_str!("../../mtg-policy/src/match_play.rs"),
            include_str!("lib.rs"),
            include_str!("funding.rs"),
            include_str!("../../mtg-policy/src/generalist.rs"),
            include_str!("../../mtg-policy/src/controlled.rs"),
            include_str!("../../mtg-policy/src/decisions.rs"),
            include_str!("../../mtg-policy/src/opening.rs"),
            include_str!("../../mtg-policy/src/rules.rs"),
            include_str!("../../mtg-policy/src/lib.rs"),
        ])
        .expect("string serialization cannot fail")
    })
    .as_str()
}
pub(crate) fn source_hash() -> Result<String, String> {
    Ok(source_hash_str().to_owned())
}
pub(crate) fn game_case(request: GameRequest) -> Case {
    Case {
        schema: 5,
        flow: Flow::Opening,
        name: format!("match-game-{}", request.number),
        source: Source {
            engine: "project".into(),
            revision: "match-v1".into(),
            file: "crates/mtg-runner/src/matches.rs".into(),
            method: "development match game".into(),
            license: "project".into(),
        },
        setup: None,
        opening: Some(request.opening),
        random_outcomes: vec![],
        decisions: vec![],
        assertions: vec![],
    }
}
pub fn play_development(
    config: Config,
    definitions: &Definitions,
) -> Result<MatchRecording, String> {
    play(config, definitions, None)
}

pub(crate) fn play(
    config: Config,
    definitions: &Definitions,
    catalog: Option<&Catalog>,
) -> Result<MatchRecording, String> {
    use crate::session::{Control, Session};
    let controls = [Control::Bot; 2];
    let mut session = match catalog {
        Some(catalog) => Session::new(config, catalog, definitions, controls)?,
        None => Session::development(config, definitions, controls)?,
    };
    while session.recording().is_none() {
        session.advance()?;
    }
    Ok(session
        .into_recording()
        .expect("finished session has a recording"))
}

pub fn verify(record: &MatchRecording, definitions: &Definitions) -> Result<(), String> {
    verify_with_admission_and_observer(record, definitions, None, |_, _| Ok(()))
}

/// Verify a match recording in a single pass while observing the verified
/// `Match` state initially (`None`) and after each applied event (`Some(index)`).
pub fn verify_with_observer(
    record: &MatchRecording,
    definitions: &Definitions,
    on_state: impl FnMut(Option<usize>, &Match<'_>) -> Result<(), String>,
) -> Result<(), String> {
    verify_with_admission_and_observer(record, definitions, None, on_state)
}

pub fn verify_qualified(
    record: &MatchRecording,
    definitions: &Definitions,
    catalog: &Catalog,
) -> Result<(), String> {
    verify_with_admission_and_observer(record, definitions, Some(catalog), |_, _| Ok(()))
}

pub(crate) fn verify_with_admission(
    record: &MatchRecording,
    definitions: &Definitions,
    catalog: Option<&Catalog>,
) -> Result<(), String> {
    verify_with_admission_and_observer(record, definitions, catalog, |_, _| Ok(()))
}

fn verify_with_admission_and_observer(
    record: &MatchRecording,
    definitions: &Definitions,
    catalog: Option<&Catalog>,
    mut on_state: impl FnMut(Option<usize>, &Match<'_>) -> Result<(), String>,
) -> Result<(), String> {
    if record.schema != 1
        || record.match_source_hash != source_hash_str()
        || record.engine_source_hash != rules::engine_source_hash_str()
        || record.content_hash != definitions.content_hash().map_err(|e| e.to_string())?
    {
        return Err("incompatible match recording".into());
    }
    if record.config.max_games == 0
        || record.config.max_decisions == 0
        || record.config.work_per_decision == 0
    {
        return Err("invalid match budgets".into());
    }
    let setup = record.config.setup.clone();
    let mut game_match = match catalog {
        Some(catalog) => Match::new(setup, catalog, definitions)?,
        None => Match::development(setup, definitions)?,
    };
    on_state(None, &game_match)?;
    for (event_index, event) in record.events.iter().enumerate() {
        match event {
            Event::Decision { actor, action } => game_match.act(*actor, action)?,
            Event::Game(game) => {
                if game_match.summary().games >= record.config.max_games
                    || game.case.decisions.len() > record.config.max_decisions
                {
                    return Err("recorded match exceeds deterministic budgets".into());
                }
                game_match.accept_game(game)?;
            }
        }
        on_state(Some(event_index), &game_match)?;
    }
    if game_match.summary() != record.result || record.result.winner.is_none() {
        return Err("match result mismatch or incomplete match".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draws_keep_the_chooser_and_do_not_limit_matches_to_three_games() {
        let defs = mtg_cards::turn_scenario_definitions();
        let deck = Deck::parse("60 Island").unwrap();
        let mut m = Match::development(
            Setup {
                decks: [deck.clone(), deck],
                first_chooser: Player::Two,
                seed: 1,
            },
            &defs,
        )
        .unwrap();
        for (index, result) in [
            Progress::Draw,
            Progress::Winner(Player::One),
            Progress::Draw,
            Progress::Winner(Player::Two),
            Progress::Winner(Player::One),
        ]
        .iter()
        .enumerate()
        {
            let chooser = match m.state.phase {
                Phase::ChooseStarter { chooser } => chooser,
                _ => panic!(),
            };
            m.act(
                chooser,
                &Action::ChooseStarter {
                    starter: chooser.opponent(),
                },
            )
            .unwrap();
            finish_game(&mut m.state, result).unwrap();
            assert_eq!(m.state.games, index as u32 + 1);
            if index < 4 {
                let expected = match result {
                    Progress::Winner(p) => p.opponent(),
                    Progress::Draw => chooser,
                    _ => panic!(),
                };
                assert_eq!(m.state.phase, Phase::Sideboarding { chooser: expected });
                for actor in [Player::One, Player::Two] {
                    m.act(
                        actor,
                        &Action::Sideboard {
                            main: m.observe(actor).own_main,
                        },
                    )
                    .unwrap();
                }
            }
        }
        assert_eq!(
            m.summary(),
            Summary {
                wins: [2, 1],
                draws: 2,
                games: 5,
                winner: Some(Player::One)
            }
        );
    }
    #[test]
    fn sideboard_submissions_are_private_and_invalid_actions_are_atomic() {
        let defs = mtg_cards::turn_scenario_definitions();
        let deck = Deck::parse("60 Island\nSideboard\n1 Ponder").unwrap();
        let mut m = Match::development(
            Setup {
                decks: [deck.clone(), deck],
                first_chooser: Player::One,
                seed: 1,
            },
            &defs,
        )
        .unwrap();
        assert!(Match::new(m.state.registered.clone(), &Catalog::default(), &defs).is_err());
        assert!(
            m.act(
                Player::Two,
                &Action::ChooseStarter {
                    starter: Player::Two
                }
            )
            .is_err()
        );
        assert!(
            m.act(
                Player::One,
                &Action::Sideboard {
                    main: m.observe(Player::One).own_main
                }
            )
            .is_err()
        );
        m.act(
            Player::One,
            &Action::ChooseStarter {
                starter: Player::One,
            },
        )
        .unwrap();
        let before = m.state.clone();
        assert!(finish_game(&mut m.state, &Progress::Active).is_err());
        assert_eq!(before, m.state);
        finish_game(&mut m.state, &Progress::Winner(Player::One)).unwrap();
        let hidden = m.observe(Player::Two);
        let before = m.state.clone();
        assert!(
            m.act(
                Player::One,
                &Action::Sideboard {
                    main: Default::default()
                }
            )
            .is_err()
        );
        assert_eq!(before, m.state);
        let mut main = m.observe(Player::One).registered_main;
        main.insert("Ponder".into(), 1);
        m.act(Player::One, &Action::Sideboard { main }).unwrap();
        assert_eq!(m.observe(Player::Two), hidden);
        let _inspector = serde_json::to_value(m.inspector()).unwrap();
        assert_eq!(m.observe(Player::Two), hidden);
        assert!(
            m.act(
                Player::One,
                &Action::Sideboard {
                    main: m.observe(Player::One).own_main
                }
            )
            .is_err()
        );
        m.act(
            Player::Two,
            &Action::Sideboard {
                main: m.observe(Player::Two).own_main,
            },
        )
        .unwrap();
        assert_eq!(
            m.phase(),
            &Phase::ChooseStarter {
                chooser: Player::Two
            }
        );
        assert_eq!(m.observe(Player::Two).main_sizes, [61, 60]);
        assert_eq!(m.observe(Player::Two).sideboard_sizes, [0, 1]);
        m.act(
            Player::Two,
            &Action::ChooseStarter {
                starter: Player::One,
            },
        )
        .unwrap();
        assert_eq!(
            m.game_request().unwrap().unwrap().opening.decks[0].len(),
            61
        );
    }
}
