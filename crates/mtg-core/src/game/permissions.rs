//! Shared casting origin and identity-bound play permissions.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExilePlayPermission {
    pub player: Player,
    pub card: ObjectId,
    pub turn: u32,
}

pub(super) fn sorcery_timing(s: &Snapshot, actor: Player, card: ObjectId) -> bool {
    resolution::copy_cast_permission(s, actor, card).is_some()
        || graveyard_cast::in_window(s, actor, card)
        || turns::sorcery_timing(s, actor)
}

pub(super) fn free(s: &Snapshot, actor: Player, card: ObjectId) -> bool {
    if let Some(without_mana_cost) = resolution::copy_cast_permission(s, actor, card) {
        return without_mana_cost;
    }
    s.state
        .objects
        .get(&card)
        .is_some_and(|o| o.zone == Zone::Exile)
        && s.turn.as_ref().is_some_and(|turn| {
            s.exile_play_permissions
                .iter()
                .any(|p| p.player == actor && p.card == card && p.turn == turn.number)
        })
}

pub(super) fn require_cast_origin(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
) -> Result<(), Error> {
    let object = s.state.objects.get(&card).ok_or(Error::Object)?;
    let permitted = if object.card_copy {
        resolution::copy_cast_permission(s, actor, card).is_some()
    } else {
        (object.zone == Zone::Exile && s.adventure_permissions.get(&card) == Some(&actor))
            || has_play_origin(s, actor, object)
            || from_own_graveyard(defs, s, actor, object)
            || mana_flashback(defs, s, actor, card)
            || graveyard_cast::permits(defs, s, actor, card, None)?
    };
    if !permitted {
        return Err(Error::IllegalObject);
    }
    prohibitions::check_cast(defs, s, object.zone)
}

/// Ordinary priority casts can use the granted alternative cost. Casts offered
/// by a resolving effect use that effect's independent permission.
pub(super) fn mana_flashback(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
) -> bool {
    s.resolving.is_none()
        && s.mana_flashback.contains(&card)
        && s.state.objects.get(&card).is_some_and(|object| {
            object.zone == Zone::Graveyard
                && object.owner == actor
                && object.is_card()
                && s.state.faces(object).definition(defs).mana_cost().is_some()
                && characteristics::is_instant_or_sorcery(defs, &s.state, card)
        })
}

pub(super) fn from_own_graveyard(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    object: &crate::Object,
) -> bool {
    s.resolving.is_none()
        && object.zone == Zone::Graveyard
        && object.owner == actor
        && object.is_card()
        && s.state
            .faces(object)
            .definition(defs)
            .static_abilities()
            .is_some_and(|abilities| abilities.contains(&StaticAbility::CastFromOwnGraveyard))
        && continuous::printed_abilities(defs, &s.state, object.id)
}

/// CR 716.3d grants the normal cast only. An independent permission such as
/// Dauthi Voidwalker's may still allow either form.
pub(super) fn require_adventure_origin(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
) -> Result<(), Error> {
    let object = s.state.objects.get(&card).ok_or(Error::Object)?;
    let face = defs
        .adventure(&object.card)
        .map(spell_costs::AlternateCharacteristics::Adventure);
    if (!object.card_copy && has_play_origin(s, actor, object))
        || graveyard_cast::permits(defs, s, actor, card, face)?
    {
        prohibitions::check_cast(defs, s, object.zone)
    } else {
        Err(Error::IllegalObject)
    }
}

pub(super) fn can_spend_any_color(s: &Snapshot, actor: Player, card: ObjectId) -> bool {
    s.found_card_play_permissions.get(&card) == Some(&actor)
}

pub(super) fn has_play_origin(s: &Snapshot, actor: Player, object: &crate::Object) -> bool {
    match object.zone {
        Zone::Hand => object.owner == actor,
        Zone::Exile => {
            free(s, actor, object.id)
                || s.found_card_play_permissions.get(&object.id) == Some(&actor)
        }
        _ => false,
    }
}

pub(super) fn mana_cost(
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
    printed: &ManaCost,
) -> ManaCost {
    if free(s, actor, card) {
        ManaCost::default()
    } else {
        printed.clone()
    }
}

pub(super) fn spell_cost(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    card: ObjectId,
    printed: &ManaCost,
) -> Result<ManaCost, Error> {
    spell_costs::for_spell(defs, s, actor, card)?.apply(&mana_cost(s, actor, card, printed))
}

pub(super) fn candidates(
    s: &Snapshot,
    actor: Player,
    counter: crate::CounterKind,
) -> Vec<ObjectId> {
    s.state
        .objects
        .values()
        .filter(|o| {
            o.zone == Zone::Exile
                && o.owner != actor
                && !o.token
                && !o.spell_copy
                && !o.card_copy
                && o.counters.get(&counter).copied().unwrap_or(0) > 0
        })
        .map(|o| o.id)
        .collect()
}

pub(super) fn grant(
    s: &mut Snapshot,
    actor: Player,
    counter: crate::CounterKind,
    card: ObjectId,
) -> Result<(), Error> {
    if !candidates(s, actor, counter).contains(&card) {
        return Err(Error::Choice);
    }
    let turn = s.turn.as_ref().ok_or(Error::Timing)?.number;
    let permission = ExilePlayPermission {
        player: actor,
        card,
        turn,
    };
    if !s.exile_play_permissions.contains(&permission) {
        s.exile_play_permissions.push(permission);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
