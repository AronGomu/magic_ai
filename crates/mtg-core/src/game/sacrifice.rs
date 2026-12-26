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
    /// For multiple abilities, the first available option supplies these fields.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tap: bool,
    pub candidates: Vec<ObjectId>,
    pub cost: ManaCost,
    pub available: [u16; 6],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SacrificeActivationOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SacrificeActivationOption {
    /// Index of the printed ability, stable even when other abilities are unavailable.
    pub index: usize,
    pub tap: bool,
    pub cost: ManaCost,
    pub candidates: Vec<ObjectId>,
    pub instructions: Vec<Instruction>,
}

fn source_object<'a>(
    defs: &Definitions,
    s: &'a Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<&'a crate::Object, Error> {
    if s.turn.is_none() {
        return Err(Error::Timing);
    }
    let o = s.state.objects.get(&source).ok_or(Error::IllegalObject)?;
    if o.zone != Zone::Battlefield || o.controller != actor {
        return Err(Error::IllegalObject);
    }
    if prohibitions::split_second_active(defs, s) {
        return Err(Error::Timing);
    }
    if defs.sacrifice_ability(&o.card).is_none() && defs.sacrifice_abilities(&o.card).is_empty() {
        return Err(Error::IllegalObject);
    }
    prohibitions::check_nonmana_activation(defs, s, source)?;
    Ok(o)
}

fn check_tap(
    defs: &Definitions,
    s: &Snapshot,
    o: &crate::Object,
    ability: &SacrificeAbility,
) -> Result<(), Error> {
    if ability.tap && (o.tapped || !continuous::tap_ready(defs, s, o.id)) {
        return Err(Error::IllegalObject);
    }
    Ok(())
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
        self.sacrifice_activation_prompt_for_payment(actor, source, false)
    }

    /// Describe the announcement before funding, even if the current pool is short.
    pub fn sacrifice_activation_prompt_for_payment(
        &self,
        actor: Player,
        source: ObjectId,
        staged: bool,
    ) -> Result<SacrificeActivationPrompt, Error> {
        self.require_priority(actor)?;
        let defs = self.definitions;
        let s = &self.snapshot;
        let object = source_object(defs, s, actor, source)?;
        let available = self.snapshot.mana[actor.index()];
        let legal_candidates = |ability: &SacrificeAbility| {
            check_tap(defs, s, object, ability)?;
            if !staged && !can_pay(&ability.cost, &available) {
                return Err(Error::Payment);
            }
            let choices = candidates(defs, s, actor, source, ability);
            (!choices.is_empty())
                .then_some(choices)
                .ok_or(Error::IllegalObject)
        };
        if let Some(ability) = defs.sacrifice_ability(&object.card) {
            return Ok(SacrificeActivationPrompt {
                actor,
                source,
                tap: ability.tap,
                candidates: legal_candidates(ability)?,
                cost: ability.cost.clone(),
                available,
                options: vec![],
            });
        }
        let options = defs
            .sacrifice_abilities(&object.card)
            .iter()
            .enumerate()
            .filter_map(|(index, ability)| {
                Some(SacrificeActivationOption {
                    index,
                    tap: ability.tap,
                    candidates: legal_candidates(ability).ok()?,
                    cost: ability.cost.clone(),
                    instructions: ability.instructions.clone(),
                })
            })
            .collect::<Vec<_>>();
        let first = options.first().ok_or(Error::IllegalObject)?;
        Ok(SacrificeActivationPrompt {
            actor,
            source,
            tap: first.tap,
            candidates: first.candidates.clone(),
            cost: first.cost.clone(),
            available,
            options,
        })
    }
}

pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    index: Option<usize>,
    sacrifice: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let object = source_object(defs, s, actor, source)?;
    let mut a = match index {
        None => defs.sacrifice_ability(&object.card),
        Some(index) if defs.sacrifice_ability(&object.card).is_none() => {
            defs.sacrifice_abilities(&object.card).get(index)
        }
        Some(_) => None,
    }
    .ok_or(Error::IllegalObject)?
    .clone();
    check_tap(defs, s, object, &a)?;
    let source_card = object.card.clone();
    mana_payment::prepare(defs, s, actor, &a.cost, payment, |s| {
        if !candidates(defs, s, actor, source, &a).contains(&sacrifice)
            || !s.state.objects.get(&sacrifice).is_some_and(|object| {
                object.zone == Zone::Battlefield && object.controller == actor
            })
            || (a.tap
                && !s.state.objects.get(&source).is_some_and(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == actor
                        && !object.tapped
                        && continuous::tap_ready(defs, s, source)
                }))
        {
            return Err(Error::IllegalObject);
        }
        Ok(())
    })?;
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    mana_payment::deduct(s, actor, payment);
    if a.tap {
        s.state.set_tapped(source, true);
    }
    for instruction in &mut a.instructions {
        if let Instruction::DestroyNonlandsWithManaValueEqualToSourceCounters {
            counter,
            last_known,
        }
        | Instruction::DestroyArtifactsAndCreaturesWithManaValueEqualToSourceCounters {
            counter,
            last_known,
        } = instruction
        {
            // CR 608.2h: the sacrifice removes this exact identity. Copying
            // the ability preserves the pre-departure count even if the card returns.
            *last_known = Some(s.state.objects[&source].counter_count(*counter));
        }
    }
    s.stack.push(Spell {
        cost_choice: None,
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
    zones::move_cost(defs, s, sacrifice, ZoneCost::Sacrifice)?;
    s.passes = 0;
    state_based_actions(defs, s)?;
    Ok(())
}

#[cfg(test)]
mod tests;
