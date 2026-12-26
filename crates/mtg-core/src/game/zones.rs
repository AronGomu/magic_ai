//! Rules-level zone events. Plan simultaneous replacements against the pre-event
//! state, then commit fresh identities. Costs/resolution resume by deterministic
//! action reexecution with a validated choice journal; no policy callback enters
//! the rules engine and no priority is granted during a replacement decision.
use super::*;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ReplacementPlayer {
    Any,
    Opponent,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HandMoveOrigin {
    Battlefield,
    Library,
    Graveyard,
    Exile,
}
impl HandMoveOrigin {
    fn zone(self) -> Zone {
        match self {
            Self::Battlefield => Zone::Battlefield,
            Self::Library => Zone::Library,
            Self::Graveyard => Zone::Graveyard,
            Self::Exile => Zone::Exile,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraveyardReplacement {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counter: Option<crate::CounterKind>,
    pub player: ReplacementPlayer,
    pub include_tokens: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ReplacementId {
    pub source: ObjectId,
    pub ability: usize,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub temporary: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplacementOption {
    pub id: ReplacementId,
    pub source_card: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage: Option<DamageEvent>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplacementPrompt {
    pub actor: Player,
    #[serde(flatten)]
    pub event: ReplacementEvent,
    pub effects: Vec<ReplacementOption>,
    /// The proposed move is a cost, even if a replacement changes its destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<ZoneCost>,
    /// The selected optional effect is awaiting consent from this actor.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub confirm: bool,
}

impl ReplacementPrompt {
    pub fn accepts_confirmation(&self, effect: ReplacementId) -> bool {
        self.confirm && matches!(self.effects.as_slice(), [option] if option.id == effect)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneCost {
    Sacrifice,
    Discard,
    Exile,
    ReturnToHand,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReplacementEvent {
    // Preserve the existing zone prompt wire shape. Never include a hidden card face.
    Zone {
        object: ObjectId,
        from: Zone,
        destination: Zone,
    },
    Damage {
        damage: DamageEvent,
    },
    DamageBatch {
        damage_batch: Vec<DamageEvent>,
    },
    DamageShield {
        damage_shield: DamageShieldAllocation,
    },
    Draw {
        draw: Player,
    },
    Upkeep {
        upkeep: Player,
    },
    TokenCreation {
        token_creation: String,
        count: u16,
    },
    TokenEntry {
        token_entry: String,
        token_index: usize,
    },
    EntryCopy {
        entry_copy: Vec<ObjectId>,
        entry_object: Option<ObjectId>,
        entry_index: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        maximum_mana_value: Option<u32>,
    },
    EntryCreatureType {
        creature_type_entry: usize,
    },
    EntryLife {
        entry_life: u16,
        entry_index: usize,
    },
    Destroy {
        destroy: ObjectId,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageEvent {
    pub source: ObjectId,
    pub target: Target,
    pub amount: u32,
}

/// Allocate exactly `amount` points across the listed simultaneous packets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageShieldAllocation {
    pub amount: u32,
    pub packets: Vec<DamageEvent>,
}

impl DamageShieldAllocation {
    pub fn accepts(&self, amounts: &[u32]) -> bool {
        amounts.len() == self.packets.len()
            && amounts
                .iter()
                .zip(&self.packets)
                .all(|(&amount, packet)| amount <= packet.amount)
            && amounts.iter().map(|&amount| u64::from(amount)).sum::<u64>()
                == u64::from(self.amount)
    }
}

pub(super) fn allocate_damage_shield(
    s: &mut Snapshot,
    actor: Player,
    damage_shield: DamageShieldAllocation,
    option: ReplacementOption,
) -> Result<Vec<u32>, Error> {
    let prompt = ReplacementPrompt {
        actor,
        event: ReplacementEvent::DamageShield { damage_shield },
        effects: vec![option],
        cost: None,
        confirm: false,
    };
    match s.zone_decisions.pop_front() {
        Some(Decision::DamageShield {
            prompt: previous,
            amounts,
        }) if previous == prompt && accepts_allocation(&prompt, &amounts) => Ok(amounts),
        Some(_) => Err(Error::Choice),
        None => Err(Error::ReplacementRequired(Box::new(prompt))),
    }
}

fn accepts_allocation(prompt: &ReplacementPrompt, amounts: &[u32]) -> bool {
    matches!(&prompt.event, ReplacementEvent::DamageShield { damage_shield }
        if damage_shield.accepts(amounts))
}

pub(super) fn choose(
    s: &mut Snapshot,
    actor: Player,
    event: ReplacementEvent,
    effects: Vec<ReplacementOption>,
) -> Result<Option<ReplacementId>, Error> {
    choose_with_cost(s, actor, event, effects, None)
}

fn choose_with_cost(
    s: &mut Snapshot,
    actor: Player,
    event: ReplacementEvent,
    effects: Vec<ReplacementOption>,
    cost: Option<ZoneCost>,
) -> Result<Option<ReplacementId>, Error> {
    match effects.as_slice() {
        [] => return Ok(None),
        [effect] => return Ok(Some(effect.id)),
        _ => {}
    }
    let prompt = ReplacementPrompt {
        actor,
        event,
        effects,
        cost,
        confirm: false,
    };
    match s.zone_decisions.pop_front() {
        Some(Decision::Replacement {
            prompt: previous,
            effect,
        }) if previous == prompt && prompt.effects.iter().any(|e| e.id == effect) => {
            Ok(Some(effect))
        }
        Some(_) => Err(Error::Choice),
        None => Err(Error::ReplacementRequired(Box::new(prompt))),
    }
}

pub(super) fn confirm(
    s: &mut Snapshot,
    actor: Player,
    event: ReplacementEvent,
    option: ReplacementOption,
) -> Result<bool, Error> {
    let prompt = ReplacementPrompt {
        actor,
        event,
        effects: vec![option],
        cost: None,
        confirm: true,
    };
    match s.zone_decisions.pop_front() {
        Some(Decision::OptionalReplacement {
            prompt: previous,
            effect,
            accept,
        }) if previous == prompt && prompt.accepts_confirmation(effect) => Ok(accept),
        Some(_) => Err(Error::Choice),
        None => Err(Error::ReplacementRequired(Box::new(prompt))),
    }
}

pub(super) fn choose_entry_copy(
    s: &mut Snapshot,
    actor: Player,
    event: ReplacementEvent,
    option: ReplacementOption,
) -> Result<Option<ObjectId>, Error> {
    let prompt = ReplacementPrompt {
        actor,
        event,
        effects: vec![option],
        cost: None,
        confirm: false,
    };
    match s.zone_decisions.pop_front() {
        Some(Decision::EntryCopy {
            prompt: previous,
            template,
        }) if previous == prompt && accepts_entry_copy(&prompt, template) => Ok(template),
        Some(_) => Err(Error::Choice),
        None => Err(Error::ReplacementRequired(Box::new(prompt))),
    }
}

fn accepts_entry_copy(prompt: &ReplacementPrompt, template: Option<ObjectId>) -> bool {
    matches!(&prompt.event, ReplacementEvent::EntryCopy { entry_copy, .. }
        if template.is_none_or(|id| entry_copy.contains(&id)))
}

pub(super) fn choose_creature_type(
    s: &mut Snapshot,
    actor: Player,
    entry_index: usize,
    option: ReplacementOption,
) -> Result<String, Error> {
    let prompt = ReplacementPrompt {
        actor,
        event: ReplacementEvent::EntryCreatureType {
            creature_type_entry: entry_index,
        },
        effects: vec![option],
        cost: None,
        confirm: false,
    };
    match s.zone_decisions.pop_front() {
        Some(Decision::CreatureType {
            prompt: previous,
            creature_type,
        }) if previous == prompt && accepts_creature_type(&prompt, &creature_type) => {
            Ok(creature_type)
        }
        Some(_) => Err(Error::Choice),
        None => Err(Error::ReplacementRequired(Box::new(prompt))),
    }
}

fn accepts_creature_type(prompt: &ReplacementPrompt, creature_type: &str) -> bool {
    matches!(prompt.event, ReplacementEvent::EntryCreatureType { .. })
        && CREATURE_TYPES.binary_search(&creature_type).is_ok()
}

/// Static replacement sources are evaluated with current abilities.
pub(super) fn static_replacements<'a>(
    defs: &'a Definitions,
    s: &'a Snapshot,
) -> impl Iterator<Item = (&'a crate::Object, ReplacementId, StaticAbility)> + 'a {
    continuous::battlefield_static_abilities(defs, &s.state).map(|(source, ability, rule)| {
        (
            source,
            ReplacementId {
                source: source.id,
                ability,
                temporary: false,
            },
            rule,
        )
    })
}

pub(super) fn option(
    id: ReplacementId,
    source_card: &str,
    description: impl Into<String>,
) -> ReplacementOption {
    ReplacementOption {
        id,
        source_card: source_card.into(),
        description: Some(description.into()),
        damage: None,
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum Decision {
    // Match consent first because the legacy ordering shape has no `accept` field.
    OptionalReplacement {
        prompt: ReplacementPrompt,
        effect: ReplacementId,
        accept: bool,
    },
    Replacement {
        prompt: ReplacementPrompt,
        effect: ReplacementId,
    },
    DamageShield {
        prompt: ReplacementPrompt,
        amounts: Vec<u32>,
    },
    // Match the required choice field before EntryCopy's optional template.
    CreatureType {
        prompt: ReplacementPrompt,
        creature_type: String,
    },
    EntryCopy {
        prompt: ReplacementPrompt,
        template: Option<ObjectId>,
    },
    Devour {
        prompt: DevourPrompt,
        creatures: Vec<ObjectId>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Pending {
    before: Box<Snapshot>,
    actor: Player,
    action: Box<Action>,
    decisions: Vec<Decision>,
    pub(super) prompt: ReplacementPrompt,
}

impl Game<'_> {
    pub fn replacement_prompt(&self, actor: Player) -> Result<Option<ReplacementPrompt>, Error> {
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        let Some(pending) = &self.snapshot.replacement else {
            return Ok(None);
        };
        if actor != pending.prompt.actor {
            return Err(Error::Priority);
        }
        Ok(Some(pending.prompt.clone()))
    }
}

pub(super) fn act(game: &mut Game<'_>, actor: Player, action: &Action) -> Result<(), Error> {
    let (before, original_actor, original_action, decisions) =
        match (&game.snapshot.replacement, &game.snapshot.devour, action) {
            (Some(p), None, Action::ChooseReplacement { effect }) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                if p.prompt.confirm
                    || matches!(
                        p.prompt.event,
                        ReplacementEvent::DamageShield { .. }
                            | ReplacementEvent::EntryCopy { .. }
                            | ReplacementEvent::EntryCreatureType { .. }
                    )
                    || !p.prompt.effects.iter().any(|e| e.id == *effect)
                {
                    return Err(Error::Choice);
                }
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::Replacement {
                    prompt: p.prompt.clone(),
                    effect: *effect,
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (Some(p), None, Action::ConfirmReplacement { effect, accept }) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                if !p.prompt.accepts_confirmation(*effect) {
                    return Err(Error::Choice);
                }
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::OptionalReplacement {
                    prompt: p.prompt.clone(),
                    effect: *effect,
                    accept: *accept,
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (Some(p), None, Action::AllocateDamageShield { amounts }) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                if !accepts_allocation(&p.prompt, amounts) {
                    return Err(Error::Choice);
                }
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::DamageShield {
                    prompt: p.prompt.clone(),
                    amounts: amounts.clone(),
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (Some(p), None, Action::ChooseEntryCopy { template }) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                if !accepts_entry_copy(&p.prompt, *template) {
                    return Err(Error::Choice);
                }
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::EntryCopy {
                    prompt: p.prompt.clone(),
                    template: *template,
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (Some(p), None, Action::ChooseCreatureType { creature_type }) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                if !accepts_creature_type(&p.prompt, creature_type) {
                    return Err(Error::Choice);
                }
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::CreatureType {
                    prompt: p.prompt.clone(),
                    creature_type: creature_type.clone(),
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (
                None,
                Some(p),
                Action::Resolve {
                    choice: ResolutionChoice::Devour { creatures },
                },
            ) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                devour::validate(&p.prompt, creatures)?;
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::Devour {
                    prompt: p.prompt.clone(),
                    creatures: creatures.clone(),
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (Some(_), _, _) | (_, Some(_), _) => return Err(Error::PendingDecision),
            (
                None,
                None,
                Action::ChooseReplacement { .. }
                | Action::ConfirmReplacement { .. }
                | Action::ChooseEntryCopy { .. }
                | Action::ChooseCreatureType { .. }
                | Action::AllocateDamageShield { .. }
                | Action::Resolve {
                    choice: ResolutionChoice::Devour { .. },
                },
            ) => return Err(Error::Choice),
            (None, None, Action::Pass)
                if game.snapshot.passes == 0
                    && game.require_priority(actor).is_ok()
                    && game.snapshot.is_settled_for_first_pass(game.definitions) =>
            {
                game.snapshot.revealed_cards.clear();
                game.snapshot.named_card = None;
                game.snapshot.passes = 1;
                game.snapshot.state.priority = actor.opponent();
                return Ok(());
            }
            (None, None, _) => (&game.snapshot, actor, action, vec![]),
        };
    let (mut staged, result) = stage_action(
        game.definitions,
        before,
        original_actor,
        original_action,
        VecDeque::from(decisions.clone()),
        false,
    );
    let result = match result {
        Err(Error::FundingReplacementRequired(prompt)) => {
            // Prove every funding branch before asking for a journal choice.
            mana_payment::funding_outcomes(&prompt, &decisions, |path| {
                let (branch, trial) = stage_action(
                    game.definitions,
                    before,
                    original_actor,
                    original_action,
                    path.iter().cloned().collect(),
                    true,
                );
                if !branch.snapshot.zone_decisions.is_empty() {
                    return Err(Error::Choice);
                }
                match trial {
                    Err(Error::FundingPaymentValidated) => Ok(()),
                    Err(Error::ReplacementRequired(_) | Error::DevourRequired(_)) => {
                        Err(mana_payment::unsupported_replacement())
                    }
                    result => result,
                }
            })?;
            // Neither seat observes partial funding or a tentative announcement.
            staged.snapshot = before.clone();
            Err(Error::ReplacementRequired(prompt))
        }
        result => result,
    };
    if !staged.snapshot.zone_decisions.is_empty() {
        return Err(Error::Choice);
    }
    match result {
        Ok(()) => {
            prevention::retain_departed_sources(&mut staged.snapshot);
            staged.snapshot.maybe_mark_settled_pass(game.definitions);
        }
        Err(Error::ReplacementRequired(prompt)) => {
            staged.snapshot.clear_settled_pass();
            staged.snapshot.replacement = Some(Pending {
                before: Box::new(before.clone()),
                actor: original_actor,
                action: Box::new(original_action.clone()),
                decisions,
                prompt: *prompt,
            });
        }
        Err(Error::DevourRequired(prompt)) => {
            staged.snapshot.clear_settled_pass();
            staged.snapshot.devour = Some(devour::Pending {
                before: Box::new(before.clone()),
                actor: original_actor,
                action: Box::new(original_action.clone()),
                decisions,
                prompt: *prompt,
            });
        }
        Err(error) => return Err(error),
    }
    game.snapshot = staged.snapshot;
    Ok(())
}

fn stage_action<'a>(
    definitions: &'a Definitions,
    before: &Snapshot,
    actor: Player,
    action: &Action,
    decisions: VecDeque<Decision>,
    probe_funding: bool,
) -> (Game<'a>, Result<(), Error>) {
    let mut staged = Game {
        definitions,
        snapshot: before.clone(),
    };
    staged.snapshot.zone_decisions = decisions;
    staged.snapshot.revealed_cards.clear();
    staged.snapshot.named_card = None;
    let result = match (probe_funding, action) {
        (true, Action::PayWithManaAbilities { action, abilities }) => {
            mana_payment::commit(&mut staged, actor, action, abilities, true)
        }
        _ => staged.apply(actor, action),
    };
    let result = result
        .and_then(|()| continuous::refresh(definitions, &mut staged.snapshot))
        .and_then(|()| triggers::prepare(definitions, &mut staged.snapshot));
    (staged, result)
}

pub(super) fn move_object(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    destination: Zone,
) -> Result<ObjectId, Error> {
    Ok(move_batch(defs, s, &[id], destination)?[0])
}

pub(super) fn return_to_hand(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
) -> Result<(), Error> {
    // This is a zone change, including for uncounterable spells. A spell/card
    // copy ceases to exist at the next state-based action check.
    move_object(defs, s, id, Zone::Hand)?;
    s.stack.retain(|spell| spell.object != id);
    Ok(())
}

pub(super) fn move_to_library_top(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
) -> Result<(), Error> {
    let fresh = move_object(defs, s, id, Zone::Library)?;
    let object = &s.state.objects[&fresh];
    if object.zone == Zone::Library
        && let Some(turn) = &mut s.turn
    {
        let owner = object.owner;
        turn.libraries[owner.index()].push_front(fresh);
    }
    Ok(())
}

pub(super) fn move_cost(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    cost: ZoneCost,
) -> Result<ObjectId, Error> {
    Ok(move_cost_batch(defs, s, &[id], cost)?[0])
}

pub(super) fn move_cost_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    cost: ZoneCost,
) -> Result<Vec<ObjectId>, Error> {
    let destination = match cost {
        ZoneCost::Sacrifice | ZoneCost::Discard => Zone::Graveyard,
        ZoneCost::Exile => Zone::Exile,
        ZoneCost::ReturnToHand => Zone::Hand,
    };
    plan_and_move(
        defs,
        s,
        ids,
        destination,
        &BTreeSet::new(),
        MovePurpose::Cost(cost),
    )
}

/// All affected objects see the same pre-event battlefield. Decisions are APNAP;
/// identity allocation retains input order so unrelated old trajectories stay exact.
pub(super) fn move_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    destination: Zone,
) -> Result<Vec<ObjectId>, Error> {
    plan_and_move(
        defs,
        s,
        ids,
        destination,
        &BTreeSet::new(),
        MovePurpose::Normal,
    )
}

/// One library effect moving its chosen card to hand and the others to the graveyard.
pub(super) fn move_to_hand_and_graveyard(
    defs: &Definitions,
    s: &mut Snapshot,
    hand: ObjectId,
    graveyard: &[ObjectId],
) -> Result<(), Error> {
    let moves = std::iter::once((hand, Zone::Hand))
        .chain(graveyard.iter().map(|&id| (id, Zone::Graveyard)));
    plan_moves(defs, s, moves, &BTreeSet::new(), MovePurpose::Normal)?;
    Ok(())
}

pub(super) fn exile_graveyard_cards(
    defs: &Definitions,
    s: &mut Snapshot,
    owner: Option<Player>,
) -> Result<(), Error> {
    let ids: Vec<_> = graveyard_cards(s, owner).collect();
    move_batch(defs, s, &ids, Zone::Exile)?;
    Ok(())
}

pub(super) fn graveyard_cards(
    s: &Snapshot,
    owner: Option<Player>,
) -> impl Iterator<Item = ObjectId> {
    s.state
        .objects
        .values()
        .filter(move |o| {
            o.zone == Zone::Graveyard && !o.card_copy && owner.is_none_or(|p| p == o.owner)
        })
        .map(|o| o.id)
}

pub(super) fn move_to_linked_exile(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    link: ExileLink,
) -> Result<(), Error> {
    plan_and_move(
        defs,
        s,
        ids,
        Zone::Exile,
        &BTreeSet::new(),
        MovePurpose::LinkedExile(link),
    )?;
    Ok(())
}

pub(super) fn linked_cards(state: &State, link: ExileLink) -> impl Iterator<Item = &crate::Object> {
    state
        .objects
        .values()
        .filter(move |o| o.zone == Zone::Exile && o.is_card() && o.exiled_with == Some(link))
}

pub(super) fn move_to_graveyard(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    regenerable: &BTreeSet<ObjectId>,
) -> Result<Vec<ObjectId>, Error> {
    plan_and_move(
        defs,
        s,
        ids,
        Zone::Graveyard,
        regenerable,
        MovePurpose::Normal,
    )
}

pub(super) fn apply_state_based_moves(
    defs: &Definitions,
    s: &mut Snapshot,
    dying: &[ObjectId],
    regenerable: &BTreeSet<ObjectId>,
    detach: &[ObjectId],
    cancel_counters: &[(ObjectId, u16)],
) -> Result<(), Error> {
    plan_and_move(
        defs,
        s,
        dying,
        Zone::Graveyard,
        regenerable,
        MovePurpose::StateBased {
            detach,
            cancel_counters,
        },
    )?;
    Ok(())
}

pub(super) fn move_resolved_adventure(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    controller: Player,
) -> Result<(), Error> {
    plan_and_move(
        defs,
        s,
        &[id],
        Zone::Graveyard,
        &BTreeSet::new(),
        MovePurpose::ResolvedAdventure(controller),
    )?;
    Ok(())
}

pub(super) fn move_drawn_card(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
) -> Result<(), Error> {
    plan_and_move(
        defs,
        s,
        &[id],
        Zone::Hand,
        &BTreeSet::new(),
        MovePurpose::Draw,
    )?;
    Ok(())
}

/// Commit a planned entry or its exile diversion. The full batch observes one
/// battlefield refresh before entry triggers are collected.
pub(super) fn move_entry(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    destination: Zone,
) -> Result<ObjectId, Error> {
    let object = s.state.objects.get(&id).ok_or(Error::Object)?;
    let library_owner = (object.zone == Zone::Library).then_some(object.owner);
    let fresh = plan_and_move(
        defs,
        s,
        &[id],
        destination,
        &BTreeSet::new(),
        MovePurpose::Entry,
    )?[0];
    if let Some(owner) = library_owner
        && let Some(turn) = &mut s.turn
    {
        turn.libraries[owner.index()].retain(|card| *card != id);
    }
    Ok(fresh)
}

pub(super) fn is_card_moving_to_exile(object: &crate::Object, destination: Zone) -> bool {
    destination == Zone::Exile && object.zone != Zone::Exile && object.is_card()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MovePurpose<'a> {
    Normal,
    LinkedExile(ExileLink),
    Cost(ZoneCost),
    Draw,
    Entry,
    ResolvedAdventure(Player),
    StateBased {
        detach: &'a [ObjectId],
        cancel_counters: &'a [(ObjectId, u16)],
    },
}

fn stack_replacement(source: ObjectId) -> ReplacementId {
    ReplacementId {
        source,
        ability: 0,
        temporary: true,
    }
}

fn plan_and_move(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    destination: Zone,
    regenerable: &BTreeSet<ObjectId>,
    purpose: MovePurpose<'_>,
) -> Result<Vec<ObjectId>, Error> {
    plan_moves(
        defs,
        s,
        ids.iter().map(|&id| (id, destination)),
        regenerable,
        purpose,
    )
}

fn plan_moves(
    defs: &Definitions,
    s: &mut Snapshot,
    moves: impl IntoIterator<Item = (ObjectId, Zone)>,
    regenerable: &BTreeSet<ObjectId>,
    purpose: MovePurpose<'_>,
) -> Result<Vec<ObjectId>, Error> {
    let mut moves: Vec<_> = moves.into_iter().collect();
    let mut seen = BTreeSet::new();
    for &(id, destination) in &moves {
        if !seen.insert(id) {
            return Err(Error::Choice);
        }
        let object = s.state.objects.get(&id).ok_or(Error::Object)?;
        if (object.zone == destination && destination != Zone::Exile)
            || (object.token && object.zone != Zone::Battlefield)
            || (object.spell_copy && object.zone != Zone::Stack)
            || (object.card_copy && object.zone != Zone::Stack && destination != Zone::Stack)
        {
            return Err(Error::IllegalObject);
        }
    }
    let mut regenerated = BTreeMap::new();
    for (id, destination) in &mut moves {
        if !matches!(*destination, Zone::Stack | Zone::Graveyard | Zone::Hand)
            && s.flashback_spells.contains(id)
        {
            *destination = Zone::Exile;
        }
    }
    let mut counters = vec![None; moves.len()];
    let mut adventured = BTreeMap::new();
    let to_graveyard = moves.iter().any(|(_, zone)| *zone == Zone::Graveyard);
    if to_graveyard || moves.iter().any(|(_, zone)| *zone == Zone::Hand) {
        let mut order: Vec<_> = (0..moves.len()).collect();
        order.sort_by_key(|i| affected(&s.state.objects[&moves[*i].0]) != s.active);
        for index in order {
            let (id, destination) = moves[index];
            // Regeneration replaces destruction, which contains the zone move
            // (CR 616.1g). Decide it before considering graveyard replacement.
            if regenerable.contains(&id)
                && let Some(shield) = destruction::choose_shield(s, id)?
            {
                regenerated.insert(id, shield);
                continue;
            }
            let object = &s.state.objects[&id];
            let actor = affected(object);
            let event = ReplacementEvent::Zone {
                object: object.id,
                from: object.zone,
                destination,
            };
            let mut effects = match destination {
                Zone::Graveyard => graveyard_options(defs, s, object, purpose),
                Zone::Hand if purpose != MovePurpose::Draw =>
                    static_replacements(defs, s)
                        .filter(|(source, _, rule)| matches!(rule,
                            StaticAbility::ExileInsteadOfPuttingInHand { from, player }
                            if from.zone() == object.zone
                                && (*player == ReplacementPlayer::Any || object.owner != source.controller)))
                        .map(|(source, id, _)| option(id, &source.card, "Exile instead of moving to hand"))
                        .collect(),
                _ => continue,
            };
            if s.flashback_spells.contains(&id) {
                effects.push(option(
                    ReplacementId {
                        ability: 1,
                        ..stack_replacement(id)
                    },
                    &object.card,
                    "Exile the spell cast with flashback",
                ));
            }
            let cost = match purpose {
                MovePurpose::Cost(cost) => Some(cost),
                _ => None,
            };
            let Some(chosen) = choose_with_cost(s, actor, event, effects, cost)? else {
                continue;
            };
            if destination == Zone::Graveyard {
                if let MovePurpose::ResolvedAdventure(controller) = purpose
                    && chosen == stack_replacement(id)
                    && s.state.adventure_fronts.contains_key(&id)
                {
                    adventured.insert(id, controller);
                }
                if !chosen.temporary {
                    let source = &s.state.objects[&chosen.source];
                    counters[index] =
                        defs.graveyard_replacements(&source.card)[chosen.ability].counter;
                }
            }
            // The changed destination no longer matches either supported rule.
            moves[index].1 = Zone::Exile;
        }
    }
    let movers: Vec<_> = moves
        .into_iter()
        .zip(counters)
        .filter(|((id, _), _)| !regenerated.contains_key(id))
        .collect();
    s.state
        .next_id
        .checked_add(u64::try_from(movers.len()).map_err(|_| Error::Capacity)?)
        .ok_or(Error::Capacity)?;
    // Leaves-the-battlefield and graveyard-departure triggers see the
    // pre-event state (CR 603.10a), using the actual movers after replacement.
    let (mover_ids, destinations): (Vec<_>, Vec<_>) =
        movers.iter().map(|(movement, _)| *movement).unzip();
    let death_triggers = deaths::collect(defs, s, &mover_ids, &destinations);
    let graveyard_triggers = triggers::graveyard_departures(defs, s, &mover_ids);
    // Capture all simultaneous departures against the same pre-move state.
    let departed = mover_ids
        .iter()
        .filter(|id| s.state.objects[id].zone == Zone::Battlefield)
        .map(|&id| (id, prevention::Source::object(defs, s, id)))
        .collect::<Vec<_>>();
    s.departed_damage_sources.extend(departed);
    let mut moved = Vec::with_capacity(movers.len());
    for &id in regenerated.keys() {
        destruction::regenerate(s, id);
    }
    let consumed: BTreeSet<_> = regenerated.values().copied().collect();
    let mut index = 0;
    s.regeneration_shields.retain(|shield| {
        let keep = !consumed.contains(&index)
            && (!seen.contains(&shield.target) || regenerated.contains_key(&shield.target));
        index += 1;
        keep
    });
    s.damage_replacements.retain(|effect| {
        !mover_ids
            .iter()
            .any(|&id| effect.references(Target::Object(id)))
    });
    let mut exiled_card = false;
    for ((id, destination), counter) in &movers {
        let destination = *destination;
        let moving_to_exile = is_card_moving_to_exile(&s.state.objects[id], destination);
        exiled_card |= moving_to_exile;
        let fresh = s
            .state
            .move_object(*id, destination)
            .map_err(|_| Error::Capacity)?;
        if let MovePurpose::LinkedExile(link) = purpose
            && moving_to_exile
        {
            s.state.objects.get_mut(&fresh).unwrap().exiled_with = Some(link);
        }
        combat::remove_destination(s, *id);
        s.battle_protectors.remove(id);
        if let Some(&counter) = counter.as_ref() {
            s.state
                .add_counters(fresh, counter, 1)
                .map_err(|_| Error::Capacity)?;
        }
        s.exile_play_permissions.retain(|p| p.card != *id);
        s.found_card_play_permissions.remove(id);
        s.adventure_permissions.remove(id);
        s.spell_graveyard_exile.remove(id);
        s.mana_flashback.remove(id);
        s.flashback_spells.remove(id);
        if let Some(&controller) = adventured.get(id) {
            s.adventure_permissions.insert(fresh, controller);
        }
        s.exile_triggers_used.remove(id);
        s.tap_unready.remove(id);
        s.damage.remove(id);
        s.deathtouch_damage.remove(id);
        moved.push(fresh);
    }
    if let MovePurpose::StateBased {
        detach,
        cancel_counters,
    } = purpose
    {
        // LKI was captured above. Arrivals see the other simultaneous SBAs too.
        for &id in detach {
            if let Some(object) = s.state.objects.get_mut(&id) {
                object.attached_to = None;
            }
        }
        for &(id, count) in cancel_counters {
            if s.state.objects.contains_key(&id) {
                for kind in [
                    crate::CounterKind::PlusOnePlusOne,
                    crate::CounterKind::MinusOneMinusOne,
                ] {
                    s.state
                        .remove_counters(id, kind, u32::from(count))
                        .map_err(|_| Error::Object)?;
                }
            }
        }
    }
    if purpose != MovePurpose::Entry
        && moved
            .iter()
            .all(|id| s.state.objects[id].zone != Zone::Battlefield)
    {
        continuous::refresh(defs, s)?;
    }
    for trigger in death_triggers {
        trigger.queue(s)?;
    }
    for trigger in graveyard_triggers {
        trigger.queue(s)?;
    }
    if to_graveyard {
        triggers::graveyard_arrivals(defs, s, &moved)?;
    }
    if exiled_card && purpose != MovePurpose::Entry {
        triggers::card_exiled(defs, s)?;
    }
    Ok(moved)
}
fn graveyard_options(
    defs: &Definitions,
    s: &Snapshot,
    object: &crate::Object,
    purpose: MovePurpose<'_>,
) -> Vec<ReplacementOption> {
    let mut effects = vec![];
    if matches!(purpose, MovePurpose::ResolvedAdventure(_)) {
        effects.push(option(
            stack_replacement(object.id),
            &object.card,
            "Exile as an Adventure with permission to play the card",
        ));
    }
    if let Some(exile) = s.spell_graveyard_exile.get(&object.id) {
        effects.push(option(
            stack_replacement(exile.source),
            &exile.source_card,
            "Exile the spell cast from the graveyard",
        ));
    }
    for source in s.state.objects.values().filter(|o| {
        o.zone == Zone::Battlefield
            && !defs.graveyard_replacements(&o.card).is_empty()
            && continuous::printed_abilities(defs, &s.state, o.id)
    }) {
        for (ability, rule) in defs.graveyard_replacements(&source.card).iter().enumerate() {
            if object.spell_copy || object.card_copy || (!rule.include_tokens && object.token) {
                continue;
            }
            if rule.player == ReplacementPlayer::Opponent && object.owner == source.controller {
                continue;
            }
            effects.push(ReplacementOption {
                id: ReplacementId {
                    source: source.id,
                    ability,
                    temporary: false,
                },
                source_card: source.card.clone(),
                description: None,
                damage: None,
            });
        }
    }
    effects
}
pub(super) fn affected(object: &crate::Object) -> Player {
    if matches!(object.zone, Zone::Battlefield | Zone::Stack) {
        object.controller
    } else {
        object.owner
    }
}

#[cfg(test)]
mod tests;
