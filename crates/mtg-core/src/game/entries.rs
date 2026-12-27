//! Entry events observe the battlefield after every newcomer exists. Detection
//! only queues abilities; ordering, SBAs and resolution remain in their modules.
use super::*;
mod replacements;
pub(super) use replacements::Entry;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EntryController {
    Any,
    You,
    Opponent,
}

impl EntryController {
    pub(super) fn matches(self, entrant: Player, source: Player) -> bool {
        match self {
            Self::Any => true,
            Self::You => entrant == source,
            Self::Opponent => entrant != source,
        }
    }
}

/// One trigger for each matching entering permanent. Empty types match any
/// permanent. This does not model "one or more" or intervening-if conditions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryWatcher {
    pub types: BTreeSet<CardType>,
    pub controller: EntryController,
    pub another: bool,
    pub ability: EntryTrigger,
}

/// Changes one creation event for a homogeneous batch of registered tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TokenCreationReplacement {
    Double,
    Add { count: u16 },
    Skip,
}

/// A resolving effect that puts cards onto the battlefield with counters and
/// changes their characteristics as they enter (CR 611.2e).
pub(super) struct EntryModification {
    pub source: ObjectId,
    pub controller: Player,
    pub counter: crate::CounterKind,
    pub changes: Vec<layers::Change>,
}

impl EntryModification {
    pub(super) fn add_counter(&self, state: &mut State, id: ObjectId) -> Result<(), Error> {
        state
            .add_permanent_counters(id, self.counter, 1)
            .map_err(|_| Error::Capacity)
    }

    pub(super) fn install(&self, state: &mut State, entered: &[ObjectId]) -> Result<(), Error> {
        if !entered.is_empty() {
            continuous::install_fixed(
                state,
                self.source,
                entered.iter().copied().collect(),
                self.changes.clone(),
                continuous::Duration::Indefinite,
            )?;
        }
        Ok(())
    }
}

pub(super) fn enter_battlefield(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
) -> Result<Option<ObjectId>, Error> {
    Ok(enter_batch(defs, s, &[id])?.into_iter().next())
}

pub(super) fn enter_played_face(
    defs: &Definitions,
    s: &mut Snapshot,
    entry: Entry,
) -> Result<ObjectId, Error> {
    commit_entries(defs, s, vec![entry], &BTreeMap::new(), None)?
        .into_iter()
        .next()
        .ok_or(Error::IllegalObject)
}

pub(super) fn enter_tapped_and_attacking(
    defs: &Definitions,
    s: &mut Snapshot,
    object: ObjectId,
    destination: Option<Target>,
) -> Result<(), Error> {
    let mut entry = Entry::from_object(&s.state.objects[&object]);
    entry.tapped = true;
    entry.attack_destination = destination;
    commit_entries(defs, s, vec![entry], &BTreeMap::new(), None)?;
    Ok(())
}

pub(super) fn needs_name(defs: &Definitions, s: &Snapshot, entry: &Entry) -> Result<bool, Error> {
    // CR 614.12 evaluates the printed replacement on the prospective permanent.
    Ok(defs[entry.card()].chooses_card_name()
        && continuous::entering(defs, s, entry, None)?.printed_abilities)
}

/// Exile the original permanent, then move the physical card back face up.
/// Tokens and one-faced cards copying a front face cannot return this way.
pub(super) fn exile_and_return_transformed(
    defs: &Definitions,
    s: &mut Snapshot,
    source: ObjectId,
) -> Result<(), Error> {
    if !s
        .state
        .objects
        .get(&source)
        .is_some_and(|o| o.zone == Zone::Battlefield)
    {
        return Ok(());
    }
    let id = zones::move_object(defs, s, source, Zone::Exile)?;
    let object = &s.state.objects[&id];
    if object.token || object.card_copy || object.spell_copy {
        return Ok(());
    }
    let Some(back) = defs.transformed_back_face(&object.card) else {
        return Ok(());
    };
    let entry = Entry::new(Some(id), back.into(), object.owner, object.owner);
    commit_entries(defs, s, vec![entry], &BTreeMap::new(), None)?;
    Ok(())
}

pub(super) fn enter_attached(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    target: ObjectId,
) -> Result<(), Error> {
    let object = &s.state.objects[&id];
    if object.zone != Zone::Stack || object.spell_copy || object.card_copy {
        return Err(Error::IllegalObject);
    }
    let mut entry = Entry::new(
        Some(id),
        object.card.clone(),
        object.owner,
        object.controller,
    );
    entry.attached_to = Some(target);
    commit_entries(defs, s, vec![entry], &BTreeMap::new(), None)?;
    Ok(())
}

/// Return fresh identities for actual moves, including an exile replacement.
/// A prohibited entry leaves the original object in its zone.
pub(super) fn enter_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
) -> Result<Vec<ObjectId>, Error> {
    enter_cards(defs, s, ids, &BTreeMap::new(), None, None)
}

pub(super) fn enter_modified_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    modification: &EntryModification,
) -> Result<(), Error> {
    enter_cards(
        defs,
        s,
        ids,
        &BTreeMap::new(),
        Some(modification.controller),
        Some(modification),
    )?;
    Ok(())
}

pub(super) fn enter_named(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    name: String,
) -> Result<(), Error> {
    enter_cards(defs, s, &[id], &BTreeMap::from([(id, name)]), None, None)?;
    Ok(())
}

pub(super) fn enter_under_control(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    controller: Player,
) -> Result<(), Error> {
    enter_cards(defs, s, &[id], &BTreeMap::new(), Some(controller), None)?;
    Ok(())
}

fn enter_cards(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    names: &BTreeMap<ObjectId, String>,
    controller: Option<Player>,
    modification: Option<&EntryModification>,
) -> Result<Vec<ObjectId>, Error> {
    let mut seen = BTreeSet::new();
    let mut entries = Vec::with_capacity(ids.len());
    for id in ids {
        if !seen.insert(*id) {
            return Err(Error::Choice);
        }
        let object = s.state.objects.get(id).ok_or(Error::Object)?;
        if object.zone == Zone::Battlefield || object.token || object.spell_copy || object.card_copy
        {
            return Err(Error::IllegalObject);
        }
        if prohibitions::blocks_creature_entry(defs, s, object) {
            continue;
        }
        // CR 712.11. Putting the card onto the battlefield does not play its
        // land face. The spell front remains in its zone (or leaves the stack).
        if defs.modal_land_face(&object.card).is_some()
            && !matches!(defs[&object.card], Definition::Creature { .. })
        {
            if object.zone == Zone::Stack {
                zones::move_object(defs, s, *id, Zone::Graveyard)?;
            }
            continue;
        }
        if matches!(defs[&object.card], Definition::Aura { .. }) {
            return Err(Error::Unsupported(
                "Aura entry without a spell target".into(),
            ));
        }
        let mut entry = Entry::from_object(object);
        if let Some(controller) = controller {
            entry.controller = controller;
        }
        if needs_name(defs, s, &entry)? && !names.get(id).is_some_and(|n| defs.can_name_card(n)) {
            return Err(Error::Choice);
        }
        entries.push(entry);
    }
    if entries.is_empty() {
        return Ok(vec![]);
    }
    commit_entries(defs, s, entries, names, modification)
}

pub(super) fn create_tokens(
    defs: &Definitions,
    s: &mut Snapshot,
    creator: Player,
    card: String,
    count: u16,
) -> Result<Vec<ObjectId>, Error> {
    create_tokens_with_status(defs, s, creator, card, count, false)
}

pub(super) fn create_tapped_token(
    defs: &Definitions,
    s: &mut Snapshot,
    creator: Player,
    card: String,
) -> Result<Vec<ObjectId>, Error> {
    create_tokens_with_status(defs, s, creator, card, 1, true)
}

fn create_tokens_with_status(
    defs: &Definitions,
    s: &mut Snapshot,
    creator: Player,
    card: String,
    count: u16,
    tapped: bool,
) -> Result<Vec<ObjectId>, Error> {
    if !defs.get(&card).is_some_and(Definition::is_token) {
        return Err(Error::Unsupported(card));
    }
    let count = replace_creation(defs, s, creator, &card, count)?;
    if count == 0 {
        return Ok(vec![]);
    }
    let entries = (0..count)
        .map(|_| {
            let mut entry = Entry::new(None, card.clone(), creator, creator);
            entry.tapped = tapped;
            entry
        })
        .collect();
    commit_entries(defs, s, entries, &BTreeMap::new(), None)
}

/// CR 614.5, 614.16 and 616.1g. Apply each effect once to the entire creation
/// before planning the resulting individual entries. No token exists yet.
fn replace_creation(
    defs: &Definitions,
    s: &mut Snapshot,
    creator: Player,
    card: &str,
    mut count: u16,
) -> Result<u16, Error> {
    let mut applied = BTreeSet::new();
    while count != 0 {
        let mut replacements = BTreeMap::new();
        let mut options = vec![];
        for (source, id, rule) in zones::static_replacements(defs, s) {
            let StaticAbility::ReplaceTokenCreation {
                controller,
                replacement,
            } = rule
            else {
                continue;
            };
            if applied.contains(&id) || !controller.matches(creator, source.controller) {
                continue;
            }
            let description = match replacement {
                TokenCreationReplacement::Double => "Double the number of tokens".into(),
                TokenCreationReplacement::Add { count } => {
                    format!("Create {count} more of those tokens")
                }
                TokenCreationReplacement::Skip => "Create no tokens".into(),
            };
            options.push(zones::option(id, &source.card, description));
            replacements.insert(id, replacement);
        }
        let event = ReplacementEvent::TokenCreation {
            token_creation: card.into(),
            count,
        };
        let Some(chosen) = zones::choose(s, creator, event, options)? else {
            break;
        };
        applied.insert(chosen);
        count = match replacements[&chosen] {
            TokenCreationReplacement::Double => count.checked_mul(2).ok_or(Error::Capacity)?,
            TokenCreationReplacement::Add { count: extra } => {
                count.checked_add(extra).ok_or(Error::Capacity)?
            }
            TokenCreationReplacement::Skip => 0,
        };
    }
    Ok(count)
}

fn commit_entries(
    defs: &Definitions,
    s: &mut Snapshot,
    mut entries: Vec<replacements::Entry>,
    names: &BTreeMap<ObjectId, String>,
    modification: Option<&EntryModification>,
) -> Result<Vec<ObjectId>, Error> {
    let sacrifices = replacements::plan(defs, s, &mut entries, modification)?;
    if entries.iter().any(|entry| {
        !entry.exiled
            && entry.attached_to.is_some()
            && entry.source.is_some_and(|id| {
                let source = &s.state.objects[&id];
                source.controller != entry.controller
                    || entry.is_copy()
                    || source.card != entry.face
            })
    }) {
        return Err(Error::Unsupported(
            "Aura entry with a control, copy or face change".into(),
        ));
    }
    if entries.iter().any(|entry| {
        !entry.exiled
            && entry.source.is_some_and(|id| {
                let source = &s.state.objects[&id];
                names.contains_key(&id)
                    && (source.controller != entry.controller
                        || entry.is_copy()
                        || source.card != entry.face)
            })
    }) {
        return Err(Error::Unsupported(
            "entry control, copy or face change with a name choice".into(),
        ));
    }
    let new_ids = entries
        .len()
        .checked_add(sacrifices.len())
        .ok_or(Error::Capacity)?;
    s.state
        .next_id
        .checked_add(u64::try_from(new_ids).map_err(|_| Error::Capacity)?)
        .ok_or(Error::Capacity)?;
    zones::move_batch(defs, s, &sacrifices, Zone::Graveyard)?;
    let mut moved = Vec::with_capacity(entries.len());
    let mut entered = Vec::with_capacity(entries.len());
    let evoked_spell = s
        .resolving
        .as_ref()
        .map(|r| &r.spell)
        .filter(|spell| {
            matches!(spell.kind, SpellKind::Creature)
                && matches!(
                    &spell.cost_choice,
                    Some(CastCostChoice::Alternative {
                        payment: AlternativePayment::ExileCard { .. },
                        ..
                    })
                )
        })
        .map(|spell| spell.object);
    let mut evoked = None;
    let mut attacks = vec![];
    let mut exiled_card = false;
    for entry in entries {
        let chosen_name = entry.source.and_then(|id| names.get(&id)).cloned();
        if let Some(source) = entry.source
            && entry.exiled
        {
            exiled_card |= zones::is_card_moving_to_exile(&s.state.objects[&source], Zone::Exile);
            moved.push(zones::move_entry(defs, s, source, Zone::Exile)?);
            continue;
        }
        let id = match entry.source {
            Some(source) => zones::move_entry(defs, s, source, Zone::Battlefield)?,
            None => s
                .state
                .insert(entry.face.clone(), entry.owner, Zone::Battlefield)
                .map_err(|_| Error::Capacity)?,
        };
        if evoked_spell.is_some() && evoked_spell == entry.source {
            evoked = Some(id);
        }
        entry.apply(&mut s.state, id);
        if let Some(source) = entry.source {
            delve::link_to_permanent(defs, s, source, id);
        }
        let object = s.state.objects.get_mut(&id).unwrap();
        object.chosen_name = chosen_name;
        object.tapped = entry.tapped;
        if defs[&object.card]
            .card_types()
            .contains(&CardType::Creature)
        {
            s.tap_unready.insert(id);
        }
        for (kind, count) in entry.counters {
            s.state
                .add_permanent_counters(id, kind, count)
                .map_err(|_| Error::Capacity)?;
        }
        if let Some(modification) = modification {
            modification.add_counter(&mut s.state, id)?;
        }
        damageable::initialize(defs, &mut s.state, id)?;
        siege::initialize_protector(defs, s, id);
        moved.push(id);
        entered.push(id);
        if let Some(destination) = entry.attack_destination {
            attacks.push((id, destination));
        }
    }
    if let Some(modification) = modification {
        modification.install(&mut s.state, &entered)?;
    }
    detect_batch(defs, s, &entered, &attacks, evoked)?;
    if exiled_card {
        triggers::card_exiled(defs, s)?;
    }
    Ok(moved)
}

#[cfg(test)]
pub(super) fn detect_entry(
    defs: &Definitions,
    s: &mut Snapshot,
    entered: ObjectId,
) -> Result<(), Error> {
    detect_batch(defs, s, &[entered], &[], None)
}

/// CR 603.2d: each effect adds to the number of times the original ability
/// triggers. Suppression wins even if a different source added triggers.
fn trigger_counts(
    defs: &Definitions,
    s: &Snapshot,
    types: &BTreeSet<CardType>,
) -> Option<[usize; 2]> {
    let creature = types.contains(&CardType::Creature);
    let artifact = types.contains(&CardType::Artifact);
    let mut counts = [1, 1];
    for source in s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield)
    {
        let Some(abilities) = defs[&source.card].static_abilities().filter(|abilities| {
            !abilities.is_empty() && continuous::printed_abilities(defs, &s.state, source.id)
        }) else {
            continue;
        };
        for ability in abilities {
            match ability {
                StaticAbility::SuppressCreatureEntryTriggers if creature => return None,
                StaticAbility::SuppressArtifactAndCreatureEntryTriggers if creature || artifact => {
                    return None;
                }
                StaticAbility::AdditionalEntryTrigger {
                    entrant_type,
                    controller,
                } if entrant_type.is_none_or(|kind| types.contains(&kind)) => {
                    for player in [Player::One, Player::Two] {
                        counts[player.index()] +=
                            usize::from(controller.matches(player, source.controller));
                    }
                }
                _ => {}
            }
        }
    }
    Some(counts)
}

fn detect_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    entered: &[ObjectId],
    attacks: &[(ObjectId, Target)],
    evoked: Option<ObjectId>,
) -> Result<(), Error> {
    continuous::refresh(defs, s)?;
    for &(id, destination) in attacks {
        combat::put_attacking(defs, s, id, destination);
    }
    let mut detected = vec![];
    for id in entered {
        let object = s.state.objects.get(id).ok_or(Error::Object)?;
        if object.zone != Zone::Battlefield {
            return Err(Error::IllegalObject);
        }
        let types = continuous::types(defs, &s.state, *id);
        let Some(counts) = trigger_counts(defs, s, &types) else {
            continue;
        };
        let definition = &defs[&object.card];
        let mut own = match definition {
            Definition::Siege { enter_triggers, .. }
            | Definition::TriggeredLand { enter_triggers, .. }
            | Definition::Artifact { enter_triggers, .. }
            | Definition::Class { enter_triggers, .. }
            | Definition::Enchantment { enter_triggers, .. } => enter_triggers
                .iter()
                .map(|t| EntryTrigger::Instructions(t.instructions.clone()))
                .collect(),
            Definition::Creature { abilities, .. }
            | Definition::TokenCreature { abilities, .. } => abilities.enter_triggers.clone(),
            _ => vec![],
        };
        if evoked == Some(*id) && creature_payment::evoke(definition).is_some() {
            own.push(EntryTrigger::Instructions(vec![
                Instruction::SacrificeSource,
            ]));
        }
        if let Definition::TriggeredLand {
            untapped_triggers, ..
        } = definition
            && !object.tapped
        {
            own.extend(untapped_triggers.iter().cloned());
        }
        for trigger in own
            .into_iter()
            .chain(defs.own_entry_triggers(&object.card).iter().cloned())
            .filter(|_| continuous::printed_abilities(defs, &s.state, *id))
        {
            detected.extend(std::iter::repeat_n(
                (*id, object.card.clone(), object.controller, trigger),
                counts[object.controller.index()],
            ));
        }
        for source in s.state.objects.values().filter(|o| {
            o.zone == Zone::Battlefield
                && defs.has_entry_watchers(&o.card)
                && continuous::printed_abilities(defs, &s.state, o.id)
        }) {
            for watcher in defs.entry_watchers(&source.card) {
                if (watcher.another && source.id == *id)
                    || (!watcher.types.is_empty() && watcher.types.is_disjoint(&types))
                    || !watcher
                        .controller
                        .matches(object.controller, source.controller)
                {
                    continue;
                }
                detected.extend(std::iter::repeat_n(
                    (
                        source.id,
                        source.card.clone(),
                        source.controller,
                        watcher.ability.clone(),
                    ),
                    counts[source.controller.index()],
                ));
            }
        }
    }
    for (source, card, controller, trigger) in detected {
        match trigger {
            EntryTrigger::Instructions(instructions) => {
                triggers::queue(s, source, card, controller, instructions)?
            }
            EntryTrigger::Targeted(effect) => {
                triggers::queue_targeted(s, source, card, controller, effect)?
            }
        }
    }
    Ok(())
}
