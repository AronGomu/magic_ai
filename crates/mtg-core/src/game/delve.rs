//! Pay the generic portion of a locked casting cost under CR 702.66.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelveCandidate {
    pub object: ObjectId,
    pub card: String,
    pub instant_or_sorcery: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelvePrompt {
    /// Public graveyard cards at payment, including cards from staged mana costs.
    pub candidates: Vec<DelveCandidate>,
}

impl DelvePrompt {
    pub fn minimum_cost(&self, total: &ManaCost) -> ManaCost {
        let mut cost = total.clone();
        cost.generic -= self.candidates.len().min(usize::from(cost.generic)) as u16;
        cost
    }

    pub fn remaining_cost(&self, total: &ManaCost, exile: &[ObjectId]) -> Result<ManaCost, Error> {
        let mut cost = total.clone();
        cost.generic = cost
            .generic
            .checked_sub(u16::try_from(exile.len()).map_err(|_| Error::Payment)?)
            .ok_or(Error::Payment)?;
        let mut seen = BTreeSet::new();
        if exile.iter().any(|id| {
            !seen.insert(*id)
                || !self
                    .candidates
                    .iter()
                    .any(|candidate| candidate.object == *id)
        }) {
            return Err(Error::Payment);
        }
        Ok(cost)
    }
}

pub(super) fn has_delve(definition: &Definition) -> bool {
    definition
        .static_abilities()
        .is_some_and(|abilities| abilities.contains(&StaticAbility::Delve))
}

pub(super) fn candidates(defs: &Definitions, s: &Snapshot, actor: Player) -> DelvePrompt {
    DelvePrompt {
        candidates: s
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Graveyard && o.owner == actor && o.is_card())
            .map(|o| DelveCandidate {
                object: o.id,
                card: o.card.clone(),
                instant_or_sorcery: characteristics::is_instant_or_sorcery(defs, &s.state, o.id),
            })
            .collect(),
    }
}

pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    id: ObjectId,
    printed: &ManaCost,
    exile: &[ObjectId],
    payment: &[u16; 6],
) -> Result<(ObjectId, Option<CastCostChoice>), Error> {
    let free = permissions::free(s, actor, id);
    let base = permissions::mana_cost(s, actor, id, printed).mana_payment_cost([0; 5])?;
    let origin = s.state.objects[&id].zone;
    let spell = casting::move_to_stack(defs, s, actor, id)?;
    let total = spell_costs::for_spell_from_zone(defs, s, actor, spell, origin)?.apply(&base)?;
    let can_delve = total.generic > 0 && continuous::printed_abilities(defs, &s.state, spell);
    let scope = mana_payment::Scope::for_spell(defs, s, spell);
    let preview = mana_payment::fund(defs, s, actor, &total)?;
    // The graveyard can change during mana activation, for example when a
    // mana source is sacrificed. CR 601.2g precedes the payment in 601.2h.
    let prompt = (can_delve && (preview || !exile.is_empty())).then(|| candidates(defs, s, actor));
    let cost = match &prompt {
        Some(prompt) => prompt.remaining_cost(&total, exile)?,
        None if exile.is_empty() => total,
        None => return Err(Error::Payment),
    };
    if preview {
        return Err(scope.preview(defs, s, actor, cost, prompt.filter(|_| exile.is_empty())));
    }
    validate_payment(&cost, payment, &scope.available(s, actor))?;
    let exiled = if exile.is_empty() {
        vec![]
    } else {
        zones::move_cost_batch(defs, s, exile, ZoneCost::Exile)?
    };
    scope.deduct(s, actor, payment);
    let choice = if exiled.is_empty() {
        free.then_some(CastCostChoice::WithoutManaCost)
    } else {
        Some(CastCostChoice::Delve {
            exiled,
            without_mana_cost: free,
        })
    };
    Ok((spell, choice))
}

/// CR 400.7d and 607.2q link this entry to the cards exiled by this spell.
pub(super) fn entry_counters(defs: &Definitions, s: &Snapshot, spell: ObjectId) -> u16 {
    let Some(r) = s.resolving.as_ref().filter(|r| r.spell.object == spell) else {
        return 0;
    };
    let Some(CastCostChoice::Delve { exiled, .. }) = &r.spell.cost_choice else {
        return 0;
    };
    // A later departure from exile breaks the link, even if the same
    // physical card is subsequently exiled under a fresh identity.
    exiled
        .iter()
        .filter(|id| {
            s.state
                .objects
                .get(id)
                .is_some_and(|o| o.zone == Zone::Exile)
                && characteristics::is_instant_or_sorcery(defs, &s.state, **id)
        })
        .count() as u16
}

#[cfg(test)]
mod tests;
