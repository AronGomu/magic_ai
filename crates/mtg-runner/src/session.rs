//! Incremental human/bot match hosting. No toolkit, clock, filesystem or network.
//! Call `advance` between human responses; each call performs at most one bot
//! decision or one game transition. Invalid/stale human responses do not mutate
//! the session. Technical failures are latched and never become Magic outcomes.
use crate::{
    matches::{self, Config, Event, Match, MatchRecording, Summary},
    recording::GameLog,
};
use mtg_cards::Catalog;
use mtg_core::{ObjectId, Player, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy, match_play};
use mtg_replay::rules::{self, Decision};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Control {
    Human,
    Bot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Decision { actor: Player, control: Control },
    Transition,
    Finished(Summary),
    Failed(String),
}

/// Owned engine prompts can cross a UI worker channel. No hidden opponent state
/// or random tape is added; staged queries do not enumerate action combinations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Keep the owned prompt API stable as priority gains additional choices.
#[allow(clippy::large_enum_variant)]
pub enum Prompt {
    Replacement(ReplacementPrompt),
    Match(match_play::Prompt),
    Legend(LegendPrompt),
    Opening(OpeningPrompt),
    TriggerTarget(TriggerTargetPrompt),
    Triggers(TriggerPrompt),
    SiegeCast(SiegeCastPrompt),
    Resolution(ResolutionPrompt),
    Turn(TurnPrompt),
    Priority(PriorityPrompt),
    Modal(ModalPrompt),
    ModeCast { mode: usize, cast: CastPrompt },
    TieredCast(TieredCastPrompt),
    SplitCast(SplitCastPrompt),
    DividedDamage(DividedDamagePrompt),
    ClassLevel(ClassLevelPrompt),
    Equip(EquipPrompt),
    Fortify(FortifyPrompt),
    ArtifactActivation(ArtifactActivationPrompt),
    ArtifactReturn(ArtifactReturnPrompt),
    Crew(CrewPrompt),
    SacrificeActivation(SacrificeActivationPrompt),
    ChannelActivation(ChannelActivationPrompt),
    Ninjutsu(NinjutsuPrompt),
    TapActivation(TapAbilityPrompt),
    Activation(ActivationPrompt),
    Mana(ManaPrompt),
    ManaPayment(ManaPaymentPrompt),
    TargetedCast(CastPrompt),
    CreatureCast(CostPrompt),
    SpellCast(CostPrompt),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Query {
    SiegeCast,
    Modal(ObjectId),
    TieredCast(ObjectId),
    SplitCast(ObjectId),
    ModeCast {
        spell: ObjectId,
        mode: usize,
    },
    DividedDamage(ObjectId),
    ClassLevel(ObjectId),
    Equip(ObjectId),
    Fortify(ObjectId),
    ArtifactActivation(ObjectId),
    ArtifactReturn(ObjectId),
    Crew(ObjectId),
    SacrificeActivation(ObjectId),
    ChannelActivation(ObjectId),
    Ninjutsu(ObjectId),
    TapActivation(ObjectId),
    Activation(ObjectId),
    Mana(ObjectId),
    /// Preview a proposed action with an ordered list of staged mana activations.
    /// Submit the exact allocation through Action::PayWithManaAbilities.
    ManaPayment {
        action: Box<Action>,
        abilities: Vec<ManaUse>,
    },
    TargetedCast(ObjectId),
    CreatureCast(ObjectId),
    SpellCast(ObjectId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Response {
    Match(match_play::Action),
    Game(Action),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame {
    pub revision: u64,
    pub status: Status,
    pub match_view: match_play::View,
    pub game: Option<View>,
    /// Only the decision actor receives their prompt.
    pub prompt: Option<Prompt>,
}

struct ActiveGame<'a> {
    game: Game<'a>,
    log: GameLog,
    policy: GeneralistPolicy,
}
pub struct Session<'a> {
    definitions: &'a Definitions,
    config: Config,
    controls: [Control; 2],
    game_match: Match<'a>,
    game: Option<ActiveGame<'a>>,
    events: Vec<Event>,
    recording: Option<MatchRecording>,
    revision: u64,
    failure: Option<String>,
}
impl<'a> Session<'a> {
    /// Production admission remains strict: unqualified decklists are rejected.
    pub fn new(
        config: Config,
        catalog: &Catalog,
        definitions: &'a Definitions,
        controls: [Control; 2],
    ) -> Result<Self, String> {
        let game_match = Match::new(config.setup.clone(), catalog, definitions)?;
        Self::initialize(config, definitions, controls, game_match)
    }
    /// Explicit development-fixture admission, not a certification bypass in UI.
    pub fn development(
        config: Config,
        definitions: &'a Definitions,
        controls: [Control; 2],
    ) -> Result<Self, String> {
        let game_match = Match::development(config.setup.clone(), definitions)?;
        Self::initialize(config, definitions, controls, game_match)
    }
    fn initialize(
        config: Config,
        definitions: &'a Definitions,
        controls: [Control; 2],
        game_match: Match<'a>,
    ) -> Result<Self, String> {
        if config.max_games == 0 || config.max_decisions == 0 || config.work_per_decision == 0 {
            return Err("positive deterministic match budgets required".into());
        }
        for (seat, control) in controls.iter().enumerate() {
            if matches!(control, Control::Bot) {
                validate_sideboard_plan(&config.setup.decks[seat], &config.plans[seat])
                    .map_err(|error| format!("seat {} sideboard plan: {error}", seat + 1))?;
            }
        }
        Ok(Self {
            definitions,
            config,
            controls,
            game_match,
            game: None,
            events: vec![],
            recording: None,
            revision: 0,
            failure: None,
        })
    }
    pub fn status(&self) -> Status {
        if let Some(error) = &self.failure {
            return Status::Failed(error.clone());
        }
        if let Some(recording) = &self.recording {
            return Status::Finished(recording.result.clone());
        }
        let actor = if let Some(game) = &self.game {
            game.game.decision_actor()
        } else {
            [Player::One, Player::Two]
                .into_iter()
                .find(|p| self.game_match.prompt(*p).is_some())
        };
        actor.map_or(Status::Transition, |actor| Status::Decision {
            actor,
            control: self.controls[actor.index()],
        })
    }
    pub fn observe(&self, actor: Player) -> Result<Frame, String> {
        self.observe_for_payment(actor, false)
    }

    /// A live client can include announcements that still need funding.
    /// Both projections keep decision prompts private to their actor.
    pub fn observe_for_payment(&self, actor: Player, staged: bool) -> Result<Frame, String> {
        let status = self.status();
        let prompt = if matches!(status, Status::Decision { actor: p, .. } if p == actor) {
            match &self.game {
                Some(game) => Some(root_prompt(&game.game, actor, staged)?),
                None => self.game_match.prompt(actor).map(Prompt::Match),
            }
        } else {
            None
        };
        Ok(Frame {
            revision: self.revision,
            status,
            match_view: self.game_match.observe(actor),
            game: self.game.as_ref().map(|g| g.game.observe(actor)),
            prompt,
        })
    }
    /// Explicit privileged inspection. It never feeds `choose_decision` or plans.
    pub fn inspect(&self) -> Result<[Frame; 2], String> {
        Ok([self.observe(Player::One)?, self.observe(Player::Two)?])
    }
    pub fn recording(&self) -> Option<&MatchRecording> {
        self.recording.as_ref()
    }
    pub fn into_recording(self) -> Option<MatchRecording> {
        self.recording
    }

    fn require_human(&self, revision: u64, actor: Player) -> Result<(), String> {
        if revision != self.revision {
            return Err("stale session revision; refresh the decision".into());
        }
        if self.status()
            != (Status::Decision {
                actor,
                control: Control::Human,
            })
        {
            return Err("no human decision for this actor".into());
        }
        Ok(())
    }
    /// Selecting a source, mode, target or payment is read-only until submit.
    pub fn query(&self, revision: u64, actor: Player, query: Query) -> Result<Prompt, String> {
        self.query_for_payment(revision, actor, query, false)
    }

    /// Use the same funding policy for a typed cast prompt as for its priority menu.
    pub fn query_for_payment(
        &self,
        revision: u64,
        actor: Player,
        query: Query,
        staged: bool,
    ) -> Result<Prompt, String> {
        self.require_human(revision, actor)?;
        let game = &self.game.as_ref().ok_or("no active game")?.game;
        let cast_error = |error| match error {
            Error::Object if staged => Error::IllegalObject.to_string(),
            error => error.to_string(),
        };
        // Engine methods validate timing, ownership and the chosen source.
        Ok(match query {
            Query::SiegeCast => Prompt::SiegeCast(
                game.siege_cast_prompt(actor)
                    .map_err(|e| e.to_string())?
                    .ok_or("no Siege cast decision")?,
            ),
            Query::Modal(id) => Prompt::Modal(
                game.modal_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::TieredCast(id) => Prompt::TieredCast(
                game.tiered_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::SplitCast(id) => Prompt::SplitCast(
                game.split_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::ModeCast { spell, mode } => Prompt::ModeCast {
                mode,
                cast: game
                    .mode_cast_prompt_for_payment(actor, spell, mode, staged)
                    .map_err(cast_error)?,
            },
            Query::DividedDamage(id) => Prompt::DividedDamage(
                game.divided_damage_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::ClassLevel(id) => Prompt::ClassLevel(
                game.class_level_prompt_for_payment(actor, id, true)
                    .map_err(|e| e.to_string())?,
            ),
            Query::Equip(id) => Prompt::Equip(
                game.equip_prompt_for_payment(actor, id, true)
                    .map_err(|e| e.to_string())?,
            ),
            Query::Fortify(id) => Prompt::Fortify(
                game.fortify_prompt_for_payment(actor, id, true)
                    .map_err(|e| e.to_string())?,
            ),
            Query::SacrificeActivation(id) => Prompt::SacrificeActivation(
                game.sacrifice_activation_prompt_for_payment(actor, id, true)
                    .map_err(|e| e.to_string())?,
            ),
            Query::ChannelActivation(id) => Prompt::ChannelActivation(
                game.channel_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::Ninjutsu(id) => Prompt::Ninjutsu(
                game.ninjutsu_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::TapActivation(id) => Prompt::TapActivation(
                game.tap_ability_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::ArtifactActivation(id) => Prompt::ArtifactActivation(
                game.artifact_activation_prompt(actor, id)
                    .map_err(|error| {
                        match error {
                            Error::Object => Error::IllegalObject,
                            other => other,
                        }
                        .to_string()
                    })?,
            ),
            Query::ArtifactReturn(id) => Prompt::ArtifactReturn(
                game.artifact_return_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::Crew(id) => Prompt::Crew(game.crew_prompt(actor, id).map_err(cast_error)?),
            Query::Activation(id) => Prompt::Activation(
                game.activation_prompt(actor, id)
                    .map_err(|e| e.to_string())?,
            ),
            Query::ManaPayment { action, abilities } => Prompt::ManaPayment(
                game.mana_payment_prompt(actor, &action, &abilities)
                    .map_err(|e| e.to_string())?,
            ),
            Query::Mana(id) => {
                Prompt::Mana(game.mana_prompt(actor, id).map_err(|e| e.to_string())?)
            }
            Query::TargetedCast(id) => Prompt::TargetedCast(
                game.cast_prompt_for_payment(actor, id, staged)
                    .map_err(cast_error)?,
            ),
            Query::CreatureCast(id) => Prompt::CreatureCast(
                game.creature_cast_prompt_for_payment(actor, id, true)
                    .map_err(|e| e.to_string())?,
            ),
            Query::SpellCast(id) => Prompt::SpellCast(
                game.spell_cast_prompt_for_payment(actor, id, true)
                    .map_err(|e| e.to_string())?,
            ),
        })
    }
    pub fn submit(
        &mut self,
        revision: u64,
        actor: Player,
        response: Response,
    ) -> Result<(), String> {
        self.require_human(revision, actor)?;
        let next = self
            .revision
            .checked_add(1)
            .ok_or("session revision exhausted")?;
        match (&mut self.game, response) {
            (Some(game), Response::Game(action)) => {
                if game.log.len() >= self.config.max_decisions {
                    return Err("self-play decision limit exhausted; no game result".into());
                }
                game.game.act(actor, &action).map_err(|e| e.to_string())?;
                game.log.push(Decision { actor, action }, &game.game)?;
            }
            (None, Response::Match(action)) => {
                self.game_match.act(actor, &action)?;
                self.events.push(Event::Decision { actor, action });
            }
            _ => return Err("response does not match the current decision kind".into()),
        }
        self.revision = next;
        Ok(())
    }
    /// One bounded host step. Waits without mutation at a human choice or finish.
    /// Game finalization re-executes the completed game and may be expensive;
    /// native callers should drive this controller on a worker thread.
    pub fn advance(&mut self) -> Result<Status, String> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let result = self.advance_once();
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result.map(|()| self.status())
    }
    fn advance_once(&mut self) -> Result<(), String> {
        if self.recording.is_some() {
            return Ok(());
        }
        if let Some(game) = &self.game
            && game.game.decision_actor().is_some()
            && game.log.len() >= self.config.max_decisions
        {
            return Err(format!(
                "self-play decision limit exhausted after {} decisions; no game result",
                game.log.len()
            ));
        }
        if matches!(
            self.status(),
            Status::Decision {
                control: Control::Human,
                ..
            }
        ) {
            return Ok(());
        }
        let next = self
            .revision
            .checked_add(1)
            .ok_or("session revision exhausted")?;
        if let Some(game) = &mut self.game {
            if game.game.decision_actor().is_some() {
                let index = game.log.len();
                let actor = game.game.decision_actor();
                let decision = crate::policy_step(
                    &mut game.game,
                    &mut game.policy,
                    &mut WorkBudget {
                        remaining: self.config.work_per_decision,
                    },
                )
                .map_err(|e| format!("self-play decision {index}, actor {actor:?}: {e}"))?;
                game.log.push(decision, &game.game)?;
            } else {
                let request = self
                    .game_match
                    .game_request()?
                    .ok_or("match is not awaiting a game")?;
                let record = game.log.finish_seeded(
                    &game.game,
                    self.definitions,
                    &request.opening,
                    request.seed,
                    self.config.max_decisions,
                    self.controls.contains(&Control::Human),
                )?;
                self.game_match.accept_verified_game(&record)?;
                self.events.push(Event::Game(Box::new(record)));
                self.game = None;
            }
        } else if let Some(request) = self.game_match.game_request()? {
            if self.game_match.summary().games >= self.config.max_games {
                return Err("match game limit exhausted; no match result".into());
            }
            let game = Game::start_seeded(self.definitions, &request.opening, request.seed)
                .map_err(|e| e.to_string())?;
            let log = GameLog::new(matches::game_case(request), &game)?;
            self.game = Some(ActiveGame {
                game,
                log,
                policy: GeneralistPolicy::new(self.definitions),
            });
        } else if self.game_match.summary().winner.is_some() {
            self.recording = Some(MatchRecording {
                schema: 1,
                match_source_hash: matches::source_hash()?,
                engine_source_hash: rules::engine_source_hash(),
                content_hash: self
                    .definitions
                    .content_hash()
                    .map_err(|e| e.to_string())?
                    .to_owned(),
                config: self.config.clone(),
                events: std::mem::take(&mut self.events),
                result: self.game_match.summary(),
            });
        } else {
            let Status::Decision {
                actor,
                control: Control::Bot,
            } = self.status()
            else {
                return Err("match has no decision".into());
            };
            let prompt = self.game_match.prompt(actor).ok_or("match has no prompt")?;
            let action = self.config.plans[actor.index()].choose(
                &self.game_match.observe(actor),
                &prompt,
                &mut WorkBudget {
                    remaining: self.config.work_per_decision,
                },
            )?;
            self.game_match.act(actor, &action)?;
            self.events.push(Event::Decision { actor, action });
        }
        self.revision = next;
        Ok(())
    }
}

fn root_prompt(game: &Game<'_>, actor: Player, staged: bool) -> Result<Prompt, String> {
    if let Some(p) = game.replacement_prompt(actor).map_err(|e| e.to_string())? {
        return Ok(Prompt::Replacement(p));
    }
    if let Some(p) = game.legend_prompt(actor).map_err(|e| e.to_string())? {
        return Ok(Prompt::Legend(p));
    }
    if let Some(p) = game.opening_prompt(actor).map_err(|e| e.to_string())? {
        return Ok(Prompt::Opening(p));
    }
    if let Some(p) = game
        .trigger_target_prompt(actor)
        .map_err(|e| e.to_string())?
    {
        return Ok(Prompt::TriggerTarget(p));
    }
    if let Some(p) = game.trigger_prompt(actor).map_err(|e| e.to_string())? {
        return Ok(Prompt::Triggers(p));
    }
    if let Some(p) = game.siege_cast_prompt(actor).map_err(|e| e.to_string())? {
        return Ok(Prompt::SiegeCast(p));
    }
    if let Some(p) = game.resolution_prompt(actor).map_err(|e| e.to_string())? {
        return Ok(Prompt::Resolution(p));
    }
    if let Some(p) = game.turn_prompt(actor).map_err(|e| e.to_string())? {
        return Ok(Prompt::Turn(p));
    }
    Ok(Prompt::Priority(
        game.priority_prompt_for_payment(actor, staged)
            .map_err(|e| e.to_string())?,
    ))
}

#[cfg(test)]
mod m07_funding_tests;
#[cfg(test)]
mod m07_targeted_tests;
#[cfg(test)]
mod siege_tests;

#[cfg(test)]
mod q02_counter_tests;

#[cfg(test)]
mod q02_cutter_tests;

pub(crate) fn validate_sideboard_plan(
    deck: &mtg_cards::Deck,
    plan: &mtg_policy::match_play::Plan,
) -> Result<(), String> {
    for rule in &plan.rules {
        let mut main = deck.main.clone();
        let mut budget = mtg_policy::WorkBudget {
            remaining: u64::MAX,
        };
        rule.apply(&mut main, &deck.sideboard, &mut budget)?;
        deck.sideboarded(main).map_err(|error| error.to_string())?;
    }
    Ok(())
}
