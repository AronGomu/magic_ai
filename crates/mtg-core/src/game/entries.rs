//! Entry events observe the battlefield after every newcomer exists. Detection
//! only queues abilities; ordering, SBAs and resolution remain in their modules.
use super::*;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryController {
    Any,
    You,
    Opponent,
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

pub(super) fn enter_battlefield(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
) -> Result<ObjectId, Error> {
    Ok(enter_batch(defs, s, &[id])?[0])
}

pub(super) fn enter_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
) -> Result<Vec<ObjectId>, Error> {
    enter_batch_with_names(defs, s, ids, &BTreeMap::new())
}

pub(super) fn enter_named(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    name: String,
) -> Result<ObjectId, Error> {
    Ok(enter_batch_with_names(defs, s, &[id], &BTreeMap::from([(id, name)]))?[0])
}

fn enter_batch_with_names(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    names: &BTreeMap<ObjectId, String>,
) -> Result<Vec<ObjectId>, Error> {
    for id in ids {
        let object = s.state.objects.get(id).ok_or(Error::Object)?;
        if defs[&object.card].chooses_card_name()
            && !names.get(id).is_some_and(|n| defs.can_name_card(n))
        {
            return Err(Error::Choice);
        }
    }
    let mut order = ids.to_vec();
    order.sort_by_key(|id| s.state.objects[id].controller != s.active);
    let mut counters = BTreeMap::new();
    let mut sacrifices = vec![];
    for id in order {
        let o = &s.state.objects[&id];
        let (card, actor) = (o.card.clone(), o.controller);
        counters.insert(
            id,
            devour::prepare(defs, s, Some(id), &card, actor, &mut sacrifices)?,
        );
    }
    zones::move_batch(defs, s, &sacrifices, Zone::Graveyard)?;
    let mut entered = Vec::with_capacity(ids.len());
    for id in ids {
        let count = counters[id];
        let chosen_name = names.get(id).cloned();
        let controller = s.state.objects[id].controller;
        let id = zones::move_object(defs, s, *id, Zone::Battlefield)?;
        let object = s.state.objects.get_mut(&id).unwrap();
        object.chosen_name = chosen_name;
        object.controller = controller;
        if defs[&object.card]
            .card_types()
            .contains(&CardType::Creature)
        {
            s.tap_unready.insert(id);
        }
        if let Definition::TriggeredLand { enters_tapped, .. } = &defs[&object.card] {
            object.tapped = *enters_tapped;
        }
        s.state
            .add_permanent_counters(id, crate::CounterKind::PlusOnePlusOne, count)
            .map_err(|_| Error::Capacity)?;
        damageable::initialize(defs, &mut s.state, id)?;
        siege::initialize_protector(defs, s, id);
        entered.push(id);
    }
    detect_batch(defs, s, &entered)?;
    Ok(entered)
}

pub(super) fn create_tokens(
    defs: &Definitions,
    s: &mut Snapshot,
    controller: Player,
    card: String,
    count: u16,
) -> Result<Vec<ObjectId>, Error> {
    if !matches!(defs.get(&card), Some(Definition::TokenCreature { .. })) {
        return Err(Error::Unsupported(card));
    }
    let mut counters = Vec::with_capacity(usize::from(count));
    let mut sacrifices = vec![];
    for _ in 0..count {
        counters.push(devour::prepare(
            defs,
            s,
            None,
            &card,
            controller,
            &mut sacrifices,
        )?);
    }
    zones::move_batch(defs, s, &sacrifices, Zone::Graveyard)?;
    let mut entered = Vec::with_capacity(usize::from(count));
    for counter_count in counters {
        let id = s
            .state
            .insert(card.clone(), controller, Zone::Battlefield)
            .map_err(|_| Error::Capacity)?;
        s.state.objects.get_mut(&id).unwrap().token = true;
        s.state
            .add_permanent_counters(id, crate::CounterKind::PlusOnePlusOne, counter_count)
            .map_err(|_| Error::Capacity)?;
        s.tap_unready.insert(id);
        entered.push(id);
    }
    detect_batch(defs, s, &entered)?;
    Ok(entered)
}

#[cfg(test)]
pub(super) fn detect_entry(
    defs: &Definitions,
    s: &mut Snapshot,
    entered: ObjectId,
) -> Result<(), Error> {
    detect_batch(defs, s, &[entered])
}

fn suppressed(defs: &Definitions, s: &Snapshot, types: &BTreeSet<CardType>) -> bool {
    s.state.objects.values().any(|o| {
        if o.zone != Zone::Battlefield || !continuous::printed_abilities(defs, &s.state, o.id) {
            return false;
        }
        let Some(abilities) = defs[&o.card].static_abilities() else {
            return false;
        };
        abilities.iter().any(|ability| match ability {
            StaticAbility::DamageCantBePrevented
            | StaticAbility::PreventDamageFromColor(_)
            | StaticAbility::PreventDamageToThis { .. }
            | StaticAbility::DoubleDamage
            | StaticAbility::ReplaceDraw { .. }
            | StaticAbility::ExileInsteadOfPuttingInHand { .. }
            | StaticAbility::Devour { .. }
            | StaticAbility::Flash
            | StaticAbility::CantBlock
            | StaticAbility::NamedCardRules { .. }
            | StaticAbility::PlayersCantGainLife => false,
            StaticAbility::SuppressCreatureEntryTriggers => types.contains(&CardType::Creature),
            StaticAbility::SuppressArtifactAndCreatureEntryTriggers => {
                types.contains(&CardType::Creature) || types.contains(&CardType::Artifact)
            }
        })
    })
}

fn detect_batch(defs: &Definitions, s: &mut Snapshot, entered: &[ObjectId]) -> Result<(), Error> {
    continuous::refresh(defs, s)?;
    let mut detected = vec![];
    for id in entered {
        let object = s.state.objects.get(id).ok_or(Error::Object)?;
        if object.zone != Zone::Battlefield {
            return Err(Error::IllegalObject);
        }
        let types = continuous::types(defs, &s.state, *id);
        if suppressed(defs, s, &types) {
            continue;
        }
        let own = match &defs[&object.card] {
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
        for trigger in own
            .into_iter()
            .filter(|_| continuous::printed_abilities(defs, &s.state, *id))
        {
            detected.push((*id, object.card.clone(), object.controller, trigger));
        }
        for source in s.state.objects.values().filter(|o| {
            o.zone == Zone::Battlefield && continuous::printed_abilities(defs, &s.state, o.id)
        }) {
            let watchers = match &defs[&source.card] {
                Definition::Creature { abilities, .. }
                | Definition::TokenCreature { abilities, .. } => &abilities.entry_watchers,
                _ => continue,
            };
            for watcher in watchers {
                if (watcher.another && source.id == *id)
                    || (!watcher.types.is_empty() && watcher.types.is_disjoint(&types))
                    || !match watcher.controller {
                        EntryController::Any => true,
                        EntryController::You => object.controller == source.controller,
                        EntryController::Opponent => object.controller != source.controller,
                    }
                {
                    continue;
                }
                detected.push((
                    source.id,
                    source.card.clone(),
                    source.controller,
                    watcher.ability.clone(),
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
