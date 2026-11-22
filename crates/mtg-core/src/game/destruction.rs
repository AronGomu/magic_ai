//! Destruction is a single simultaneous zone-change event. Replacement effects
//! may exile a successfully destroyed permanent; indestructible prevents it.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegenerationShield {
    pub target: ObjectId,
    pub source: ObjectId,
    pub source_card: String,
}

pub(super) fn shield(s: &mut Snapshot, spell: &Spell, target: ObjectId) {
    if s.state
        .objects
        .get(&target)
        .is_some_and(|o| o.zone == Zone::Battlefield)
    {
        let (source, card) = match &spell.kind {
            SpellKind::Ability {
                source,
                source_card,
                ..
            }
            | SpellKind::TargetedAbility {
                source,
                source_card,
                ..
            }
            | SpellKind::TriggeredAbility {
                source,
                source_card,
                ..
            }
            | SpellKind::TargetedTrigger {
                source,
                source_card,
                ..
            } => (*source, source_card),
            _ => (spell.object, &s.state.objects[&spell.object].card),
        };
        s.regeneration_shields.push(RegenerationShield {
            target,
            source,
            source_card: card.clone(),
        });
    }
}

pub(super) fn choose_shield(s: &mut Snapshot, object: ObjectId) -> Result<Option<usize>, Error> {
    let actor = s.state.objects[&object].controller;
    let options = s
        .regeneration_shields
        .iter()
        .enumerate()
        .filter(|(_, shield)| shield.target == object)
        .map(|(ability, shield)| {
            let id = ReplacementId {
                source: shield.source,
                ability,
                temporary: true,
            };
            zones::option(id, &shield.source_card, "Regenerate")
        })
        .collect();
    Ok(zones::choose(
        s,
        actor,
        ReplacementEvent::Destroy { destroy: object },
        options,
    )?
    .map(|id| id.ability))
}

pub(super) fn regenerate(s: &mut Snapshot, object: ObjectId) {
    s.damage.remove(&object);
    s.deathtouch_damage.remove(&object);
    s.state.objects.get_mut(&object).unwrap().tapped = true;
    combat::remove_creature(s, object);
}

pub(super) fn destroy(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
) -> Result<usize, Error> {
    destroy_with_regeneration(defs, s, ids, true)
}

pub(super) fn destroy_with_regeneration(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    can_regenerate: bool,
) -> Result<usize, Error> {
    let mut unique = BTreeSet::new();
    let mut destroyed = vec![];
    for id in ids {
        if !unique.insert(*id) {
            return Err(Error::Choice);
        }
        if s.state.objects.get(id).ok_or(Error::Object)?.zone != Zone::Battlefield {
            return Err(Error::IllegalObject);
        }
        if !combat::has_keyword(defs, &s.state, *id, Keyword::Indestructible) {
            destroyed.push(*id);
        }
    }
    let regenerable = if can_regenerate {
        destroyed.iter().copied().collect()
    } else {
        BTreeSet::new()
    };
    Ok(zones::move_to_graveyard(defs, s, &destroyed, &regenerable)?.len())
}

pub(super) fn artifact_or_enchantment(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    state.objects.get(&id).is_some_and(|o| {
        o.zone == Zone::Battlefield
            && continuous::types(defs, state, id)
                .iter()
                .any(|t| matches!(t, CardType::Artifact | CardType::Enchantment))
    })
}

pub(super) fn artifacts_and_enchantments(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    life_per_destroyed: u16,
) -> Result<(), Error> {
    let ids: Vec<_> = s
        .state
        .objects
        .keys()
        .copied()
        .filter(|&id| artifact_or_enchantment(defs, &s.state, id))
        .collect();
    let count = destroy(defs, s, &ids)?;
    let life = u32::try_from(count)
        .map_err(|_| Error::Capacity)?
        .checked_mul(u32::from(life_per_destroyed))
        .ok_or(Error::Capacity)?;
    // Departed static sources have stopped applying before this next effect.
    life::gain(defs, s, actor, life)
}

pub(super) fn artifacts_up_to_mana_value(
    defs: &Definitions,
    s: &mut Snapshot,
    maximum: u32,
) -> Result<(), Error> {
    let ids: Vec<_> = s
        .state
        .objects
        .values()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && continuous::types(defs, &s.state, o.id).contains(&CardType::Artifact)
                && s.mana_value(defs, o) <= maximum
        })
        .map(|o| o.id)
        .collect();
    destroy(defs, s, &ids)?;
    Ok(())
}

pub(super) fn of_type(
    defs: &Definitions,
    s: &mut Snapshot,
    card_type: CardType,
) -> Result<(), Error> {
    let ids: Vec<_> = s
        .state
        .objects
        .values()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && continuous::types(defs, &s.state, o.id).contains(&card_type)
        })
        .map(|o| o.id)
        .collect();
    destroy(defs, s, &ids)?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CounterSweepFilter {
    Nonland,
    ArtifactOrCreature,
}

impl CounterSweepFilter {
    pub fn matches(self, types: &BTreeSet<CardType>) -> bool {
        match self {
            Self::Nonland => !types.contains(&CardType::Land),
            Self::ArtifactOrCreature => {
                types.contains(&CardType::Artifact) || types.contains(&CardType::Creature)
            }
        }
    }
}

pub(super) fn matching_mana_value(
    defs: &Definitions,
    s: &mut Snapshot,
    value: u32,
    filter: CounterSweepFilter,
) -> Result<(), Error> {
    let ids: Vec<_> = s
        .state
        .objects
        .values()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && s.mana_value(defs, o) == value
                && filter.matches(&continuous::types(defs, &s.state, o.id))
        })
        .map(|o| o.id)
        .collect();
    destroy(defs, s, &ids)?;
    Ok(())
}

#[cfg(test)]
mod tests;
