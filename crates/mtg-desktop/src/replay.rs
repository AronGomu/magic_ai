//! Read-only game/match navigation. Loading re-executes before exposing any frame.
//! Privileged inspection is separate from actor observations and policy prompts.
use mtg_core::{Player, game::*};
use mtg_policy::match_play;
use mtg_replay::rules::{self, Checkpoint, Decision, Recording};
use mtg_runner::matches::{self, Event, Match, MatchRecording};
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot read recording: {0}")]
    Parse(#[from] serde_json::Error),
    #[error(
        "unsupported recording: expected rules schema {} or match schema 1",
        rules::SCHEMA_VERSION
    )]
    Unsupported,
    #[error("recording failed deterministic verification: {0}")]
    Verification(String),
    #[error("replay position {requested} is outside 0..{count}")]
    Position { requested: usize, count: usize },
    #[error("unknown game number {0}; game numbers start at one")]
    Game(u32),
}

/// Single-pass parser for either a rules `Recording` or a `MatchRecording`.
/// Avoids scanning multi-megabyte JSON inputs multiple times for header sniffing.
enum ParsedDocument {
    Game(Box<Recording>),
    Match(Box<MatchRecording>),
    Unsupported,
}

impl<'de> Deserialize<'de> for ParsedDocument {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::{self, IgnoredAny, MapAccess, Visitor};
        use std::borrow::Cow;

        const GAME_FIELDS: &[&str] = &[
            "schema",
            "engine_source_hash",
            "content_hash",
            "case",
            "checkpoints",
        ];
        const MATCH_FIELDS: &[&str] = &[
            "schema",
            "match_source_hash",
            "engine_source_hash",
            "content_hash",
            "config",
            "events",
            "result",
        ];

        struct DocumentVisitor;
        impl<'de> Visitor<'de> for DocumentVisitor {
            type Value = ParsedDocument;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a rules or match recording object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut schema: Option<u32> = None;
                let mut match_source_hash: Option<String> = None;
                let mut engine_source_hash: Option<String> = None;
                let mut content_hash: Option<String> = None;
                let mut case: Option<rules::Case> = None;
                let mut checkpoints: Option<Vec<Checkpoint>> = None;
                let mut config: Option<matches::Config> = None;
                let mut events: Option<Vec<Event>> = None;
                let mut result: Option<matches::Summary> = None;
                let mut has_case = false;
                let mut has_events = false;
                let mut unsupported = false;
                let mut unknown_field: Option<String> = None;

                while let Some(key) = map.next_key::<Cow<'de, str>>()? {
                    if unsupported {
                        let _ = map.next_value::<IgnoredAny>()?;
                        continue;
                    }
                    match key.as_ref() {
                        "schema" => {
                            if schema.is_some() {
                                return Err(de::Error::duplicate_field("schema"));
                            }
                            let value: u32 = map.next_value()?;
                            if (value != rules::SCHEMA_VERSION && value != 1)
                                || (value == rules::SCHEMA_VERSION && has_events)
                                || (value == 1 && has_case)
                            {
                                unsupported = true;
                            }
                            schema = Some(value);
                        }
                        "case" => {
                            if has_case {
                                return Err(de::Error::duplicate_field("case"));
                            }
                            has_case = true;
                            if has_events || schema == Some(1) {
                                unsupported = true;
                                let _ = map.next_value::<IgnoredAny>()?;
                            } else {
                                case = Some(map.next_value()?);
                            }
                        }
                        "events" => {
                            if has_events {
                                return Err(de::Error::duplicate_field("events"));
                            }
                            has_events = true;
                            if has_case || schema == Some(rules::SCHEMA_VERSION) {
                                unsupported = true;
                                let _ = map.next_value::<IgnoredAny>()?;
                            } else {
                                events = Some(map.next_value()?);
                            }
                        }
                        "engine_source_hash" => {
                            if engine_source_hash.is_some() {
                                return Err(de::Error::duplicate_field("engine_source_hash"));
                            }
                            engine_source_hash = Some(map.next_value()?);
                        }
                        "content_hash" => {
                            if content_hash.is_some() {
                                return Err(de::Error::duplicate_field("content_hash"));
                            }
                            content_hash = Some(map.next_value()?);
                        }
                        "checkpoints" => {
                            if checkpoints.is_some() {
                                return Err(de::Error::duplicate_field("checkpoints"));
                            }
                            if has_events || schema == Some(1) {
                                unknown_field.get_or_insert_with(|| "checkpoints".into());
                                let _ = map.next_value::<IgnoredAny>()?;
                            } else {
                                checkpoints = Some(map.next_value()?);
                            }
                        }
                        "match_source_hash" => {
                            if match_source_hash.is_some() {
                                return Err(de::Error::duplicate_field("match_source_hash"));
                            }
                            if has_case || schema == Some(rules::SCHEMA_VERSION) {
                                unknown_field.get_or_insert_with(|| "match_source_hash".into());
                                let _ = map.next_value::<IgnoredAny>()?;
                            } else {
                                match_source_hash = Some(map.next_value()?);
                            }
                        }
                        "config" => {
                            if config.is_some() {
                                return Err(de::Error::duplicate_field("config"));
                            }
                            if has_case || schema == Some(rules::SCHEMA_VERSION) {
                                unknown_field.get_or_insert_with(|| "config".into());
                                let _ = map.next_value::<IgnoredAny>()?;
                            } else {
                                config = Some(map.next_value()?);
                            }
                        }
                        "result" => {
                            if result.is_some() {
                                return Err(de::Error::duplicate_field("result"));
                            }
                            if has_case || schema == Some(rules::SCHEMA_VERSION) {
                                unknown_field.get_or_insert_with(|| "result".into());
                                let _ = map.next_value::<IgnoredAny>()?;
                            } else {
                                result = Some(map.next_value()?);
                            }
                        }
                        other => {
                            unknown_field.get_or_insert_with(|| other.to_owned());
                            let _ = map.next_value::<IgnoredAny>()?;
                        }
                    }
                }

                if unsupported {
                    return Ok(ParsedDocument::Unsupported);
                }
                let Some(schema) = schema else {
                    return Err(de::Error::missing_field("schema"));
                };
                match (schema, has_case, has_events) {
                    (rules::SCHEMA_VERSION, true, false) => {
                        if let Some(unknown) = unknown_field {
                            return Err(de::Error::unknown_field(&unknown, GAME_FIELDS));
                        }
                        if match_source_hash.is_some() {
                            return Err(de::Error::unknown_field("match_source_hash", GAME_FIELDS));
                        }
                        if config.is_some() {
                            return Err(de::Error::unknown_field("config", GAME_FIELDS));
                        }
                        if result.is_some() {
                            return Err(de::Error::unknown_field("result", GAME_FIELDS));
                        }
                        Ok(ParsedDocument::Game(Box::new(Recording {
                            schema,
                            engine_source_hash: engine_source_hash
                                .ok_or_else(|| de::Error::missing_field("engine_source_hash"))?,
                            content_hash: content_hash
                                .ok_or_else(|| de::Error::missing_field("content_hash"))?,
                            case: case.ok_or_else(|| de::Error::missing_field("case"))?,
                            checkpoints: checkpoints
                                .ok_or_else(|| de::Error::missing_field("checkpoints"))?,
                        })))
                    }
                    (1, false, true) => {
                        if let Some(unknown) = unknown_field {
                            return Err(de::Error::unknown_field(&unknown, MATCH_FIELDS));
                        }
                        if checkpoints.is_some() {
                            return Err(de::Error::unknown_field("checkpoints", MATCH_FIELDS));
                        }
                        Ok(ParsedDocument::Match(Box::new(MatchRecording {
                            schema,
                            match_source_hash: match_source_hash
                                .ok_or_else(|| de::Error::missing_field("match_source_hash"))?,
                            engine_source_hash: engine_source_hash
                                .ok_or_else(|| de::Error::missing_field("engine_source_hash"))?,
                            content_hash: content_hash
                                .ok_or_else(|| de::Error::missing_field("content_hash"))?,
                            config: config.ok_or_else(|| de::Error::missing_field("config"))?,
                            events: events.ok_or_else(|| de::Error::missing_field("events"))?,
                            result: result.ok_or_else(|| de::Error::missing_field("result"))?,
                        })))
                    }
                    _ => Ok(ParsedDocument::Unsupported),
                }
            }
        }

        deserializer.deserialize_map(DocumentVisitor)
    }
}

fn parse_document_reader<R: std::io::Read>(reader: R) -> Result<ParsedDocument, Error> {
    use std::io::{BufRead, BufReader};
    let mut reader = BufReader::with_capacity(64 * 1024, reader);
    let prefix = reader.fill_buf().map_err(serde_json::Error::io)?;
    if prefix.len() >= 2 && prefix[0] == 0x1f && prefix[1] == 0x8b {
        let gz = BufReader::with_capacity(64 * 1024, flate2::read::GzDecoder::new(reader));
        Ok(serde_json::from_reader(gz)?)
    } else {
        Ok(serde_json::from_reader(reader)?)
    }
}

fn parse_document_slice(input: &[u8]) -> Result<ParsedDocument, Error> {
    if input.len() >= 2 && input[0] == 0x1f && input[1] == 0x8b {
        let gz = std::io::BufReader::with_capacity(64 * 1024, flate2::read::GzDecoder::new(input));
        Ok(serde_json::from_reader(gz)?)
    } else {
        Ok(serde_json::from_slice(input)?)
    }
}

fn finish_development(parsed: ParsedDocument) -> Result<Replay, Error> {
    match parsed {
        ParsedDocument::Game(record) => {
            let definitions = match record.case.flow {
                rules::Flow::DamageBoundary => mtg_cards::damage_scenario_definitions(),
                _ => mtg_cards::turn_scenario_definitions(),
            };
            Replay::game_owned(*record, definitions)
        }
        ParsedDocument::Match(record) => {
            Replay::game_match_owned(*record, mtg_cards::turn_scenario_definitions())
        }
        ParsedDocument::Unsupported => Err(Error::Unsupported),
    }
}

/// Select the same development definition set as the runner's diagnostic CLI.
/// Release deck admission is a separate, stricter path.
pub fn load_development(input: &str) -> Result<Replay, Error> {
    finish_development(serde_json::from_str(input)?)
}

/// Stream a JSON or gzip-compressed JSON recording directly from a reader.
pub fn load_development_reader<R: std::io::Read>(reader: R) -> Result<Replay, Error> {
    finish_development(parse_document_reader(reader)?)
}

/// Parse a JSON or gzip-compressed JSON recording from bytes in a single pass.
pub fn load_development_slice(input: &[u8]) -> Result<Replay, Error> {
    finish_development(parse_document_slice(input)?)
}

/// Open and stream a JSON or gzip-compressed JSON recording file from disk.
pub fn load_development_file(path: &std::path::Path) -> Result<Replay, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    load_development_reader(file).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Position {
    /// Number of already applied match events, before the next event.
    Match { applied_events: usize },
    /// Zero is before the game's first recorded decision.
    Game { number: u32, checkpoint: usize },
}

#[derive(Debug, Clone, Copy, Serialize)]
pub enum GamePrompt<'a> {
    Replacement(&'a ReplacementPrompt),
    Legend(&'a LegendPrompt),
    Opening(&'a OpeningPrompt),
    SiegeCast(&'a SiegeCastPrompt),
    Resolution(&'a ResolutionPrompt),
    TriggerTarget(&'a TriggerTargetPrompt),
    Triggers(&'a TriggerPrompt),
    Turn(&'a TurnPrompt),
    Priority {
        prompt: &'a PriorityPrompt,
        casts: &'a [CastPrompt],
        activations: &'a [ActivationPrompt],
        #[serde(skip_serializing_if = "Option::is_none")]
        sacrifices: Option<&'a [SacrificeActivationPrompt]>,
        #[serde(skip_serializing_if = "Option::is_none")]
        channels: Option<&'a [ChannelActivationPrompt]>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ninjutsu: Option<&'a [NinjutsuPrompt]>,
    },
}
impl GamePrompt<'_> {
    pub fn actor(&self) -> Player {
        match self {
            Self::Replacement(p) => p.actor,
            Self::Legend(p) => p.actor,
            Self::Opening(p) => p.actor(),
            Self::SiegeCast(p) => p.actor,
            Self::Resolution(p) => p.actor(),
            Self::TriggerTarget(p) => p.actor,
            Self::Triggers(p) => p.actor,
            Self::Turn(p) => match p {
                TurnPrompt::Attackers(p) => p.actor,
                TurnPrompt::Blockers(p) => p.actor,
                TurnPrompt::CombatDamage(p) => p.actor,
                TurnPrompt::Discard(p) => p.actor,
            },
            Self::Priority { prompt, .. } => prompt.actor,
        }
    }
}

/// Actor identity is public. Other players' raw actions can contain private
/// bottom/search/sideboard selections, so only the actor receives their payload.
#[derive(Debug, Serialize)]
pub struct DecisionContext<'a, A> {
    pub actor: Player,
    pub action: Option<&'a A>,
}
#[derive(Debug, Serialize)]
pub struct GameFrame<'a> {
    pub observation: &'a View,
    pub decision_actor: Option<Player>,
    pub prompt: Option<GamePrompt<'a>>,
    pub previous_decision: Option<DecisionContext<'a, Action>>,
    pub next_decision: Option<DecisionContext<'a, Action>>,
    pub match_score: Option<&'a matches::Summary>,
}
#[derive(Debug, Serialize)]
pub struct MatchFrame<'a> {
    pub observation: &'a match_play::View,
    pub phase: &'a matches::Phase,
    pub score: &'a matches::Summary,
    pub prompt: Option<&'a match_play::Prompt>,
    pub previous_decision: Option<DecisionContext<'a, match_play::Action>>,
    pub next_decision: Option<DecisionContext<'a, match_play::Action>>,
}
#[derive(Debug, Serialize)]
pub enum Content<'a> {
    Game(GameFrame<'a>),
    Match(MatchFrame<'a>),
}
#[derive(Debug, Serialize)]
pub struct Frame<'a> {
    pub cursor: usize,
    pub frame_count: usize,
    pub position: Position,
    pub perspective: Player,
    /// End of the recording is not a rules draw or necessarily a finished game.
    pub at_end: bool,
    pub content: Content<'a>,
}
#[derive(Debug, Serialize)]
pub enum Inspection<'a> {
    Game {
        checkpoint: &'a Checkpoint,
        previous_decision: Option<&'a Decision>,
        next_decision: Option<&'a Decision>,
    },
    Match {
        state: &'a matches::State,
        previous_decision: Option<(Player, &'a match_play::Action)>,
        next_decision: Option<(Player, &'a match_play::Action)>,
    },
}

#[derive(Serialize, Deserialize)]
struct MatchFrameState {
    observations: [match_play::View; 2],
    prompts: [Option<match_play::Prompt>; 2],
    state: matches::State,
    phase: matches::Phase,
    score: matches::Summary,
}
impl MatchFrameState {
    fn capture(game_match: &Match<'_>) -> Self {
        Self {
            observations: [
                game_match.observe(Player::One),
                game_match.observe(Player::Two),
            ],
            prompts: [
                game_match.prompt(Player::One),
                game_match.prompt(Player::Two),
            ],
            state: game_match.inspector().clone(),
            phase: game_match.phase().clone(),
            score: game_match.summary(),
        }
    }
}
#[derive(Serialize, Deserialize)]
enum Document {
    Game(Box<Recording>),
    Match(Box<MatchRecording>),
}
#[derive(Serialize, Deserialize)]
struct GameLocation {
    event: usize,
    first_frame: usize,
    checkpoints: usize,
}

/// Owns immutable verified evidence. Seeking, perspective and inspection affect
/// only presentation; no live game or policy is mutated or resumed from a replay.
pub struct Replay {
    definitions: Definitions,
    document: Document,
    timeline: Vec<Position>,
    games: Vec<GameLocation>,
    match_states: Vec<MatchFrameState>,
    cursor: usize,
    perspective: Player,
    inspect: bool,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct ReplayTransfer {
    definitions: Definitions,
    document: Document,
    timeline: Vec<Position>,
    games: Vec<GameLocation>,
    match_states: Vec<MatchFrameState>,
    cursor: usize,
    perspective: Player,
    inspect: bool,
}
impl Replay {
    pub(crate) fn into_transfer(self) -> ReplayTransfer {
        let Self {
            definitions,
            document,
            timeline,
            games,
            match_states,
            cursor,
            perspective,
            inspect,
        } = self;
        ReplayTransfer {
            definitions,
            document,
            timeline,
            games,
            match_states,
            cursor,
            perspective,
            inspect,
        }
    }
    pub fn from_json(input: &str, definitions: &Definitions) -> Result<Self, Error> {
        match serde_json::from_str::<ParsedDocument>(input)? {
            ParsedDocument::Game(record) => Self::game(*record, definitions),
            ParsedDocument::Match(record) => Self::game_match(*record, definitions),
            ParsedDocument::Unsupported => Err(Error::Unsupported),
        }
    }
    /// Parse a JSON or gzip-compressed JSON recording from a reader in a single pass.
    pub fn from_reader<R: std::io::Read>(
        reader: R,
        definitions: &Definitions,
    ) -> Result<Self, Error> {
        match parse_document_reader(reader)? {
            ParsedDocument::Game(record) => Self::game(*record, definitions),
            ParsedDocument::Match(record) => Self::game_match(*record, definitions),
            ParsedDocument::Unsupported => Err(Error::Unsupported),
        }
    }
    pub fn game(record: Recording, definitions: &Definitions) -> Result<Self, Error> {
        Self::game_owned(record, definitions.clone())
    }
    fn game_owned(record: Recording, definitions: Definitions) -> Result<Self, Error> {
        rules::verify(&record, &definitions).map_err(Error::Verification)?;
        let count = record.checkpoints.len();
        Ok(Self {
            definitions,
            document: Document::Game(Box::new(record)),
            timeline: (0..count)
                .map(|checkpoint| Position::Game {
                    number: 1,
                    checkpoint,
                })
                .collect(),
            games: vec![GameLocation {
                event: 0,
                first_frame: 0,
                checkpoints: count,
            }],
            match_states: vec![],
            cursor: 0,
            perspective: Player::One,
            inspect: false,
        })
    }
    pub fn game_match(record: MatchRecording, definitions: &Definitions) -> Result<Self, Error> {
        Self::game_match_owned(record, definitions.clone())
    }
    fn game_match_owned(record: MatchRecording, definitions: Definitions) -> Result<Self, Error> {
        let mut states = Vec::with_capacity(record.events.len() + 1);
        let mut timeline = Vec::with_capacity(record.events.len() + 1);
        let mut games = Vec::new();
        matches::verify_with_observer(&record, &definitions, |event_index, game_match| {
            if let Some(event_index) = event_index {
                if let Event::Game(game) = &record.events[event_index] {
                    games.push(GameLocation {
                        event: event_index,
                        first_frame: timeline.len(),
                        checkpoints: game.checkpoints.len(),
                    });
                    let number =
                        u32::try_from(games.len()).map_err(|_| "too many games".to_string())?;
                    timeline.extend(
                        (0..game.checkpoints.len())
                            .map(|checkpoint| Position::Game { number, checkpoint }),
                    );
                }
                timeline.push(Position::Match {
                    applied_events: event_index + 1,
                });
            } else {
                timeline.push(Position::Match { applied_events: 0 });
            }
            states.push(MatchFrameState::capture(game_match));
            Ok(())
        })
        .map_err(Error::Verification)?;
        Ok(Self {
            definitions,
            document: Document::Match(Box::new(record)),
            timeline,
            games,
            match_states: states,
            cursor: 0,
            perspective: Player::One,
            inspect: false,
        })
    }
    pub fn frame_count(&self) -> usize {
        self.timeline.len()
    }
    /// Immutable definitions whose fingerprint was checked while loading.
    pub fn definitions(&self) -> &Definitions {
        &self.definitions
    }
    pub fn game_count(&self) -> usize {
        self.games.len()
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn seek(&mut self, cursor: usize) -> Result<(), Error> {
        if cursor >= self.frame_count() {
            return Err(Error::Position {
                requested: cursor,
                count: self.frame_count(),
            });
        }
        self.cursor = cursor;
        Ok(())
    }
    pub fn seek_game(&mut self, number: u32, checkpoint: usize) -> Result<(), Error> {
        let index = number.checked_sub(1).ok_or(Error::Game(number))? as usize;
        let game = self.games.get(index).ok_or(Error::Game(number))?;
        if checkpoint >= game.checkpoints {
            return Err(Error::Position {
                requested: checkpoint,
                count: game.checkpoints,
            });
        }
        self.seek(game.first_frame + checkpoint)
    }
    pub fn step_forward(&mut self) -> bool {
        if self.cursor + 1 == self.frame_count() {
            return false;
        }
        self.cursor += 1;
        true
    }
    pub fn step_back(&mut self) -> bool {
        if self.cursor == 0 {
            return false;
        }
        self.cursor -= 1;
        true
    }
    pub fn set_perspective(&mut self, player: Player) {
        self.perspective = player;
    }
    pub fn set_inspection(&mut self, enabled: bool) {
        self.inspect = enabled;
    }

    /// The same recorded actor observation, independent of presentation settings.
    /// A replay observation is historical data, not authorization to make a move.
    pub fn game_observation(&self, actor: Player) -> Option<&View> {
        let Position::Game { number, checkpoint } = self.timeline[self.cursor] else {
            return None;
        };
        Some(&self.game_record(number).checkpoints[checkpoint].observations[actor.index()])
    }
    /// One perspective, one game, and only decisions already applied at the cursor.
    /// No access to inspection or the next recorded choice.
    #[cfg(feature = "gui")]
    pub(crate) fn recent_observations(
        &self,
        limit: usize,
    ) -> impl Iterator<Item = (usize, &View, Option<DecisionContext<'_, Action>>)> {
        let game = match self.timeline[self.cursor] {
            Position::Game { number, checkpoint } => Some((self.game_record(number), checkpoint)),
            Position::Match { .. } => None,
        };
        let viewer = self.perspective;
        game.into_iter().flat_map(move |(game, end)| {
            ((end + 1).saturating_sub(limit)..=end).map(move |i| {
                let previous = i.checked_sub(1).map(|d| {
                    let decision = &game.case.decisions[d];
                    context(decision.actor, &decision.action, viewer)
                });
                (
                    i,
                    &game.checkpoints[i].observations[viewer.index()],
                    previous,
                )
            })
        })
    }

    pub fn match_observation(&self, actor: Player) -> Option<&match_play::View> {
        let Position::Match { applied_events } = self.timeline[self.cursor] else {
            return None;
        };
        Some(&self.match_states[applied_events].observations[actor.index()])
    }
    pub fn frame(&self) -> Frame<'_> {
        let position = self.timeline[self.cursor];
        let perspective = self.perspective;
        let content = match position {
            Position::Game { number, checkpoint } => {
                let record = self.game_record(number);
                let current = &record.checkpoints[checkpoint];
                let prompt = prompt(current);
                Content::Game(GameFrame {
                    observation: &current.observations[perspective.index()],
                    decision_actor: prompt.map(|p| p.actor()),
                    prompt: prompt.filter(|p| p.actor() == perspective),
                    previous_decision: checkpoint
                        .checked_sub(1)
                        .and_then(|i| record.case.decisions.get(i))
                        .map(|d| context(d.actor, &d.action, perspective)),
                    next_decision: record
                        .case
                        .decisions
                        .get(checkpoint)
                        .map(|d| context(d.actor, &d.action, perspective)),
                    match_score: self
                        .match_states
                        .get(self.games[number as usize - 1].event)
                        .map(|s| &s.score),
                })
            }
            Position::Match { applied_events } => {
                let state = &self.match_states[applied_events];
                Content::Match(MatchFrame {
                    observation: &state.observations[perspective.index()],
                    phase: &state.phase,
                    score: &state.score,
                    prompt: state.prompts[perspective.index()].as_ref(),
                    previous_decision: applied_events
                        .checked_sub(1)
                        .and_then(|i| self.match_decision(i))
                        .map(|(p, a)| context(p, a, perspective)),
                    next_decision: self
                        .match_decision(applied_events)
                        .map(|(p, a)| context(p, a, perspective)),
                })
            }
        };
        Frame {
            cursor: self.cursor,
            frame_count: self.frame_count(),
            position,
            perspective,
            at_end: self.cursor + 1 == self.frame_count(),
            content,
        }
    }
    pub fn inspection(&self) -> Option<Inspection<'_>> {
        if !self.inspect {
            return None;
        }
        Some(match self.timeline[self.cursor] {
            Position::Game { number, checkpoint } => {
                let r = self.game_record(number);
                Inspection::Game {
                    checkpoint: &r.checkpoints[checkpoint],
                    previous_decision: checkpoint
                        .checked_sub(1)
                        .and_then(|i| r.case.decisions.get(i)),
                    next_decision: r.case.decisions.get(checkpoint),
                }
            }
            Position::Match { applied_events } => Inspection::Match {
                state: &self.match_states[applied_events].state,
                previous_decision: applied_events
                    .checked_sub(1)
                    .and_then(|i| self.match_decision(i)),
                next_decision: self.match_decision(applied_events),
            },
        })
    }
    fn game_record(&self, number: u32) -> &Recording {
        match &self.document {
            Document::Game(record) => record,
            Document::Match(record) => {
                match &record.events[self.games[number as usize - 1].event] {
                    Event::Game(game) => game,
                    Event::Decision { .. } => {
                        unreachable!("verified timeline contains game locations")
                    }
                }
            }
        }
    }
    fn match_decision(&self, event: usize) -> Option<(Player, &match_play::Action)> {
        let Document::Match(record) = &self.document else {
            return None;
        };
        match record.events.get(event)? {
            Event::Decision { actor, action } => Some((*actor, action)),
            Event::Game(_) => None,
        }
    }
}
fn context<A>(actor: Player, action: &A, perspective: Player) -> DecisionContext<'_, A> {
    DecisionContext {
        actor,
        action: (actor == perspective).then_some(action),
    }
}
fn prompt(c: &Checkpoint) -> Option<GamePrompt<'_>> {
    c.replacement_prompt
        .as_ref()
        .map(GamePrompt::Replacement)
        .or_else(|| c.legend_prompt.as_ref().map(GamePrompt::Legend))
        .or_else(|| c.opening_prompt.as_ref().map(GamePrompt::Opening))
        .or_else(|| c.siege_cast_prompt.as_ref().map(GamePrompt::SiegeCast))
        .or_else(|| c.resolution_prompt.as_ref().map(GamePrompt::Resolution))
        .or_else(|| {
            c.trigger_target_prompt
                .as_ref()
                .map(GamePrompt::TriggerTarget)
        })
        .or_else(|| c.trigger_prompt.as_ref().map(GamePrompt::Triggers))
        .or_else(|| c.turn_prompt.as_ref().map(GamePrompt::Turn))
        .or_else(|| {
            c.priority_prompt
                .as_ref()
                .map(|prompt| GamePrompt::Priority {
                    prompt,
                    casts: &c.cast_prompts,
                    activations: &c.activation_prompts,
                    sacrifices: (!c.sacrifice_activation_prompts.is_empty())
                        .then_some(c.sacrifice_activation_prompts.as_slice()),
                    channels: (!c.channel_activation_prompts.is_empty())
                        .then_some(c.channel_activation_prompts.as_slice()),
                    ninjutsu: (!c.ninjutsu_prompts.is_empty())
                        .then_some(c.ninjutsu_prompts.as_slice()),
                })
        })
}

#[cfg(any(feature = "gui", test))]
impl ReplayTransfer {
    pub(crate) fn into_replay(self) -> Replay {
        let Self {
            definitions,
            document,
            timeline,
            games,
            match_states,
            cursor,
            perspective,
            inspect,
        } = self;
        Replay {
            definitions,
            document,
            timeline,
            games,
            match_states,
            cursor,
            perspective,
            inspect,
        }
    }
}

/// Read-only navigation metadata. No hand, target, card name or proposed list is
/// copied into the index. Every cursor points into the original verified stream.
#[derive(Default)]
pub struct Navigation {
    pub games: Vec<usize>,
    pub turns: Vec<TurnMarker>,
    pub decisions: Vec<DecisionMarker>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TurnMarker {
    pub cursor: usize,
    pub game: u32,
    pub number: u32,
    pub active: Player,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DecisionMarker {
    pub cursor: usize,
    pub game: u32,
    pub actor: Player,
    pub kind: DecisionKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecisionKind {
    Starter,
    Sideboard,
    Opening,
    Turn { number: u32, step: Step },
}

impl Replay {
    /// Build once per successful load. Visiting positions never changes the
    /// active perspective, cursor or inspection permission.
    pub fn navigation(&self) -> Navigation {
        let mut index = Navigation {
            games: self.games.iter().map(|g| g.first_frame).collect(),
            ..Default::default()
        };
        for (cursor, &position) in self.timeline.iter().enumerate() {
            let (game, actor, kind) = match position {
                Position::Match { applied_events } => {
                    let Some((actor, action)) = self.match_decision(applied_events) else {
                        continue;
                    };
                    let game = self.match_states[applied_events]
                        .score
                        .games
                        .saturating_add(1);
                    let kind = match action {
                        match_play::Action::ChooseStarter { .. } => DecisionKind::Starter,
                        match_play::Action::Sideboard { .. } => DecisionKind::Sideboard,
                    };
                    (game, actor, kind)
                }
                Position::Game { number, checkpoint } => {
                    let record = self.game_record(number);
                    let kind =
                        if let Some(turn) = &record.checkpoints[checkpoint].observations[0].turn {
                            if index.turns.last().is_none_or(|t| {
                                (t.game, t.number, t.active) != (number, turn.number, turn.active)
                            }) {
                                index.turns.push(TurnMarker {
                                    cursor,
                                    game: number,
                                    number: turn.number,
                                    active: turn.active,
                                });
                            }
                            DecisionKind::Turn {
                                number: turn.number,
                                step: turn.step,
                            }
                        } else {
                            DecisionKind::Opening
                        };
                    let Some(decision) = record.case.decisions.get(checkpoint) else {
                        continue;
                    };
                    (number, decision.actor, kind)
                }
            };
            index.decisions.push(DecisionMarker {
                cursor,
                game,
                actor,
                kind,
            });
        }
        index
    }

    /// Filtering only consults the current actor's recorded answer. The other
    /// seat's answers stay private even when inspecting the board.
    pub fn visible_pass(&self, cursor: usize) -> bool {
        let Some(&Position::Game { number, checkpoint }) = self.timeline.get(cursor) else {
            return false;
        };
        self.game_record(number)
            .case
            .decisions
            .get(checkpoint)
            .is_some_and(|d| d.actor == self.perspective && matches!(d.action, Action::Pass))
    }
}
