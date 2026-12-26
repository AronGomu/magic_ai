//! Siege counter-removal lifecycle, shared by spell and combat damage.
//! An untyped battle is never used as a substitute for a Siege.
use super::*;
use crate::CounterKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleState {
    pub object: ObjectId,
    pub siege: bool,
    pub protector: Player,
    pub defense: u16,
}
/// Momentary permission during the defeat trigger's resolution, not an
/// until-end-of-turn exile-play permission. The exiled card stays front face
/// unless the player actually casts it transformed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiegeCastPrompt {
    pub actor: Player,
    pub card: ObjectId,
    pub front_face: String,
    pub back_face: String,
    pub cost: ManaCost,
    pub available: [u16; 6],
    pub mana_sources: Vec<ManaPrompt>,
}
impl Game<'_> {
    pub fn siege_cast_prompt(&self, actor: Player) -> Result<Option<SiegeCastPrompt>, Error> {
        if self.snapshot.replacement.is_some() {
            return Ok(None);
        }
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        let Some(prompt) = resolution::siege_prompt(self.definitions, &self.snapshot) else {
            return Ok(None);
        };
        if prompt.actor != actor {
            return Err(Error::Priority);
        }
        Ok(Some(prompt))
    }
}
pub(super) fn validate_definitions(defs: &Definitions) -> Result<(), Error> {
    for (front, definition) in defs.iter() {
        if let Definition::Siege { back_face, .. } = definition {
            // Casting permanent back faces uses the normal permanent stack/entry
            // machinery. Spell/land faces and back-face name choices need a
            // dedicated casting contract rather than a fabricated empty effect.
            if front == back_face
                || !matches!(
                    defs.get(back_face),
                    Some(
                        Definition::Creature { .. }
                            | Definition::Enchantment { .. }
                            | Definition::Artifact { .. }
                            | Definition::Vehicle { .. }
                            | Definition::Equipment { .. }
                    )
                )
                || defs[back_face].chooses_card_name()
            {
                return Err(Error::Unsupported(format!(
                    "unsupported Siege back face: {front} -> {back_face}"
                )));
            }
        }
    }
    Ok(())
}
pub(super) fn is_siege(defs: &Definitions, state: &State, id: ObjectId) -> bool {
    state.objects.get(&id).is_some_and(|o| {
        o.zone == Zone::Battlefield && matches!(defs[&o.card], Definition::Siege { .. })
    })
}
pub(super) fn initialize_setup(defs: &Definitions, s: &mut Snapshot) {
    let ids: Vec<_> = s.state.objects.keys().copied().collect();
    for id in ids {
        initialize_protector(defs, s, id);
    }
}
pub(super) fn initialize_protector(defs: &Definitions, s: &mut Snapshot, id: ObjectId) {
    let o = &s.state.objects[&id];
    if o.zone == Zone::Battlefield && defs[&o.card].card_types().contains(&CardType::Battle) {
        // In this two-player engine the legal choice is a singleton: opponent
        // for Siege (310.12a), controller for an untyped battle (310.9a).
        let protector = if is_siege(defs, &s.state, id) {
            o.controller.opponent()
        } else {
            o.controller
        };
        s.battle_protectors.insert(id, protector);
    }
}
pub(super) fn repair_protectors(defs: &Definitions, s: &mut Snapshot) -> bool {
    let summary = continuous::summary(defs, &s.state);
    if s.battle_protectors.is_empty() && !summary.any_battle && !summary.active {
        return false;
    }
    let before = s.battle_protectors.clone();
    s.battle_protectors
        .retain(|id, _| damageable::is_type(defs, &s.state, *id, CardType::Battle));
    // CR 310.11 defers protector repair while a battle is being attacked.
    let ids: Vec<_> = s
        .state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield && damageable::is_type(defs, &s.state, o.id, CardType::Battle))
        .map(|o| o.id)
        .collect();
    for id in ids {
        let controller = s.state.objects[&id].controller;
        let legal = if is_siege(defs, &s.state, id) {
            controller.opponent()
        } else {
            controller
        };
        if !combat::is_attacked(s, id) && s.battle_protectors.get(&id) != Some(&legal) {
            s.battle_protectors.insert(id, legal);
        }
        // Battles cannot be attached, even if an effect attempts to do so.
        if s.state.objects[&id].attached_to.is_some() {
            s.state.objects.get_mut(&id).unwrap().attached_to = None;
        }
    }
    before != s.battle_protectors
}
pub(super) fn visible(defs: &Definitions, s: &Snapshot) -> Vec<BattleState> {
    s.battle_protectors
        .iter()
        .filter_map(|(id, protector)| {
            let o = s.state.objects.get(id)?;
            (o.zone == Zone::Battlefield).then(|| BattleState {
                object: *id,
                siege: is_siege(defs, &s.state, *id),
                protector: *protector,
                defense: o.counters.get(&CounterKind::Defense).copied().unwrap_or(0),
            })
        })
        .collect()
}
pub(super) fn source_trigger_pending(s: &Snapshot, id: ObjectId) -> bool {
    s.waiting_triggers
        .iter()
        .chain(s.ordered_triggers.iter())
        .chain(s.stack.iter())
        .any(|item| item.kind.is_triggered_ability() && item.kind.source() == Some(id))
}
/// Counter removal is an event; zone changes clearing counters are not (122.2).
/// Trigger once when a positive defense count becomes zero, even during another
/// effect's instruction sequence. Waiting/ordered/stacked/resolving abilities all
/// preserve the zero-defense Siege until they leave the stack (704.5v).
pub(super) fn remove_defense(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    amount: u32,
) -> Result<(), Error> {
    let old = s
        .state
        .objects
        .get(&id)
        .ok_or(Error::Object)?
        .counters
        .get(&CounterKind::Defense)
        .copied()
        .unwrap_or(0);
    s.state
        .remove_counters(id, CounterKind::Defense, amount)
        .map_err(|_| Error::Object)?;
    if old > 0 && amount >= u32::from(old) && is_siege(defs, &s.state, id) {
        let o = &s.state.objects[&id];
        let Definition::Siege { back_face, .. } = &defs[&o.card] else {
            unreachable!()
        };
        let (front, actor, back_face) = (o.card.clone(), o.controller, back_face.clone());
        triggers::queue(
            s,
            id,
            front,
            actor,
            vec![Instruction::SiegeDefeat {
                battle: id,
                back_face,
            }],
        )?;
    }
    Ok(())
}
/// Exile only the original battlefield identity. A removed/reentered source is
/// not the permanent referred to by the trigger. Exile precedes the optional cast.
pub(super) fn exile(
    defs: &Definitions,
    s: &mut Snapshot,
    battle: ObjectId,
) -> Result<Option<ObjectId>, Error> {
    if !is_siege(defs, &s.state, battle) {
        return Ok(None);
    }
    Ok(Some(zones::move_object(defs, s, battle, Zone::Exile)?))
}
pub(super) fn cast(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    card: ObjectId,
    back_face: &str,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let o = s.state.objects.get(&card).ok_or(Error::Object)?;
    if o.zone != Zone::Exile {
        return Err(Error::IllegalObject);
    }
    let Definition::Siege {
        back_face: expected,
        ..
    } = &defs[&o.card]
    else {
        return Err(Error::IllegalObject);
    };
    if expected != back_face {
        return Err(Error::IllegalObject);
    }
    // This mutation is inside Game::act's staged snapshot; cost/capacity failures
    // roll back the entire choice, including exile identity and the permission.
    let object = casting::move_to_stack(defs, s, actor, card)?;
    s.state.set_back_face(object, back_face);
    casting::pay_cost_from(
        defs,
        s,
        actor,
        (object, Zone::Exile),
        &ManaCost::default(),
        None,
        &CastPayment::Mana(*payment),
    )?;
    s.stack.push(Spell {
        cost_choice: None,
        object,
        controller: actor,
        kind: if matches!(defs[back_face], Definition::Creature { .. }) {
            SpellKind::Creature
        } else {
            SpellKind::Permanent
        },
    });
    triggers::spell_cast(defs, s, actor, object)?;
    // No SBA/priority here: finish the defeat trigger first. Timing permission
    // is this instruction, so sorcery timing is intentionally not consulted.
    Ok(())
}

#[cfg(test)]
mod tests;
