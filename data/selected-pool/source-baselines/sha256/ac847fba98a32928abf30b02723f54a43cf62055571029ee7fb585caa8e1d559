//! Entry replacement choices (CR 702.82, 614.12). Sacrifices precede entry;
//! counters exist before entry watchers or state-based actions observe the object.
//! The shared zone journal resumes overlapping graveyard replacements atomically.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevourPrompt {
    pub actor: Player,
    /// None for a token that has not been created yet.
    pub source: Option<ObjectId>,
    pub card: String,
    pub multiplier: u16,
    pub candidates: Vec<ObjectId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Pending {
    pub before: Box<Snapshot>,
    pub actor: Player,
    pub action: Box<Action>,
    pub decisions: Vec<zones::Decision>,
    pub prompt: DevourPrompt,
}

pub(super) fn has(definition: &Definition) -> bool {
    definition
        .static_abilities()
        .into_iter()
        .flatten()
        .any(|a| matches!(a, StaticAbility::Devour { .. }))
}

pub(super) fn validate(prompt: &DevourPrompt, creatures: &[ObjectId]) -> Result<(), Error> {
    let unique: BTreeSet<_> = creatures.iter().copied().collect();
    if unique.len() != creatures.len() || creatures.iter().any(|id| !prompt.candidates.contains(id))
    {
        return Err(Error::Choice);
    }
    Ok(())
}

pub(super) fn prepare(
    defs: &Definitions,
    s: &mut Snapshot,
    source: Option<ObjectId>,
    card: &str,
    actor: Player,
    sacrifices: &mut Vec<ObjectId>,
) -> Result<u16, Error> {
    let mut counters = 0u16;
    for ability in defs[card].static_abilities().into_iter().flatten() {
        let StaticAbility::Devour { multiplier } = ability else {
            continue;
        };
        let candidates: Vec<_> = s
            .state
            .objects
            .values()
            .filter(|o| {
                o.controller == actor
                    && o.zone == Zone::Battlefield
                    && !sacrifices.contains(&o.id)
                    && creature_stats(defs, &s.state, o.id).is_some()
            })
            .map(|o| o.id)
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let prompt = DevourPrompt {
            actor,
            source,
            card: card.into(),
            multiplier: *multiplier,
            candidates,
        };
        let Some(decision) = s.zone_decisions.pop_front() else {
            return Err(Error::DevourRequired(Box::new(prompt)));
        };
        let zones::Decision::Devour {
            prompt: previous,
            creatures,
        } = decision
        else {
            return Err(Error::Choice);
        };
        if previous != prompt {
            return Err(Error::Choice);
        }
        validate(&prompt, &creatures)?;
        let added = u16::try_from(creatures.len())
            .map_err(|_| Error::Capacity)?
            .checked_mul(*multiplier)
            .ok_or(Error::Capacity)?;
        counters = counters.checked_add(added).ok_or(Error::Capacity)?;
        // Reserve these creatures across all incoming objects and abilities.
        // The caller commits the combined simultaneous sacrifice only after
        // every entry choice has been made (CR 614.12b).
        sacrifices.extend(creatures);
    }
    Ok(counters)
}

#[cfg(test)]
mod tests;
