//! Battlefield and stack prohibitions constrain attempted events before costs or replacements.
use super::*;

pub(super) fn split_second_active(defs: &Definitions, s: &Snapshot) -> bool {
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
        && continuous::summary(defs, &s.state).any_cant_cast_from_gy_or_lib
        && active(defs, s, StaticAbility::CantCastFromGraveyardsOrLibraries)
    {
        return Err(Error::IllegalObject);
    }
    Ok(())
}

pub(super) fn blocks_target(defs: &Definitions, s: &Snapshot, target: &crate::Object) -> bool {
    target.zone == Zone::Graveyard
        && target.is_card()
        && continuous::summary(defs, &s.state).any_gy_cant_be_targeted
        && active(defs, s, StaticAbility::CardsInGraveyardsCantBeTargeted)
}

pub(super) fn check_activation_no_clone(
    defs: &Definitions,
    s: &Snapshot,
    source: &crate::Object,
) -> Result<(), Error> {
    // CR 109.2: these type restrictions apply to battlefield permanents only.
    if source.zone != Zone::Battlefield {
        return Ok(());
    }
    let summary = continuous::summary(defs, &s.state);
    if !summary.any_cant_activate_artifacts && !summary.any_cant_activate_creatures {
        return Ok(());
    }
    let (artifact, creature) = if summary.active {
        continuous::with_current(defs, &s.state, source.id, |value| {
            (
                value.types.contains(&CardType::Artifact),
                value.types.contains(&CardType::Creature),
            )
        })
        .unwrap_or((false, false))
    } else {
        let def = s.state.faces(source).definition(defs);
        (
            def.has_card_type(CardType::Artifact),
            def.has_card_type(CardType::Creature),
        )
    };
    if (artifact && summary.any_cant_activate_artifacts
        && active(defs, s, StaticAbility::CantActivateArtifactAbilities))
        || (creature && summary.any_cant_activate_creatures
            && active(defs, s, StaticAbility::CantActivateCreatureAbilities))
    {
        return Err(Error::IllegalObject);
    }
    Ok(())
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
    check_activation_no_clone(defs, s, object)?;
    let summary = continuous::summary(defs, &s.state);
    if summary.active {
        let denied = continuous::with_current(defs, &s.state, source, |value| {
            !value.abilities.contains("printed")
                || (summary.any_named_card_rules
                    && named::blocks_nonmana_activation(defs, s, &value.name))
        })
        .unwrap_or(false);
        if denied {
            return Err(Error::IllegalObject);
        }
    } else if summary.any_named_card_rules
        && named::blocks_nonmana_activation(defs, s, s.state.faces(object).effective)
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
        && continuous::summary(defs, &s.state).any_creatures_cant_enter_from_gy_or_lib
        && active(
            defs,
            s,
            StaticAbility::CreatureCardsCantEnterFromGraveyardsOrLibraries,
        )
        && continuous::has_type(defs, &s.state, object.id, CardType::Creature)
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
