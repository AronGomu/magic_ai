//! Destruction is a single simultaneous zone-change event. Replacement effects
//! may exile a successfully destroyed permanent; indestructible prevents it.
//! Regeneration and destruction-specific replacement effects are not modeled.
use super::*;

pub(super) fn destroy(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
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
    // Decide every destination against the pre-event battlefield, including
    // replacement sources that are themselves leaving in this event.
    zones::move_batch(defs, s, &destroyed, Zone::Graveyard)?;
    for id in &destroyed {
        s.damage.remove(id);
        s.deathtouch_damage.remove(id);
    }
    Ok(destroyed.len())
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
        .values()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && defs[&o.card]
                    .card_types()
                    .iter()
                    .any(|t| matches!(t, CardType::Artifact | CardType::Enchantment))
        })
        .map(|o| o.id)
        .collect();
    let count = destroy(defs, s, &ids)?;
    let life = u32::try_from(count)
        .map_err(|_| Error::Capacity)?
        .checked_mul(u32::from(life_per_destroyed))
        .ok_or(Error::Capacity)?;
    // Departed static sources have stopped applying before this next effect.
    life::gain(defs, s, actor, life)
}

#[cfg(test)]
mod tests;
