//! Nonmana abilities with a mana cost and one selected permanent sacrifice.
//! Costs use the shared transactional zone-change path, including replacements.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SacrificeAbility {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tap: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sacrifice_source: bool,
    pub cost: ManaCost,
    pub subtype: String,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SacrificeActivationPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub candidates: Vec<ObjectId>,
    pub cost: ManaCost,
    pub available: [u16; 6],
}

fn ability<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a SacrificeAbility, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let o = s.state.objects.get(&source).ok_or(Error::Object)?;
    if o.zone != Zone::Battlefield || o.controller != actor {
        return Err(Error::IllegalObject);
    }
    named::require_nonmana_activation(defs, s, source)?;
    let ability = defs
        .sacrifice_ability(&o.card)
        .ok_or(Error::IllegalObject)?;
    if ability.tap
        && (o.tapped
            || (creature_stats(defs, &s.state, source).is_some()
                && s.tap_unready.contains(&source)
                && !combat::has_keyword(defs, &s.state, source, Keyword::Haste)))
    {
        return Err(Error::IllegalObject);
    }
    Ok(ability)
}

fn candidates(
    defs: &Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
    ability: &SacrificeAbility,
) -> Vec<ObjectId> {
    if ability.sacrifice_source {
        return vec![source];
    }
    let subtype = &ability.subtype;
    s.state
        .objects
        .values()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == actor
                && (defs.creature_subtypes(&o.card).contains(subtype)
                    || o.added_subtypes.contains(subtype))
        })
        .map(|o| o.id)
        .collect()
}

impl Game<'_> {
    pub fn sacrifice_activation_prompt(
        &self,
        actor: Player,
        source: ObjectId,
    ) -> Result<SacrificeActivationPrompt, Error> {
        self.require_priority(actor)?;
        let a = ability(self.definitions, &self.snapshot, actor, source)?;
        let available = self.snapshot.mana[actor.index()];
        if !can_pay(&a.cost, &available) {
            return Err(Error::Payment);
        }
        let candidates = candidates(self.definitions, &self.snapshot, actor, source, a);
        if candidates.is_empty() {
            return Err(Error::IllegalObject);
        }
        Ok(SacrificeActivationPrompt {
            actor,
            source,
            candidates,
            cost: a.cost.clone(),
            available,
        })
    }
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    sacrifice: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let a = ability(defs, s, actor, source)?.clone();
    validate_payment(&a.cost, payment, &s.mana[actor.index()])?;
    if !candidates(defs, s, actor, source, &a).contains(&sacrifice) {
        return Err(Error::IllegalObject);
    }
    let source_card = s.state.objects[&source].card.clone();
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    for (pool, paid) in s.mana[actor.index()].iter_mut().zip(payment) {
        *pool -= paid;
    }
    if a.tap {
        s.state.objects.get_mut(&source).unwrap().tapped = true;
    }
    s.stack.push(Spell {
        object,
        controller: actor,
        kind: SpellKind::Ability {
            source,
            source_card,
            instructions: a.instructions,
        },
    });
    // Sacrifice is paid even when a replacement exiles the permanent. The
    // independent ability already exists; death triggers are stacked above it.
    zones::move_object(defs, s, sacrifice, Zone::Graveyard)?;
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}

#[cfg(test)]
mod tests;
