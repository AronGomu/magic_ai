//! Battlefield and stack prohibitions constrain attempted events before costs or replacements.
use super::*;

fn split_second_active(defs: &Definitions, s: &Snapshot) -> bool {
    s.stack.iter().any(|spell| {
        !spell.kind.is_ability()
            && s.state
                .objects
                .get(&spell.object)
                .is_some_and(|object| defs.has_split_second(s.state.faces(object).effective))
    })
}

pub(super) fn check_cast(defs: &Definitions, s: &Snapshot, origin: Zone) -> Result<(), Error> {
    if split_second_active(defs, s) {
        return Err(Error::Timing);
    }
    if restricted_origin(origin)
        && active(defs, s, StaticAbility::CantCastFromGraveyardsOrLibraries)
    {
        return Err(Error::IllegalObject);
    }
    Ok(())
}

pub(super) fn blocks_target(defs: &Definitions, s: &Snapshot, target: &crate::Object) -> bool {
    target.zone == Zone::Graveyard
        && target.is_card()
        && active(defs, s, StaticAbility::CardsInGraveyardsCantBeTargeted)
}

pub(super) fn check_activation(
    defs: &Definitions,
    s: &Snapshot,
    source: &crate::Object,
) -> Result<Option<layers::Characteristics>, Error> {
    let current = continuous::current(defs, &s.state, source.id);
    // CR 109.2: these type restrictions apply to battlefield permanents only.
    if source.zone == Zone::Battlefield {
        let printed_types;
        let types = if let Some(value) = &current {
            &value.types
        } else {
            printed_types = s.state.faces(source).definition(defs).card_types();
            &printed_types
        };
        let artifact = types.contains(&CardType::Artifact);
        let creature = types.contains(&CardType::Creature);
        if (artifact || creature)
            && continuous::battlefield_static_abilities(defs, &s.state).any(|(_, _, ability)| {
                match ability {
                    StaticAbility::CantActivateArtifactAbilities => artifact,
                    StaticAbility::CantActivateCreatureAbilities => creature,
                    _ => false,
                }
            })
        {
            return Err(Error::IllegalObject);
        }
    }
    Ok(current)
}

pub(super) fn check_nonmana_activation(
    defs: &Definitions,
    s: &Snapshot,
    source: ObjectId,
) -> Result<(), Error> {
    if split_second_active(defs, s) {
        return Err(Error::Timing);
    }
    let object = s.state.objects.get(&source).ok_or(Error::Object)?;
    let current = check_activation(defs, s, object)?;
    let name = current
        .as_ref()
        .map_or(s.state.faces(object).effective, |value| &value.name);
    if current
        .as_ref()
        .is_some_and(|value| !value.abilities.contains("printed"))
        || named::blocks_nonmana_activation(defs, s, name)
    {
        return Err(Error::IllegalObject);
    }
    Ok(())
}

pub(super) fn blocks_creature_entry(
    defs: &Definitions,
    s: &Snapshot,
    object: &crate::Object,
) -> bool {
    // The restriction describes the card in its origin zone. A different
    // type after an entry replacement or a battlefield effect is immaterial.
    restricted_origin(object.zone)
        && active(
            defs,
            s,
            StaticAbility::CreatureCardsCantEnterFromGraveyardsOrLibraries,
        )
        && continuous::types(defs, &s.state, object.id).contains(&CardType::Creature)
}

fn restricted_origin(zone: Zone) -> bool {
    matches!(zone, Zone::Graveyard | Zone::Library)
}

fn active(defs: &Definitions, s: &Snapshot, prohibition: StaticAbility) -> bool {
    s.state.objects.values().any(|object| {
        object.zone == Zone::Battlefield
            && defs[&object.card]
                .static_abilities()
                .is_some_and(|abilities| abilities.contains(&prohibition))
            && continuous::printed_abilities(defs, &s.state, object.id)
    })
}

#[cfg(test)]
mod tests;
