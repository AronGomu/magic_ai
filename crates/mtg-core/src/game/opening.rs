//! CR 103.3–103.8: two-player opening sequence, controlled shuffle outcomes,
//! and London mulligans. Deck legality belongs to the card/import boundary.
use super::*;
use crate::RandomTape;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningSetup {
    /// Already chosen under CR 103.1; match-level chooser selection is separate.
    pub starting_player: Player,
    /// Stable pre-shuffle deck order. No fixture-only definitions are allowed.
    pub decks: [Vec<String>; 2],
    /// Fisher–Yates choices, descending exclusive bounds n, n-1, ..., 2.
    /// Shuffles consume outcomes in starting-player order; never a policy stream.
    pub random_outcomes: Vec<u64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpeningStage {
    Pregame,
    Declare,
    Bottom,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpeningView {
    pub actor: Player,
    pub stage: OpeningStage,
    pub mulligans: [u8; 2],
    pub kept: [bool; 2],
    /// Public declarations for this round: true takes a mulligan, false keeps.
    pub declarations: [Option<bool>; 2],
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpeningPrompt {
    BeginOnBattlefield {
        actor: Player,
        candidates: Vec<ObjectId>,
    },
    Mulligan {
        actor: Player,
        mulligans: u8,
        may_mulligan: bool,
    },
    /// Selected cards go to the bottom in the submitted top-to-bottom order.
    Bottom {
        actor: Player,
        candidates: Vec<ObjectId>,
        count: usize,
    },
}
impl OpeningPrompt {
    pub fn actor(&self) -> Player {
        match self {
            Self::Mulligan { actor, .. }
            | Self::Bottom { actor, .. }
            | Self::BeginOnBattlefield { actor, .. } => *actor,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct OpeningState {
    pub actor: Player,
    stage: OpeningStage,
    mulligans: [u8; 2],
    kept: [bool; 2],
    declarations: [Option<bool>; 2],
    bottom_pending: [bool; 2],
}
impl OpeningState {
    pub fn view(&self) -> OpeningView {
        OpeningView {
            actor: self.actor,
            stage: self.stage,
            mulligans: self.mulligans,
            kept: self.kept,
            declarations: self.declarations,
        }
    }
}
impl<'a> Game<'a> {
    /// Start a two-player rules game, with explicit randomness. This constructor
    /// validates supported definitions and a drawable opening hand; callers must
    /// separately validate constructed-deck legality before offering real play.
    pub fn start(definitions: &'a Definitions, setup: &OpeningSetup) -> Result<Self, Error> {
        Self::start_with_random(
            definitions,
            setup,
            RandomTape::new(setup.random_outcomes.clone()),
        )
    }
    /// Development runner entry point. Seed generation never enters bot observations;
    /// resulting outcomes must be exported into an explicit replay input.
    pub fn start_seeded(
        definitions: &'a Definitions,
        setup: &OpeningSetup,
        seed: u64,
    ) -> Result<Self, Error> {
        if !setup.random_outcomes.is_empty() {
            return Err(Error::Unsupported(
                "seeded opening cannot also supply random outcomes".into(),
            ));
        }
        Self::start_with_random(definitions, setup, RandomTape::seeded(seed))
    }
    /// Replay an explicit-tape opening while verifying every consumed outcome
    /// against `seed` in the same pass. Produces snapshots identical to `start`.
    pub fn start_verifying_seeded(
        definitions: &'a Definitions,
        setup: &OpeningSetup,
        seed: u64,
    ) -> Result<Self, Error> {
        Self::start_with_random(
            definitions,
            setup,
            RandomTape::verifying_seeded(setup.random_outcomes.clone(), seed),
        )
    }
    /// Privileged recording data, never supplied to a policy.
    pub fn recorded_random_outcomes(&self) -> &[u64] {
        self.snapshot
            .game_random
            .as_ref()
            .map_or(&[], RandomTape::outcomes)
    }
    fn start_with_random(
        definitions: &'a Definitions,
        setup: &OpeningSetup,
        random: RandomTape,
    ) -> Result<Self, Error> {
        if setup.decks.iter().any(|d| d.len() < 7) {
            return Err(Error::Unsupported(
                "starting libraries must contain at least seven cards".into(),
            ));
        }
        for name in setup.decks.iter().flatten() {
            if !matches!(
                definitions.get(name),
                Some(
                    Definition::ReplicateSpell { .. }
                        | Definition::DividedCreatureDamage { .. }
                        | Definition::TargetedSpell { .. }
                        | Definition::TargetedSpellWithDiscardOrLife { .. }
                        | Definition::TargetedKickerSpell { .. }
                        | Definition::TargetedStormSpell { .. }
                        | Definition::ModalSpell { .. }
                        | Definition::ModalSpellWithCondition { .. }
                        | Definition::TieredSpell { .. }
                        | Definition::Planeswalker { .. }
                        | Definition::NonSiegeBattle { .. }
                        | Definition::Siege { .. }
                        | Definition::Enchantment { .. }
                        | Definition::Class { .. }
                        | Definition::Equipment { .. }
                        | Definition::Fortification { .. }
                        | Definition::Aura { .. }
                        | Definition::Artifact { .. }
                        | Definition::Vehicle { .. }
                        | Definition::BasicLand { .. }
                        | Definition::ManaLand { .. }
                        | Definition::ArtifactLand { .. }
                        | Definition::TappedManaLand { .. }
                        | Definition::UtilityLand { .. }
                        | Definition::TypedLand { .. }
                        | Definition::CreatureLand { .. }
                        | Definition::TriggeredLand { .. }
                        | Definition::FetchLand { .. }
                        | Definition::BasicFetchLand
                        | Definition::ActivatedLand { .. }
                        | Definition::Instant { .. }
                        | Definition::AlternativeInstant { .. }
                        | Definition::TargetedSpellWithAlternative { .. }
                        | Definition::Spell { .. }
                        | Definition::StormSpell { .. }
                        | Definition::AlternativeSpell { .. }
                        | Definition::VariableSpell { .. }
                        | Definition::SpellWithLifeCostX { .. }
                        | Definition::Creature { .. }
                )
            ) {
                return Err(Error::Unsupported(format!(
                    "{name} has no supported opening/game definition"
                )));
            }
        }
        let objects = setup
            .decks
            .iter()
            .enumerate()
            .flat_map(|(index, deck)| {
                deck.iter().map(move |card| SetupObject {
                    card: card.clone(),
                    owner: if index == 0 { Player::One } else { Player::Two },
                    zone: Zone::Library,
                })
            })
            .collect();
        let mut game = Self::with_turns(
            definitions,
            &Setup {
                active: setup.starting_player,
                life: [20, 20],
                objects,
            },
        )?;
        game.snapshot.game_random = Some(random);
        for actor in order(&game.snapshot) {
            shuffle_and_draw(definitions, &mut game.snapshot, actor)?;
        }
        game.snapshot.opening = Some(OpeningState {
            actor: setup.starting_player,
            stage: OpeningStage::Declare,
            mulligans: [0; 2],
            kept: [false; 2],
            declarations: [None; 2],
            bottom_pending: [false; 2],
        });
        Ok(game)
    }
    pub fn opening_prompt(&self, actor: Player) -> Result<Option<OpeningPrompt>, Error> {
        if self.snapshot.replacement.is_some() || self.snapshot.devour.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        let Some(o) = &self.snapshot.opening else {
            return Ok(None);
        };
        if o.actor != actor {
            return Err(Error::Priority);
        }
        Ok(Some(match o.stage {
            OpeningStage::Pregame => OpeningPrompt::BeginOnBattlefield {
                actor,
                candidates: pregame_candidates(self.definitions, &self.snapshot, actor),
            },
            OpeningStage::Declare => OpeningPrompt::Mulligan {
                actor,
                mulligans: o.mulligans[actor.index()],
                may_mulligan: o.mulligans[actor.index()] < 7,
            },
            OpeningStage::Bottom => OpeningPrompt::Bottom {
                actor,
                candidates: hand(&self.snapshot, actor),
                count: usize::from(o.mulligans[actor.index()]),
            },
        }))
    }
}
fn order(s: &Snapshot) -> [Player; 2] {
    [s.active, s.active.opponent()]
}
fn hand(s: &Snapshot, actor: Player) -> Vec<ObjectId> {
    s.state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Hand && o.owner == actor)
        .map(|o| o.id)
        .collect()
}
fn shuffle_and_draw(defs: &Definitions, s: &mut Snapshot, actor: Player) -> Result<(), Error> {
    // Return the entire current hand; cards bottomed in earlier rounds are
    // already in the library and participate in the new shuffle too.
    for id in hand(s, actor) {
        let new = zones::move_object(defs, s, id, Zone::Library)?;
        s.turn.as_mut().unwrap().libraries[actor.index()].push_back(new);
    }
    let mut ids: Vec<_> = s.turn.as_ref().unwrap().libraries[actor.index()]
        .iter()
        .copied()
        .collect();
    for i in (1..ids.len()).rev() {
        let j = s
            .game_random
            .as_mut()
            .unwrap()
            .choose((i + 1) as u64)
            .map_err(|e| Error::Random(e.into()))? as usize;
        ids.swap(i, j);
    }
    let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
    *library = ids.into();
    for _ in 0..7 {
        let id = s.turn.as_mut().unwrap().libraries[actor.index()]
            .pop_front()
            .ok_or(Error::Choice)?;
        zones::move_drawn_card(defs, s, id)?;
    }
    Ok(())
}
pub(super) fn apply_choice(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    action: &Action,
) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    let opening = s.opening.as_ref().ok_or(Error::Timing)?;
    if actor != opening.actor {
        return Err(Error::Priority);
    }
    match (opening.stage, action) {
        (OpeningStage::Pregame, Action::BeginOnBattlefield { card }) => {
            if let Some(card) = card {
                if !pregame_candidates(defs, s, actor).contains(card) {
                    return Err(Error::Choice);
                }
                entries::enter_battlefield(defs, s, *card)?;
                if !pregame_candidates(defs, s, actor).is_empty() {
                    return Ok(());
                }
            }
            if actor == s.active && !pregame_candidates(defs, s, actor.opponent()).is_empty() {
                s.opening.as_mut().unwrap().actor = actor.opponent();
            } else {
                finish_opening(defs, s)?;
            }
        }
        (OpeningStage::Declare, Action::Mulligan { take }) => {
            if *take && opening.mulligans[actor.index()] >= 7 {
                return Err(Error::Choice);
            }
            let opening = s.opening.as_mut().unwrap();
            opening.declarations[actor.index()] = Some(*take);
            if !take {
                opening.kept[actor.index()] = true;
            }
            if let Some(next) = order(s).into_iter().find(|p| {
                let o = s.opening.as_ref().unwrap();
                !o.kept[p.index()] && o.declarations[p.index()].is_none()
            }) {
                s.opening.as_mut().unwrap().actor = next;
                return Ok(());
            }
            // All declarations precede every redraw. Both shuffles are one atomic
            // game transition, including random tape consumption and fresh IDs.
            for p in order(s) {
                if s.opening.as_ref().unwrap().declarations[p.index()] == Some(true) {
                    shuffle_and_draw(defs, s, p)?;
                    let o = s.opening.as_mut().unwrap();
                    o.mulligans[p.index()] += 1;
                    o.bottom_pending[p.index()] = true;
                }
            }
            next_bottom_or_round(defs, s)?;
        }
        (OpeningStage::Bottom, Action::Bottom { cards }) => {
            let candidates: BTreeSet<_> = hand(s, actor).into_iter().collect();
            let chosen: BTreeSet<_> = cards.iter().copied().collect();
            if chosen.len() != cards.len()
                || cards.len() != usize::from(opening.mulligans[actor.index()])
                || !chosen.is_subset(&candidates)
            {
                return Err(Error::Choice);
            }
            for id in cards {
                let new = zones::move_object(defs, s, *id, Zone::Library)?;
                s.turn.as_mut().unwrap().libraries[actor.index()].push_back(new);
            }
            s.opening.as_mut().unwrap().bottom_pending[actor.index()] = false;
            next_bottom_or_round(defs, s)?;
        }
        _ => return Err(Error::Choice),
    }
    Ok(())
}
fn next_bottom_or_round(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    if let Some(actor) = order(s)
        .into_iter()
        .find(|p| s.opening.as_ref().unwrap().bottom_pending[p.index()])
    {
        let o = s.opening.as_mut().unwrap();
        o.actor = actor;
        o.stage = OpeningStage::Bottom;
        return Ok(());
    }
    if let Some(actor) = order(s)
        .into_iter()
        .find(|p| !s.opening.as_ref().unwrap().kept[p.index()])
    {
        let o = s.opening.as_mut().unwrap();
        o.actor = actor;
        o.stage = OpeningStage::Declare;
        o.declarations = [None; 2];
        return Ok(());
    }
    if let Some(actor) = order(s)
        .into_iter()
        .find(|p| !pregame_candidates(defs, s, *p).is_empty())
    {
        let opening = s.opening.as_mut().unwrap();
        opening.actor = actor;
        opening.stage = OpeningStage::Pregame;
        return Ok(());
    }
    finish_opening(defs, s)
}
fn pregame_candidates(defs: &Definitions, s: &Snapshot, actor: Player) -> Vec<ObjectId> {
    hand(s, actor)
        .into_iter()
        .filter(|id| defs.may_begin_on_battlefield(&s.state.objects[id].card))
        .collect()
}
fn finish_opening(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    s.opening = None;
    s.state.priority = s.active;
    turns::start_upkeep_or_draw(defs, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bottom_order_is_preserved_and_hand_identities_are_invalidated() {
        let definitions: Definitions = (0..20)
            .map(|i| (format!("{i}"), Definition::BasicLand { mana: Mana::Green }))
            .collect();
        let setup = OpeningSetup {
            starting_player: Player::One,
            decks: [
                (0..10).map(|i| i.to_string()).collect(),
                (10..20).map(|i| i.to_string()).collect(),
            ],
            random_outcomes: (0..4).flat_map(|_| (1..10).rev()).collect(),
        };
        let mut game = Game::start(&definitions, &setup).unwrap();
        game.act(Player::One, &Action::Mulligan { take: true })
            .unwrap();
        game.act(Player::Two, &Action::Mulligan { take: false })
            .unwrap();
        let first = hand(&game.snapshot, Player::One)[0];
        game.act(Player::One, &Action::Bottom { cards: vec![first] })
            .unwrap();
        game.act(Player::One, &Action::Mulligan { take: true })
            .unwrap();
        let current = hand(&game.snapshot, Player::One);
        let chosen = vec![current[4], current[1]];
        let expected: Vec<_> = chosen
            .iter()
            .map(|id| game.snapshot.state.objects[id].card.clone())
            .collect();
        game.act(
            Player::One,
            &Action::Bottom {
                cards: chosen.clone(),
            },
        )
        .unwrap();
        assert!(
            chosen
                .iter()
                .all(|id| !game.snapshot.state.objects.contains_key(id))
        );
        let library = &game.snapshot.turn.as_ref().unwrap().libraries[0];
        let tail: Vec<_> = library
            .iter()
            .skip(library.len() - 2)
            .map(|id| game.snapshot.state.objects[id].card.clone())
            .collect();
        assert_eq!(tail, expected);
        assert_eq!(game.snapshot.game_random.as_ref().unwrap().consumed(), 36);
    }
}
