//! Amass chooses a controlled Army without targeting. Its zero-toughness token
//! and counters are processed inside one resolution, before state-based actions.
use super::*;

fn armies(defs: &Definitions, s: &Snapshot, actor: Player) -> Vec<ObjectId> {
    s.state
        .objects
        .values()
        .filter(|o| {
            o.controller == actor
                && characteristics::creature_subtypes(defs, &s.state, o.id)
                    .is_some_and(|types| types.contains("Army"))
        })
        .map(|o| o.id)
        .collect()
}

pub(super) fn prepare(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    subtype: &str,
    token: &str,
) -> Result<Vec<ObjectId>, Error> {
    let mut choices = armies(defs, s, actor);
    if choices.is_empty() {
        let valid = matches!(defs.get(token), Some(Definition::TokenCreature { stats: Stats::Fixed { power: 0, toughness: 0 }, colors, subtypes, keywords, abilities, additional_types })
            if *colors == [Color::Black].into() && *subtypes == ["Army".into(), subtype.into()].into()
                && additional_types.is_empty() && keywords.is_empty() && *abilities == CreatureAbilities::default());
        if !valid {
            return Err(Error::Unsupported(
                "amass requires its 0/0 black subtype Army token definition".into(),
            ));
        }
        entries::create_tokens(defs, s, actor, token.into(), 1)?;
        choices = armies(defs, s, actor);
    }
    Ok(choices)
}

pub(super) fn apply(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    army: ObjectId,
    subtype: &str,
    amount: u16,
) -> Result<(), Error> {
    if !armies(defs, s, actor).contains(&army) {
        return Err(Error::Choice);
    }
    let already_has_type = characteristics::creature_subtypes(defs, &s.state, army)
        .unwrap()
        .contains(subtype);
    s.state
        .add_permanent_counters(army, crate::CounterKind::PlusOnePlusOne, amount)
        .map_err(|_| Error::Capacity)?;
    if !already_has_type {
        s.state
            .objects
            .get_mut(&army)
            .unwrap()
            .added_subtypes
            .insert(subtype.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
