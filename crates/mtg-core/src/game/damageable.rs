//! Planeswalker loyalty and non-Siege battle defense. No player redirection.
use super::*;
use crate::CounterKind;

pub(super) fn is_type(defs: &Definitions, state: &State, id: ObjectId, kind: CardType) -> bool {
    state.objects.get(&id).is_some_and(|o| {
        o.zone == Zone::Battlefield && continuous::types(defs, state, id).contains(&kind)
    })
}

/// Initialize intrinsic entry counters before entry observers see the object.
/// Setup uses this too, but does not manufacture entry triggers.
pub(super) fn initialize(defs: &Definitions, state: &mut State, id: ObjectId) -> Result<(), Error> {
    let object = state.objects.get(&id).ok_or(Error::Object)?;
    let (kind, count) = match &defs[&object.card] {
        Definition::Planeswalker { loyalty, .. }
        | Definition::PlaneswalkerBackFace { loyalty, .. } => (CounterKind::Loyalty, *loyalty),
        Definition::NonSiegeBattle { defense, .. } | Definition::Siege { defense, .. } => {
            (CounterKind::Defense, *defense)
        }
        _ => return Ok(()),
    };
    state
        .add_permanent_counters(id, kind, count)
        .map_err(|_| Error::Capacity)
}

pub(super) fn remove_counters(
    state: &mut State,
    id: ObjectId,
    kind: CounterKind,
    amount: u32,
) -> Result<(), Error> {
    let object = state.objects.get_mut(&id).ok_or(Error::Object)?;
    let old = u32::from(object.counters.get(&kind).copied().unwrap_or(0));
    let remaining = old.saturating_sub(amount) as u16;
    if remaining == 0 {
        object.counters.remove(&kind);
    } else {
        object.counters.insert(kind, remaining);
    }
    Ok(())
}

/// VEIL activation seam: apply a signed loyalty cost to a real planeswalker.
/// This is a cost primitive, not an activation action. The caller must validate
/// controller, priority, sorcery timing, restrictions and once-per-turn use in its
/// staged action, pay this cost, put the ability on the stack, then run SBAs.
/// No SBA runs here: paying the last loyalty must not erase the ability.
/// Failure (including insufficient counters/overflow) leaves state unchanged.
pub fn pay_loyalty_cost(
    defs: &Definitions,
    state: &mut State,
    id: ObjectId,
    delta: i32,
) -> Result<(), Error> {
    if !is_type(defs, state, id, CardType::Planeswalker) {
        return Err(Error::IllegalObject);
    }
    let old = state.objects[&id]
        .counters
        .get(&CounterKind::Loyalty)
        .copied()
        .unwrap_or(0);
    let next = i32::from(old).checked_add(delta).ok_or(Error::Payment)?;
    let next = u16::try_from(next).map_err(|_| Error::Payment)?;
    if next == 0 {
        state
            .objects
            .get_mut(&id)
            .unwrap()
            .counters
            .remove(&CounterKind::Loyalty);
    } else {
        state
            .objects
            .get_mut(&id)
            .unwrap()
            .counters
            .insert(CounterKind::Loyalty, next);
    }
    Ok(())
}

pub(super) fn zero_counter_sba(defs: &Definitions, s: &Snapshot, id: ObjectId) -> bool {
    let state = &s.state;
    [
        (CardType::Planeswalker, CounterKind::Loyalty),
        (CardType::Battle, CounterKind::Defense),
    ]
    .into_iter()
    .any(|(card_type, kind)| {
        is_type(defs, state, id, card_type)
            && state.objects[&id].counters.get(&kind).copied().unwrap_or(0) == 0
            && !(card_type == CardType::Battle
                && siege::is_siege(defs, state, id)
                && siege::source_trigger_pending(s, id))
    })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "damageable_shared_native_tests.rs"]
mod shared_native_tests;
