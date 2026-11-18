//! Resumable choices during spell resolution. No player has priority
//! between instructions; SBAs are checked after the entire spell finishes.
use super::*;
use crate::{PublicObject, RandomTape};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellTiming {
    Instant,
    Sorcery,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Instruction {
    /// Fixed source identity; prevention lasts through this turn's cleanup.
    PreventDamageToSourceUntilEndOfTurn,
    RegenerateSource,
    ReplaceDamageUntilEndOfTurn {
        target: Target,
        kind: DamageReplacementKind,
    },
    ContinuousEffect {
        selection: continuous::Selection,
        changes: Vec<layers::Change>,
        duration: continuous::Duration,
    },
    DiscardHand {
        player: Player,
        count: usize,
    },
    SearchLibraryShuffleTop,
    /// Check public cast history on resolution, not when this spell was cast.
    DrawIfOpponentCastColorsThisTurn {
        colors: BTreeSet<Color>,
        count: usize,
    },
    SiegeDefeat {
        battle: ObjectId,
        back_face: String,
    },
    /// A rules change for the resolving controller, including future spells/copies.
    SpellsCantBeCounteredUntilEndOfTurn,
    /// Fixed current objects (CR 611.2c); later entrants are not included.
    GrantTargetingRestrictionUntilEndOfTurn {
        restriction: TargetingRestriction,
        player: bool,
        permanents: bool,
    },
    EachOpponentLosesLife {
        amount: u16,
    },
    AddPlayerCounters {
        player: Player,
        kind: crate::PlayerCounterKind,
        amount: u32,
    },
    Radiation,
    MayReturnSourceFromGraveyard,
    ChooseExiledForFreePlay {
        counter: crate::CounterKind,
    },
    DestroyArtifactsAndEnchantments {
        life_per_destroyed: u16,
    },
    /// Mill as many as possible; an empty library does not cause a failed draw.
    Mill {
        count: usize,
    },
    ExileAllGraveyards,
    Amass {
        subtype: String,
        amount: u16,
        token: String,
    },
    Damage {
        target: Target,
        amount: u16,
    },
    SearchNameAndExile {
        player: Player,
        name: String,
    },
    EnterPermanent,
    RevealHandDiscardNonland {
        player: Player,
    },
    LoseLife {
        amount: u16,
    },
    GainLife {
        amount: u16,
    },
    /// All tokens exist before any entry triggers are detected (CR 603.6a).
    CreateTokens {
        token: String,
        count: u16,
    },
    CopyReplicatedSpell {
        original: Box<Spell>,
        card: String,
        count: u16,
    },
    /// Count on resolution, then damage both players before any SBA/priority.
    DamageEachPlayerForNonbasicLands {
        amount_per_land: u16,
    },
    SetClassLevel {
        level: u8,
    },
    BoostSourceUntilEndOfTurn {
        power: i16,
        toughness: i16,
    },
    CreateToken {
        token: String,
        may_attach_source: bool,
    },
    Conditional {
        condition: Condition,
        satisfied: Vec<Instruction>,
        otherwise: Vec<Instruction>,
    },
    LookAtLibrary {
        player: Player,
        count: usize,
    },
    NextTurnUpkeep {
        instructions: Vec<Instruction>,
    },
    CounterUnlessPay {
        target: ObjectId,
        amount: u16,
    },
    SearchLand {
        types: BTreeSet<BasicLandType>,
    },
    Shuffle,
    Draw {
        count: usize,
    },
    HandToTop {
        count: usize,
    },
    Look {
        count: usize,
        choice: LookChoice,
    },
    MayShuffle,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LookChoice {
    OrderTop,
    Keep { count: usize },
    Surveil,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionChoice {
    DiscardCards {
        cards: Vec<ObjectId>,
    },
    SearchLibrary {
        card: Option<ObjectId>,
    },
    Devour {
        creatures: Vec<ObjectId>,
    },
    ReturnSourceToHand {
        return_card: bool,
    },
    ExilePlayPermission {
        card: ObjectId,
    },
    Amass {
        army: ObjectId,
    },
    /// Any subset, including zero and excluding the original target if desired.
    ExileNamed {
        cards: Vec<ObjectId>,
    },
    NameCard {
        name: String,
    },
    /// None acknowledges a revealed hand only when no nonland can be chosen.
    Discard {
        card: Option<ObjectId>,
    },
    /// None retains the original target even if it is no longer legal.
    CopyTarget {
        target: Option<Target>,
    },
    Attach {
        attach: bool,
    },
    AcknowledgeLook,
    Surveil {
        graveyard: Vec<ObjectId>,
        /// Remaining cards in top-first order.
        top: Vec<ObjectId>,
    },
    PayMana {
        payment: Option<[u16; 6]>,
    },
    TapMana {
        source: ObjectId,
        mana: Mana,
    },
    SearchLand {
        card: Option<ObjectId>,
    },
    Order {
        cards: Vec<ObjectId>,
    },
    Keep {
        hand: Vec<ObjectId>,
        bottom: Vec<ObjectId>,
    },
    Shuffle {
        shuffle: bool,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionPrompt {
    DiscardHand {
        actor: Player,
        cards: Vec<PublicObject>,
        count: usize,
    },
    SearchLibrary {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    Devour(DevourPrompt),
    ReturnSourceToHand {
        actor: Player,
        source: ObjectId,
    },
    ExilePlayPermission {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    Amass {
        actor: Player,
        subtype: String,
        amount: u16,
        armies: Vec<ObjectId>,
    },
    SearchNameAndExile {
        actor: Player,
        player: Player,
        name: String,
        /// All searched cards, including nonmatching cards; caster only.
        cards: Vec<PublicObject>,
        candidates: Vec<ObjectId>,
    },
    /// The immutable Definitions naming catalogue validates the free-text name;
    /// it is not limited to implemented cards or copied into every checkpoint.
    NameCard {
        actor: Player,
        source: ObjectId,
    },
    RevealHandDiscardNonland {
        actor: Player,
        player: Player,
        cards: Vec<PublicObject>,
        candidates: Vec<ObjectId>,
    },
    CopyTarget {
        actor: Player,
        original: Box<Spell>,
        remaining: u16,
        targets: Vec<Target>,
    },
    Attach {
        actor: Player,
        equipment: ObjectId,
        creature: ObjectId,
    },
    LookAtLibrary {
        actor: Player,
        player: Player,
        cards: Vec<PublicObject>,
    },
    Surveil {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    PayMana {
        actor: Player,
        target: ObjectId,
        cost: ManaCost,
        available: [u16; 6],
        mana_sources: Vec<ManaPrompt>,
    },
    SearchLand {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    HandToTop {
        actor: Player,
        candidates: Vec<ObjectId>,
        count: usize,
    },
    OrderTop {
        actor: Player,
        cards: Vec<PublicObject>,
    },
    Keep {
        actor: Player,
        cards: Vec<PublicObject>,
        count: usize,
    },
    Shuffle {
        actor: Player,
    },
}
impl ResolutionPrompt {
    pub fn actor(&self) -> Player {
        match self {
            Self::DiscardHand { actor, .. } | Self::SearchLibrary { actor, .. } => *actor,
            Self::Devour(prompt) => prompt.actor,
            Self::ReturnSourceToHand { actor, .. } => *actor,
            Self::ExilePlayPermission { actor, .. } => *actor,
            Self::Amass { actor, .. } | Self::SearchNameAndExile { actor, .. } => *actor,
            Self::NameCard { actor, .. } => *actor,
            Self::RevealHandDiscardNonland { actor, .. } => *actor,
            Self::CopyTarget { actor, .. } | Self::Attach { actor, .. } => *actor,
            Self::LookAtLibrary { actor, .. }
            | Self::Surveil { actor, .. }
            | Self::PayMana { actor, .. }
            | Self::SearchLand { actor, .. }
            | Self::HandToTop { actor, .. }
            | Self::OrderTop { actor, .. }
            | Self::Keep { actor, .. }
            | Self::Shuffle { actor } => *actor,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolutionView {
    pub object: ObjectId,
    pub controller: Player,
    pub decision_actor: Player,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Pending {
    DiscardHand {
        player: Player,
        count: usize,
    },
    SearchLibrary,
    SiegeCast {
        card: ObjectId,
        back_face: String,
    },
    ReturnSourceToHand {
        source: ObjectId,
    },
    ExilePlayPermission {
        counter: crate::CounterKind,
    },
    Amass {
        subtype: String,
        amount: u16,
        armies: Vec<ObjectId>,
    },
    SearchNameAndExile {
        player: Player,
        name: String,
    },
    NameCard {
        source: ObjectId,
    },
    RevealHandDiscardNonland {
        player: Player,
    },
    CopyTarget {
        original: Box<Spell>,
        card: String,
        remaining: u16,
    },
    Attach {
        equipment: ObjectId,
        creature: ObjectId,
    },
    LookAtLibrary {
        player: Player,
        cards: Vec<ObjectId>,
    },
    PayMana {
        actor: Player,
        target: ObjectId,
        amount: u16,
    },
    SearchLand {
        types: BTreeSet<BasicLandType>,
    },
    HandToTop {
        count: usize,
    },
    Look {
        cards: Vec<ObjectId>,
        choice: LookChoice,
    },
    Shuffle,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Resolution {
    spell: Spell,
    instructions: VecDeque<Instruction>,
    pending: Option<Pending>,
}
impl Resolution {
    pub(super) fn actor(&self) -> Player {
        match &self.pending {
            Some(Pending::DiscardHand { player, .. }) => *player,
            Some(Pending::PayMana { actor, .. }) => *actor,
            _ => self.spell.controller,
        }
    }
    pub fn view(&self) -> ResolutionView {
        ResolutionView {
            object: self.spell.object,
            controller: self.spell.controller,
            decision_actor: self.actor(),
        }
    }
}
impl<'a> Game<'a> {
    pub fn with_turns_and_random(
        defs: &'a Definitions,
        setup: &Setup,
        outcomes: &[u64],
    ) -> Result<Self, Error> {
        let mut game = Self::with_turns(defs, setup)?;
        game.snapshot.game_random = Some(RandomTape::new(outcomes.to_vec()));
        Ok(game)
    }
    pub fn spell_cast_prompt(&self, actor: Player, spell: ObjectId) -> Result<CostPrompt, Error> {
        self.require_priority(actor)?;
        let (cost, _) = spell_definition(self.definitions, &self.snapshot, actor, spell)?;
        let available = self.snapshot.mana[actor.index()];
        let cost = permissions::spell_cost(self.definitions, &self.snapshot, actor, spell, cost)?;
        if !can_pay(&cost, &available) {
            return Err(Error::Payment);
        }
        Ok(CostPrompt {
            actor,
            spell,
            cost: cost.clone(),
            available,
        })
    }
    pub fn resolution_prompt(&self, actor: Player) -> Result<Option<ResolutionPrompt>, Error> {
        if self.snapshot.replacement.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        if let Some(p) = &self.snapshot.devour {
            if actor != p.prompt.actor {
                return Err(Error::Priority);
            }
            return Ok(Some(ResolutionPrompt::Devour(p.prompt.clone())));
        }
        let Some(r) = &self.snapshot.resolving else {
            return Ok(None);
        };
        if r.actor() != actor {
            return Err(Error::Priority);
        }
        let public = |id: &ObjectId| {
            let o = &self.snapshot.state.objects[id];
            PublicObject {
                added_subtypes: o.added_subtypes.clone(),
                counters: o.counters.clone(),
                chosen_name: o.chosen_name.clone(),
                class_level: o.class_level,
                token: o.token,
                spell_copy: o.spell_copy,
                attached_to: o.attached_to,
                id: *id,
                card: o.card.clone(),
                owner: o.owner,
                controller: o.controller,
                zone: o.zone,
                tapped: o.tapped,
            }
        };
        Ok(Some(match r.pending.as_ref().ok_or(Error::Choice)? {
            Pending::SiegeCast { .. } => return Ok(None),
            Pending::ReturnSourceToHand { source } => ResolutionPrompt::ReturnSourceToHand {
                actor,
                source: *source,
            },
            Pending::ExilePlayPermission { counter } => ResolutionPrompt::ExilePlayPermission {
                actor,
                cards: permissions::candidates(&self.snapshot, actor, *counter)
                    .iter()
                    .map(public)
                    .collect(),
            },
            Pending::Amass {
                subtype,
                amount,
                armies,
            } => ResolutionPrompt::Amass {
                actor,
                subtype: subtype.clone(),
                amount: *amount,
                armies: armies.clone(),
            },
            Pending::SearchNameAndExile { player, name } => ResolutionPrompt::SearchNameAndExile {
                actor,
                player: *player,
                name: name.clone(),
                cards: named_search::cards(&self.snapshot, *player)
                    .iter()
                    .map(public)
                    .collect(),
                candidates: named_search::candidates(&self.snapshot, *player, name),
            },
            Pending::NameCard { source } => ResolutionPrompt::NameCard {
                actor,
                source: *source,
            },
            Pending::DiscardHand { count, .. } => ResolutionPrompt::DiscardHand {
                actor,
                count: *count,
                cards: hand(&self.snapshot, actor).iter().map(public).collect(),
            },
            Pending::SearchLibrary => ResolutionPrompt::SearchLibrary {
                actor,
                cards: self.snapshot.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()]
                    .iter()
                    .map(public)
                    .collect(),
            },
            Pending::RevealHandDiscardNonland { player } => {
                ResolutionPrompt::RevealHandDiscardNonland {
                    actor,
                    player: *player,
                    cards: revealed_hand(&self.snapshot),
                    candidates: discard_candidates(self.definitions, &self.snapshot, *player),
                }
            }
            Pending::Attach {
                equipment,
                creature,
            } => ResolutionPrompt::Attach {
                actor,
                equipment: *equipment,
                creature: *creature,
            },
            Pending::LookAtLibrary { player, cards } => ResolutionPrompt::LookAtLibrary {
                actor,
                player: *player,
                cards: cards.iter().map(public).collect(),
            },
            Pending::PayMana { target, amount, .. } => ResolutionPrompt::PayMana {
                actor,
                target: *target,
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0; 6],
                    generic: *amount,
                },
                available: self.snapshot.mana[actor.index()],
                mana_sources: self
                    .snapshot
                    .state
                    .objects
                    .keys()
                    .filter_map(|id| {
                        mana::prompt(self.definitions, &self.snapshot, actor, *id).ok()
                    })
                    .collect(),
            },
            Pending::SearchLand { types } => ResolutionPrompt::SearchLand {
                actor,
                cards: self.snapshot.turn.as_ref().unwrap().libraries[actor.index()]
                    .iter()
                    .filter(|id| {
                        lands::matches_current(self.definitions, &self.snapshot.state, **id, types)
                    })
                    .map(public)
                    .collect(),
            },
            Pending::HandToTop { count } => ResolutionPrompt::HandToTop {
                actor,
                candidates: hand(&self.snapshot, actor),
                count: *count,
            },
            Pending::Look {
                cards,
                choice: LookChoice::OrderTop,
            } => ResolutionPrompt::OrderTop {
                actor,
                cards: cards.iter().map(public).collect(),
            },
            Pending::Look {
                cards,
                choice: LookChoice::Keep { count },
            } => ResolutionPrompt::Keep {
                actor,
                cards: cards.iter().map(public).collect(),
                count: (*count).min(cards.len()),
            },
            Pending::Look {
                cards,
                choice: LookChoice::Surveil,
            } => ResolutionPrompt::Surveil {
                actor,
                cards: cards.iter().map(public).collect(),
            },
            Pending::Shuffle => ResolutionPrompt::Shuffle { actor },
            Pending::CopyTarget {
                original,
                remaining,
                card,
            } => ResolutionPrompt::CopyTarget {
                actor,
                original: original.clone(),
                remaining: *remaining,
                targets: casting::legal_targets(
                    self.definitions,
                    &self.snapshot,
                    &targeting::Source::card(self.definitions, actor, card),
                    replicate::target(original)?.0,
                ),
            },
        }))
    }
}
fn spell_definition<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    id: ObjectId,
) -> Result<(&'a ManaCost, &'a [Instruction]), Error> {
    if s.turn.is_none() {
        return Err(Error::Unsupported(
            "library effects require turn flow".into(),
        ));
    }
    let o = s.state.objects.get(&id).ok_or(Error::Object)?;
    permissions::require_origin(s, actor, id)?;
    match &defs[&o.card] {
        Definition::Spell {
            cost,
            timing,
            instructions,
        } => {
            if *timing == SpellTiming::Sorcery && !turns::sorcery_timing(s, actor) {
                return Err(Error::Timing);
            }
            Ok((cost, instructions))
        }
        Definition::Planeswalker { cost, .. }
        | Definition::NonSiegeBattle { cost, .. }
        | Definition::Siege { cost, .. }
        | Definition::Enchantment { cost, .. }
        | Definition::Class { cost, .. }
        | Definition::Equipment { cost, .. }
        | Definition::Artifact { cost, .. } => {
            if !turns::sorcery_timing(s, actor) && !defs[&o.card].has_flash() {
                return Err(Error::Timing);
            }
            Ok((cost, &[]))
        }
        _ => Err(Error::IllegalObject),
    }
}
pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let (cost, instructions) = spell_definition(defs, s, actor, id)?;
    casting::pay_cost(defs, s, actor, id, cost, None, &CastPayment::Mana(*payment))?;
    let object = casting::move_to_stack(defs, s, actor, id)?;
    s.stack.push(Spell {
        object,
        controller: actor,
        kind: if matches!(
            defs[&s.state.objects[&object].card],
            Definition::Planeswalker { .. }
                | Definition::NonSiegeBattle { .. }
                | Definition::Siege { .. }
                | Definition::Enchantment { .. }
                | Definition::Class { .. }
                | Definition::Equipment { .. }
                | Definition::Artifact { .. }
        ) {
            SpellKind::Permanent
        } else {
            SpellKind::Instructions {
                instructions: instructions.to_vec(),
            }
        },
    });
    triggers::spell_cast(defs, s, actor, object)?;
    s.passes = 0;
    Ok(())
}
pub(super) fn draw_cards(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    count: usize,
) -> Result<(), Error> {
    for _ in 0..count {
        if draws::replace(defs, s, actor)? {
            continue;
        }
        if let Some(id) = s.turn.as_mut().ok_or(Error::Timing)?.libraries[actor.index()].pop_front()
        {
            let o = s.state.objects.get(&id).ok_or(Error::Object)?;
            if o.owner != actor || o.zone != Zone::Library {
                return Err(Error::IllegalObject);
            }
            zones::move_drawn_card(defs, s, id)?;
            draws::card_drawn(defs, s, actor)?;
        } else {
            s.failed_draw[actor.index()] = true;
        }
    }
    Ok(())
}
pub(super) fn begin(
    defs: &Definitions,
    s: &mut Snapshot,
    spell: Spell,
    instructions: Vec<Instruction>,
) -> Result<(), Error> {
    // The dispatcher removes the top entry to start execution. Restore it for
    // the duration of resolution: CR 608.2n removes it only as the final step.
    // Copies placed during resolution go above it and may target this ability.
    s.stack.push(spell.clone());
    s.resolving = Some(Resolution {
        spell,
        instructions: instructions.into(),
        pending: None,
    });
    advance(defs, s)
}
fn hand(s: &Snapshot, actor: Player) -> Vec<ObjectId> {
    s.state
        .objects
        .values()
        .filter(|o| o.owner == actor && o.zone == Zone::Hand)
        .map(|o| o.id)
        .collect()
}
pub(super) fn revealed_hand(s: &Snapshot) -> Vec<PublicObject> {
    match s.resolving.as_ref().and_then(|r| r.pending.as_ref()) {
        Some(Pending::RevealHandDiscardNonland { player }) => s.state.observe(*player).own_hand,
        _ => vec![],
    }
}
fn discard_candidates(defs: &Definitions, s: &Snapshot, player: Player) -> Vec<ObjectId> {
    hand(s, player)
        .into_iter()
        .filter(|id| !continuous::types(defs, &s.state, *id).contains(&CardType::Land))
        .collect()
}
fn advance(defs: &Definitions, s: &mut Snapshot) -> Result<(), Error> {
    loop {
        continuous::refresh(defs, s)?;
        let actor = s.resolving.as_ref().unwrap().spell.controller;
        let pending = match s.resolving.as_mut().unwrap().instructions.pop_front() {
            Some(Instruction::PreventDamageToSourceUntilEndOfTurn) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source().unwrap_or(spell.object);
                s.damage_prevention.push(DamagePrevention {
                    target: Target::Object(source),
                    from_colors: None,
                });
                None
            }
            Some(Instruction::ReplaceDamageUntilEndOfTurn { target, kind }) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                if let Some(effect) = prevention::prepare(defs, s, spell, target, kind) {
                    s.damage_replacements.push(effect);
                }
                None
            }
            Some(Instruction::RegenerateSource) => {
                let spell = s.resolving.as_ref().unwrap().spell.clone();
                let source = spell.kind.source().unwrap_or(spell.object);
                destruction::shield(s, &spell, source);
                None
            }
            Some(Instruction::ContinuousEffect {
                selection,
                changes,
                duration,
            }) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                let source = spell.kind.source().unwrap_or(spell.object);
                continuous::install(defs, s, source, actor, selection, changes, duration)?;
                None
            }

            Some(Instruction::DrawIfOpponentCastColorsThisTurn { colors, count }) => {
                if !s.cast_colors_this_turn[actor.opponent().index()].is_disjoint(&colors) {
                    draw_cards(defs, s, actor, count)?;
                }
                None
            }
            Some(Instruction::SiegeDefeat { battle, back_face }) => {
                siege::exile(defs, s, battle)?.map(|card| Pending::SiegeCast { card, back_face })
            }
            Some(Instruction::DiscardHand { player, count }) => {
                let count = count.min(hand(s, player).len());
                (count > 0).then_some(Pending::DiscardHand { player, count })
            }
            Some(Instruction::SearchLibraryShuffleTop) => {
                if s.turn.as_ref().ok_or(Error::Timing)?.libraries[actor.index()].is_empty() {
                    shuffle_library(s, actor)?;
                    None
                } else {
                    Some(Pending::SearchLibrary)
                }
            }
            Some(Instruction::SpellsCantBeCounteredUntilEndOfTurn) => {
                countering::grant_until_cleanup(s, actor);
                None
            }
            Some(Instruction::AddPlayerCounters {
                player,
                kind,
                amount,
            }) => {
                s.state
                    .add_player_counters(player, kind, amount)
                    .map_err(|_| Error::Capacity)?;
                None
            }
            Some(Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                restriction,
                player,
                permanents,
            }) => {
                targeting::grant(s, actor, restriction, player, permanents);
                None
            }
            Some(Instruction::Radiation) => {
                radiation::resolve(defs, s, actor)?;
                None
            }
            Some(Instruction::MayReturnSourceFromGraveyard) => s
                .resolving
                .as_ref()
                .unwrap()
                .spell
                .kind
                .source()
                .filter(|id| {
                    s.state
                        .objects
                        .get(id)
                        .is_some_and(|o| o.zone == Zone::Graveyard)
                })
                .map(|source| Pending::ReturnSourceToHand { source }),
            Some(Instruction::ChooseExiledForFreePlay { counter }) => {
                s.turn.as_ref().ok_or(Error::Timing)?;
                (!permissions::candidates(s, actor, counter).is_empty())
                    .then_some(Pending::ExilePlayPermission { counter })
            }
            Some(Instruction::Mill { count }) => {
                mills::mill(defs, s, actor, count)?;
                None
            }
            Some(Instruction::ExileAllGraveyards) => {
                let ids: Vec<_> = s
                    .state
                    .objects
                    .values()
                    .filter(|o| o.zone == Zone::Graveyard)
                    .map(|o| o.id)
                    .collect();
                zones::move_batch(defs, s, &ids, Zone::Exile)?;
                None
            }
            Some(Instruction::Damage { target, amount }) => {
                if legal_target(defs, &s.state, target) {
                    let source =
                        prevention::Source::spell(defs, s, &s.resolving.as_ref().unwrap().spell);
                    deal_damage(defs, s, &source, target, u32::from(amount))?;
                }
                None
            }
            Some(Instruction::Amass {
                subtype,
                amount,
                token,
            }) => {
                let armies = amass::prepare(defs, s, actor, &subtype, &token)?;
                if armies.len() == 1 {
                    amass::apply(defs, s, actor, armies[0], &subtype, amount)?;
                    None
                } else {
                    Some(Pending::Amass {
                        subtype,
                        amount,
                        armies,
                    })
                }
            }
            Some(Instruction::SearchNameAndExile { player, name }) => {
                s.turn.as_ref().ok_or(Error::Timing)?;
                Some(Pending::SearchNameAndExile { player, name })
            }
            Some(Instruction::EnterPermanent) => {
                let spell = &s.resolving.as_ref().unwrap().spell;
                if !matches!(spell.kind, SpellKind::Creature | SpellKind::Permanent) {
                    return Err(Error::IllegalObject);
                }
                if defs[&s.state.objects[&spell.object].card].chooses_card_name() {
                    Some(Pending::NameCard {
                        source: spell.object,
                    })
                } else {
                    entries::enter_battlefield(defs, s, spell.object)?;
                    None
                }
            }
            Some(Instruction::RevealHandDiscardNonland { player }) => {
                // A lands-only hand still has to be revealed. Acknowledge it
                // through the same choice interface without allowing a discard.
                (!hand(s, player).is_empty())
                    .then_some(Pending::RevealHandDiscardNonland { player })
            }
            Some(Instruction::LoseLife { amount }) => {
                s.state.life[actor.index()] = s.state.life[actor.index()]
                    .checked_sub(i32::from(amount))
                    .ok_or(Error::Capacity)?;
                None
            }
            Some(Instruction::EachOpponentLosesLife { amount }) => {
                s.state.life[actor.opponent().index()] = s.state.life[actor.opponent().index()]
                    .checked_sub(i32::from(amount))
                    .ok_or(Error::Capacity)?;
                None
            }
            Some(Instruction::CopyReplicatedSpell {
                original,
                card,
                count,
            }) => {
                if count == 0 {
                    None
                } else {
                    let original = s
                        .stack
                        .iter()
                        .find(|item| item.object == original.object)
                        .cloned()
                        .map(Box::new)
                        .unwrap_or(original);
                    replicate::target(&original)?;
                    Some(Pending::CopyTarget {
                        original,
                        card,
                        remaining: count,
                    })
                }
            }
            Some(Instruction::SetClassLevel { level }) => {
                if let Some(source) = s.resolving.as_ref().unwrap().spell.kind.source() {
                    classes::gain(defs, s, source, level)?;
                }
                None
            }
            Some(Instruction::BoostSourceUntilEndOfTurn { power, toughness }) => {
                if let Some(source) = s.resolving.as_ref().unwrap().spell.kind.source()
                    && creature_stats(defs, &s.state, source).is_some()
                {
                    let object = s.state.objects.get_mut(&source).unwrap();
                    object.temporary_stats[0] = object.temporary_stats[0]
                        .checked_add(power)
                        .ok_or(Error::Capacity)?;
                    object.temporary_stats[1] = object.temporary_stats[1]
                        .checked_add(toughness)
                        .ok_or(Error::Capacity)?;
                }
                None
            }
            Some(Instruction::CreateToken {
                token,
                may_attach_source,
            }) => {
                let creature = entries::create_tokens(defs, s, actor, token, 1)?[0];
                s.resolving
                    .as_ref()
                    .unwrap()
                    .spell
                    .kind
                    .source()
                    .filter(|source| {
                        may_attach_source
                            && equipment::can_attach(defs, &s.state, *source, creature)
                    })
                    .map(|equipment| Pending::Attach {
                        equipment,
                        creature,
                    })
            }
            Some(Instruction::Conditional {
                condition,
                satisfied,
                otherwise,
            }) => {
                let branch = if condition.evaluate(defs, &s.state, actor) {
                    satisfied
                } else {
                    otherwise
                };
                for instruction in branch.into_iter().rev() {
                    s.resolving
                        .as_mut()
                        .unwrap()
                        .instructions
                        .push_front(instruction);
                }
                None
            }
            Some(Instruction::LookAtLibrary { player, count }) => {
                let cards: Vec<_> = s.turn.as_ref().ok_or(Error::Timing)?.libraries[player.index()]
                    .iter()
                    .take(count)
                    .copied()
                    .collect();
                (!cards.is_empty()).then_some(Pending::LookAtLibrary { player, cards })
            }
            Some(Instruction::NextTurnUpkeep { instructions }) => {
                let spell = s.resolving.as_ref().unwrap().spell.clone();
                triggers::delay(s, &spell, instructions)?;
                None
            }
            Some(Instruction::CounterUnlessPay { target, amount }) => s
                .stack
                .iter()
                .find(|item| item.object == target && !item.kind.is_ability())
                .map(|item| Pending::PayMana {
                    actor: item.controller,
                    target,
                    amount,
                }),
            Some(Instruction::DamageEachPlayerForNonbasicLands { amount_per_land }) => {
                let mut amounts = [0u32; 2];
                for object in s.state.objects.values() {
                    if object.zone == Zone::Battlefield
                        && continuous::nonbasic(defs, &s.state, object.id)
                    {
                        let amount = &mut amounts[object.controller.index()];
                        *amount = amount
                            .checked_add(u32::from(amount_per_land))
                            .ok_or(Error::Capacity)?;
                    }
                }
                // One instruction: no intermediate choice, trigger stacking or SBA.
                // All recipients share the resolving source and finish before SBAs.
                let source =
                    prevention::Source::spell(defs, s, &s.resolving.as_ref().unwrap().spell);
                let events = [Player::One, Player::Two].map(|player| prevention::Damage {
                    source: &source,
                    target: Target::Player(player),
                    amount: amounts[player.index()],
                });
                deal_damage_batch(defs, s, &events)?;
                None
            }
            Some(Instruction::CreateTokens { token, count }) => {
                entries::create_tokens(defs, s, actor, token, count)?;
                None
            }
            Some(Instruction::GainLife { amount }) => {
                life::gain(defs, s, actor, u32::from(amount))?;
                None
            }
            Some(Instruction::DestroyArtifactsAndEnchantments { life_per_destroyed }) => {
                destruction::artifacts_and_enchantments(defs, s, actor, life_per_destroyed)?;
                None
            }
            Some(Instruction::Draw { count }) => {
                draw_cards(defs, s, actor, count)?;
                None
            }
            Some(Instruction::HandToTop { count }) => {
                let count = count.min(hand(s, actor).len());
                (count > 0).then_some(Pending::HandToTop { count })
            }
            Some(Instruction::Look { count, choice }) => {
                let cards: Vec<_> = s.turn.as_ref().unwrap().libraries[actor.index()]
                    .iter()
                    .take(count)
                    .copied()
                    .collect();
                (!cards.is_empty()).then_some(Pending::Look { cards, choice })
            }
            Some(Instruction::SearchLand { types }) => Some(Pending::SearchLand { types }),
            Some(Instruction::Shuffle) => {
                shuffle_library(s, actor)?;
                None
            }
            Some(Instruction::MayShuffle) => Some(Pending::Shuffle),
            None => {
                let r = s.resolving.take().unwrap();
                s.stack.retain(|item| item.object != r.spell.object);
                if !r.spell.kind.is_ability()
                    && !matches!(r.spell.kind, SpellKind::Creature | SpellKind::Permanent)
                {
                    zones::move_object(defs, s, r.spell.object, Zone::Graveyard)?;
                }
                state_based_actions(defs, s)?;
                s.state.priority = s.active;
                s.passes = 0;
                return Ok(());
            }
        };
        if let Some(pending) = pending {
            s.resolving.as_mut().unwrap().pending = Some(pending);
            return Ok(());
        }
    }
}
fn unique(ids: &[ObjectId]) -> BTreeSet<ObjectId> {
    ids.iter().copied().collect()
}
pub(super) fn choose(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    choice: &ResolutionChoice,
) -> Result<(), Error> {
    if s.progress != Progress::Active {
        return Err(Error::Finished);
    }
    let r = s.resolving.as_ref().ok_or(Error::Timing)?;
    if r.actor() != actor {
        return Err(Error::Priority);
    }
    match (r.pending.as_ref().ok_or(Error::Choice)?, choice) {
        (Pending::DiscardHand { count, .. }, ResolutionChoice::DiscardCards { cards }) => {
            if cards.len() != *count
                || unique(cards).len() != cards.len()
                || !unique(cards).is_subset(&unique(&hand(s, actor)))
            {
                return Err(Error::Choice);
            }
            zones::move_batch(defs, s, cards, Zone::Graveyard)?;
        }
        (Pending::SearchLibrary, ResolutionChoice::SearchLibrary { card }) => {
            let library = &mut s.turn.as_mut().ok_or(Error::Timing)?.libraries[actor.index()];
            let id = card.ok_or(Error::Choice)?;
            let position = library.iter().position(|v| *v == id).ok_or(Error::Choice)?;
            library.remove(position);
            shuffle_library(s, actor)?;
            s.turn.as_mut().unwrap().libraries[actor.index()].push_front(id);
        }
        (
            Pending::ReturnSourceToHand { source },
            ResolutionChoice::ReturnSourceToHand { return_card },
        ) => {
            if !s
                .state
                .objects
                .get(source)
                .is_some_and(|o| o.zone == Zone::Graveyard)
            {
                return Err(Error::IllegalObject);
            }
            if *return_card {
                zones::move_object(defs, s, *source, Zone::Hand)?;
            }
        }
        (
            Pending::ExilePlayPermission { counter },
            ResolutionChoice::ExilePlayPermission { card },
        ) => {
            permissions::grant(s, actor, *counter, *card)?;
        }
        (
            Pending::Amass {
                subtype,
                amount,
                armies,
            },
            ResolutionChoice::Amass { army },
        ) => {
            if !armies.contains(army) {
                return Err(Error::Choice);
            }
            let (subtype, amount) = (subtype.clone(), *amount);
            amass::apply(defs, s, actor, *army, &subtype, amount)?;
        }
        (Pending::SearchNameAndExile { player, name }, ResolutionChoice::ExileNamed { cards }) => {
            let (player, name) = (*player, name.clone());
            named_search::choose(defs, s, player, &name, cards)?;
        }
        (Pending::NameCard { source }, ResolutionChoice::NameCard { name }) => {
            if !defs.can_name_card(name) {
                return Err(Error::Choice);
            }
            entries::enter_named(defs, s, *source, name.clone())?;
        }
        (Pending::RevealHandDiscardNonland { player }, ResolutionChoice::Discard { card }) => {
            let candidates = discard_candidates(defs, s, *player);
            match card {
                Some(id) if candidates.contains(id) => {
                    zones::move_object(defs, s, *id, Zone::Graveyard)?;
                }
                None if candidates.is_empty() => {}
                _ => return Err(Error::Choice),
            }
        }
        (
            Pending::Attach {
                equipment,
                creature,
            },
            ResolutionChoice::Attach { attach },
        ) => {
            if *attach {
                equipment::attach(defs, s, *equipment, *creature);
            }
        }
        (
            Pending::CopyTarget {
                original,
                card,
                remaining,
            },
            ResolutionChoice::CopyTarget { target },
        ) => {
            let (original, card, remaining) = (original.clone(), card.clone(), *remaining);
            replicate::copy(defs, s, actor, &original, &card, *target)?;
            if remaining > 1 {
                s.resolving.as_mut().unwrap().pending = Some(Pending::CopyTarget {
                    original,
                    card,
                    remaining: remaining - 1,
                });
                return Ok(());
            }
        }
        (Pending::LookAtLibrary { .. }, ResolutionChoice::AcknowledgeLook) => {}
        (
            Pending::PayMana { .. } | Pending::SiegeCast { .. },
            ResolutionChoice::TapMana { source, mana },
        ) => {
            mana::activate(defs, s, actor, *source, *mana)?;
            // A mana ability during a requested payment does not grant priority
            // or finish the pending choice (CR 605.3a).
            return Ok(());
        }
        (Pending::PayMana { target, amount, .. }, ResolutionChoice::PayMana { payment }) => {
            if let Some(payment) = payment {
                let cost = ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0; 6],
                    generic: *amount,
                };
                validate_payment(&cost, payment, &s.mana[actor.index()])?;
                for (pool, spent) in s.mana[actor.index()].iter_mut().zip(payment) {
                    *pool -= spent;
                }
            } else {
                counter_target(defs, s, Target::Object(*target), &Effect::Counter)?;
            }
        }
        (Pending::SearchLand { types }, ResolutionChoice::SearchLand { card }) => {
            if let Some(id) = card {
                let object = s.state.objects.get(id).ok_or(Error::Object)?;
                if object.zone != Zone::Library
                    || object.owner != actor
                    || !lands::matches_current(defs, &s.state, object.id, types)
                {
                    return Err(Error::Choice);
                }
                let library = &mut s.turn.as_mut().ok_or(Error::Timing)?.libraries[actor.index()];
                let position = library
                    .iter()
                    .position(|candidate| candidate == id)
                    .ok_or(Error::Choice)?;
                library.remove(position);
                triggers::enter_battlefield(defs, s, *id)?;
            }
        }
        (Pending::HandToTop { count }, ResolutionChoice::Order { cards }) => {
            let selected = unique(cards);
            if cards.len() != *count
                || selected.len() != cards.len()
                || !selected.is_subset(&unique(&hand(s, actor)))
            {
                return Err(Error::Choice);
            }
            let mut moved = vec![];
            for id in cards {
                moved.push(zones::move_object(defs, s, *id, Zone::Library)?)
            }
            for id in moved.into_iter().rev() {
                s.turn.as_mut().unwrap().libraries[actor.index()].push_front(id)
            }
        }
        (
            Pending::Look {
                cards,
                choice: LookChoice::OrderTop,
            },
            ResolutionChoice::Order { cards: ordered },
        ) => {
            if ordered.len() != cards.len() || unique(ordered) != unique(cards) {
                return Err(Error::Choice);
            }
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            for _ in 0..cards.len() {
                library.pop_front();
            }
            for id in ordered.iter().rev() {
                library.push_front(*id)
            }
        }
        (
            Pending::Look {
                cards,
                choice: LookChoice::Keep { count },
            },
            ResolutionChoice::Keep { hand, bottom },
        ) => {
            let all: Vec<_> = hand.iter().chain(bottom).copied().collect();
            if hand.len() != (*count).min(cards.len())
                || all.len() != cards.len()
                || unique(&all) != unique(cards)
            {
                return Err(Error::Choice);
            }
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            for _ in 0..cards.len() {
                library.pop_front();
            }
            let hand: Vec<_> = unique(hand).into_iter().collect();
            zones::move_batch(defs, s, &hand, Zone::Hand)?;
            s.turn.as_mut().unwrap().libraries[actor.index()].extend(bottom);
        }
        (
            Pending::Look {
                cards,
                choice: LookChoice::Surveil,
            },
            ResolutionChoice::Surveil { graveyard, top },
        ) => {
            let all: Vec<_> = graveyard.iter().chain(top).copied().collect();
            if all.len() != cards.len() || unique(&all) != unique(cards) {
                return Err(Error::Choice);
            }
            let library = &mut s.turn.as_mut().unwrap().libraries[actor.index()];
            for _ in 0..cards.len() {
                library.pop_front();
            }
            zones::move_batch(defs, s, graveyard, Zone::Graveyard)?;
            for id in top.iter().rev() {
                s.turn.as_mut().unwrap().libraries[actor.index()].push_front(*id);
            }
        }
        (Pending::Shuffle, ResolutionChoice::Shuffle { shuffle }) => {
            if *shuffle {
                shuffle_library(s, actor)?;
            }
        }
        _ => return Err(Error::Choice),
    }
    s.resolving.as_mut().unwrap().pending = None;
    advance(defs, s)
}

pub(super) fn shuffle_library(s: &mut Snapshot, actor: Player) -> Result<(), Error> {
    let library = &mut s.turn.as_mut().ok_or(Error::Timing)?.libraries[actor.index()];
    let library = library.make_contiguous();
    for i in (1..library.len()).rev() {
        let random = s
            .game_random
            .as_mut()
            .ok_or_else(|| Error::Random("no tape supplied".into()))?;
        let j = random
            .choose((i + 1) as u64)
            .map_err(|e| Error::Random(e.into()))? as usize;
        library.swap(i, j);
    }
    Ok(())
}

#[cfg(test)]
mod revealed_discard_tests {
    use super::*;

    #[test]
    fn discard_then_life_loss_is_atomic_for_either_controller() {
        let defs = Definitions::from([
            (
                "discard".into(),
                Definition::TargetedSpell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Sorcery,
                    effect: Effect::RevealHandDiscardNonland { life_loss: 2 },
                },
            ),
            (
                "nonland".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: vec![],
                },
            ),
        ]);
        for actor in [Player::One, Player::Two] {
            for capacity in [false, true] {
                let mut g = Game::with_turns(
                    &defs,
                    &Setup {
                        active: actor,
                        life: [20, 20],
                        objects: vec![
                            SetupObject {
                                card: "discard".into(),
                                owner: actor,
                                zone: Zone::Hand,
                            },
                            SetupObject {
                                card: "nonland".into(),
                                owner: actor.opponent(),
                                zone: Zone::Hand,
                            },
                        ],
                    },
                )
                .unwrap();
                g.act(
                    actor,
                    &Action::Cast {
                        spell: ObjectId(1),
                        target: Target::Player(actor.opponent()),
                        payment: [0; 6],
                    },
                )
                .unwrap();
                g.act(actor, &Action::Pass).unwrap();
                g.act(actor.opponent(), &Action::Pass).unwrap();
                let pending = g.snapshot.clone();
                if capacity {
                    g.snapshot.state.next_id = u64::MAX;
                } else {
                    g.snapshot.state.life[actor.index()] = i32::MIN;
                }
                let before = g.snapshot.clone();
                let choice = Action::Resolve {
                    choice: ResolutionChoice::Discard {
                        card: Some(ObjectId(2)),
                    },
                };
                assert_eq!(g.act(actor, &choice), Err(Error::Capacity));
                assert_eq!(g.snapshot, before);
                g.snapshot = pending;
                g.act(actor, &choice).unwrap();
                assert_eq!(g.snapshot.state.life[actor.index()], 18);
                assert_eq!(g.snapshot.state.life[actor.opponent().index()], 20);
            }
        }
    }

    #[test]
    fn shared_discard_effect_preserves_ability_source_and_never_moves_it_to_graveyard() {
        let defs = Definitions::from([
            ("source".into(), Definition::BasicLand { mana: Mana::Black }),
            (
                "nonland".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: vec![],
                },
            ),
        ]);
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: Player::One,
                life: [20, 20],
                objects: vec![
                    SetupObject {
                        card: "source".into(),
                        owner: Player::One,
                        zone: Zone::Battlefield,
                    },
                    SetupObject {
                        card: "nonland".into(),
                        owner: Player::Two,
                        zone: Zone::Hand,
                    },
                ],
            },
        )
        .unwrap();
        g.snapshot.stack.push(Spell {
            object: ObjectId(1),
            controller: Player::One,
            kind: SpellKind::TargetedAbility {
                source: ObjectId(1),
                source_card: "source".into(),
                target: Target::Player(Player::Two),
                effect: Effect::RevealHandDiscardNonland { life_loss: 2 },
            },
        });
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        g.act(
            Player::One,
            &Action::Resolve {
                choice: ResolutionChoice::Discard {
                    card: Some(ObjectId(2)),
                },
            },
        )
        .unwrap();
        assert_eq!(
            g.snapshot.state.objects[&ObjectId(1)].zone,
            Zone::Battlefield
        );
        assert_eq!(g.snapshot.state.life, [18, 20]);
    }
}

#[cfg(test)]
mod nonbasic_damage_tests {
    use super::*;
    #[test]
    fn counts_current_controller_and_rolls_back_a_damage_overflow() {
        let defs = Definitions::from([
            (
                "Dual Fixture".into(),
                Definition::TypedLand {
                    types: [BasicLandType::Island, BasicLandType::Mountain].into(),
                },
            ),
            (
                "Damage Fixture".into(),
                Definition::Spell {
                    cost: ManaCost {
                        hybrid: [0; 10],
                        phyrexian: [0; 5],
                        required: [0; 6],
                        generic: 0,
                    },
                    timing: SpellTiming::Instant,
                    instructions: vec![Instruction::DamageEachPlayerForNonbasicLands {
                        amount_per_land: 2,
                    }],
                },
            ),
        ]);
        let input = Setup {
            active: Player::One,
            life: [5, 5],
            objects: vec![
                SetupObject {
                    card: "Damage Fixture".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "Dual Fixture".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Dual Fixture".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
            ],
        };
        let mut g = Game::with_turns(&defs, &input).unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(2))
            .unwrap()
            .controller = Player::Two;
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(3))
            .unwrap()
            .controller = Player::Two;
        g.act(
            Player::One,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.act(Player::Two, &Action::Pass).unwrap();
        assert_eq!(g.observe(Player::One).state.life, [5, 1]);
        // Exercise numeric failure after the first player's damage was applied.
        // The outer action transaction must restore the stack, life and priority.
        let mut g = Game::with_turns(&defs, &input).unwrap();
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(3))
            .unwrap()
            .controller = Player::Two;
        g.act(
            Player::One,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(Player::One, &Action::Pass).unwrap();
        g.snapshot.state.life[1] = i32::MIN;
        let before = g.snapshot.clone();
        assert_eq!(g.act(Player::Two, &Action::Pass), Err(Error::Capacity));
        assert_eq!(g.snapshot, before);
    }
}

/// Separate core prompt until P03 adds the shared host Siege choice contract.
pub(super) fn siege_prompt(defs: &Definitions, s: &Snapshot) -> Option<SiegeCastPrompt> {
    let r = s.resolving.as_ref()?;
    let Pending::SiegeCast { card, back_face } = r.pending.as_ref()? else {
        return None;
    };
    let o = s.state.objects.get(card)?;
    if o.zone != Zone::Exile {
        return None;
    }
    let actor = r.actor();
    let mut probe = s.clone();
    probe.state.objects.get_mut(card)?.card = back_face.clone();
    let cost = named::spell_cost(defs, &probe, *card, &ManaCost::default()).ok()?;
    let mana_sources = s
        .state
        .objects
        .keys()
        .filter_map(|id| mana::prompt(defs, s, actor, *id).ok())
        .collect();
    Some(SiegeCastPrompt {
        actor,
        card: *card,
        front_face: o.card.clone(),
        back_face: back_face.clone(),
        cost,
        available: s.mana[actor.index()],
        mana_sources,
    })
}
pub(super) fn choose_siege(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    cast: bool,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let r = s.resolving.as_ref().ok_or(Error::Choice)?;
    if r.actor() != actor {
        return Err(Error::Priority);
    }
    let Some(Pending::SiegeCast { card, back_face }) = r.pending.as_ref() else {
        return Err(Error::Choice);
    };
    let (card, back_face) = (*card, back_face.clone());
    if cast {
        siege::cast(defs, s, actor, card, &back_face, payment)?;
    } else if *payment != [0; 6] {
        return Err(Error::Payment);
    }
    s.resolving.as_mut().unwrap().pending = None;
    advance(defs, s)
}
