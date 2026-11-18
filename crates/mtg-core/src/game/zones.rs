//! Rules-level zone events. Plan simultaneous replacements against the pre-event
//! state, then commit fresh identities. Costs/resolution resume by deterministic
//! action reexecution with a validated choice journal; no policy callback enters
//! the rules engine and no priority is granted during a replacement decision.
use super::*;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplacementPlayer {
    Any,
    Opponent,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraveyardReplacement {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counter: Option<crate::CounterKind>,
    pub player: ReplacementPlayer,
    pub include_tokens: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ReplacementId {
    pub source: ObjectId,
    pub ability: usize,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplacementOption {
    pub id: ReplacementId,
    pub source_card: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplacementPrompt {
    pub actor: Player,
    /// Identity only: a library card's face is not revealed by this prompt.
    pub object: ObjectId,
    pub from: Zone,
    pub destination: Zone,
    pub effects: Vec<ReplacementOption>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum Decision {
    // Retain the existing serialized replacement decision shape.
    Replacement {
        prompt: ReplacementPrompt,
        effect: ReplacementId,
    },
    Devour {
        prompt: DevourPrompt,
        creatures: Vec<ObjectId>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Pending {
    before: Box<Snapshot>,
    actor: Player,
    action: Box<Action>,
    decisions: Vec<Decision>,
    pub(super) prompt: ReplacementPrompt,
}

impl Game<'_> {
    pub fn replacement_prompt(&self, actor: Player) -> Result<Option<ReplacementPrompt>, Error> {
        if self.snapshot.progress != Progress::Active {
            return Err(Error::Finished);
        }
        let Some(pending) = &self.snapshot.replacement else {
            return Ok(None);
        };
        if actor != pending.prompt.actor {
            return Err(Error::Priority);
        }
        Ok(Some(pending.prompt.clone()))
    }
}

pub(super) fn act(game: &mut Game<'_>, actor: Player, action: &Action) -> Result<(), Error> {
    let (before, original_actor, original_action, decisions) =
        match (&game.snapshot.replacement, &game.snapshot.devour, action) {
            (Some(p), None, Action::ChooseReplacement { effect }) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                if !p.prompt.effects.iter().any(|e| e.id == *effect) {
                    return Err(Error::Choice);
                }
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::Replacement {
                    prompt: p.prompt.clone(),
                    effect: *effect,
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (
                None,
                Some(p),
                Action::Resolve {
                    choice: ResolutionChoice::Devour { creatures },
                },
            ) => {
                if actor != p.prompt.actor {
                    return Err(Error::Priority);
                }
                devour::validate(&p.prompt, creatures)?;
                let mut decisions = p.decisions.clone();
                decisions.push(Decision::Devour {
                    prompt: p.prompt.clone(),
                    creatures: creatures.clone(),
                });
                (&*p.before, p.actor, &*p.action, decisions)
            }
            (Some(_), _, _) | (_, Some(_), _) => return Err(Error::PendingDecision),
            (
                None,
                None,
                Action::ChooseReplacement { .. }
                | Action::Resolve {
                    choice: ResolutionChoice::Devour { .. },
                },
            ) => return Err(Error::Choice),
            (None, None, _) => (&game.snapshot, actor, action, vec![]),
        };
    let mut staged = Game {
        definitions: game.definitions,
        snapshot: before.clone(),
    };
    staged.snapshot.zone_decisions = VecDeque::from(decisions.clone());
    let result = staged
        .apply(original_actor, original_action)
        .and_then(|()| continuous::refresh(staged.definitions, &mut staged.snapshot))
        .and_then(|()| triggers::prepare(staged.definitions, &mut staged.snapshot));
    match result {
        Ok(()) => {
            if !staged.snapshot.zone_decisions.is_empty() {
                return Err(Error::Choice);
            }
        }
        Err(Error::ReplacementRequired(prompt)) => {
            if !staged.snapshot.zone_decisions.is_empty() {
                return Err(Error::Choice);
            }
            staged.snapshot.replacement = Some(Pending {
                before: Box::new(before.clone()),
                actor: original_actor,
                action: Box::new(original_action.clone()),
                decisions,
                prompt: *prompt,
            });
        }
        Err(Error::DevourRequired(prompt)) => {
            if !staged.snapshot.zone_decisions.is_empty() {
                return Err(Error::Choice);
            }
            staged.snapshot.devour = Some(devour::Pending {
                before: Box::new(before.clone()),
                actor: original_actor,
                action: Box::new(original_action.clone()),
                decisions,
                prompt: *prompt,
            });
        }
        Err(error) => return Err(error),
    }
    game.snapshot = staged.snapshot;
    Ok(())
}

pub(super) fn move_object(
    defs: &Definitions,
    s: &mut Snapshot,
    id: ObjectId,
    destination: Zone,
) -> Result<ObjectId, Error> {
    Ok(move_batch(defs, s, &[id], destination)?[0])
}

/// All affected objects see the same pre-event battlefield. Decisions are APNAP;
/// identity allocation retains input order so unrelated old trajectories stay exact.
pub(super) fn move_batch(
    defs: &Definitions,
    s: &mut Snapshot,
    ids: &[ObjectId],
    destination: Zone,
) -> Result<Vec<ObjectId>, Error> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(*id) {
            return Err(Error::Choice);
        }
        let object = s.state.objects.get(id).ok_or(Error::Object)?;
        if object.zone == destination
            || (object.token && object.zone != Zone::Battlefield)
            || (object.spell_copy && object.zone != Zone::Stack)
        {
            return Err(Error::IllegalObject);
        }
    }
    s.state
        .next_id
        .checked_add(u64::try_from(ids.len()).map_err(|_| Error::Capacity)?)
        .ok_or(Error::Capacity)?;
    let mut destinations = vec![destination; ids.len()];
    let mut counters = vec![None; ids.len()];
    if destination == Zone::Graveyard {
        let mut order: Vec<_> = (0..ids.len()).collect();
        order.sort_by_key(|i| affected(&s.state.objects[&ids[*i]]) != s.active);
        for index in order {
            let object = &s.state.objects[&ids[index]];
            let mut effects = vec![];
            for source in s
                .state
                .objects
                .values()
                .filter(|o| o.zone == Zone::Battlefield)
            {
                for (ability, rule) in defs.graveyard_replacements(&source.card).iter().enumerate()
                {
                    if object.spell_copy || (!rule.include_tokens && object.token) {
                        continue;
                    }
                    if rule.player == ReplacementPlayer::Opponent
                        && object.owner == source.controller
                    {
                        continue;
                    }
                    effects.push(ReplacementOption {
                        id: ReplacementId {
                            source: source.id,
                            ability,
                        },
                        source_card: source.card.clone(),
                    });
                }
            }
            if effects.is_empty() {
                continue;
            }
            let chosen = if effects.len() > 1 {
                let prompt = ReplacementPrompt {
                    actor: affected(object),
                    object: object.id,
                    from: object.zone,
                    destination,
                    effects,
                };
                if let Some(decision) = s.zone_decisions.pop_front() {
                    let Decision::Replacement {
                        prompt: previous,
                        effect,
                    } = decision
                    else {
                        return Err(Error::Choice);
                    };
                    if previous != prompt || !prompt.effects.iter().any(|e| e.id == effect) {
                        return Err(Error::Choice);
                    }
                    effect
                } else {
                    return Err(Error::ReplacementRequired(Box::new(prompt)));
                }
            } else {
                effects[0].id
            };
            let source = &s.state.objects[&chosen.source];
            counters[index] = defs.graveyard_replacements(&source.card)[chosen.ability].counter;
            // These supported effects replace the entire graveyard destination
            // with exile. No graveyard replacer is applicable to the new event,
            // so neither the chosen effect nor another source applies again.
            destinations[index] = Zone::Exile;
        }
    }
    // Leaves-the-battlefield triggers use the sources, types and controllers
    // before any member of this simultaneous event moves (CR 603.10a).
    let death_triggers = deaths::collect(defs, s, ids, &destinations);
    let mut moved = Vec::with_capacity(ids.len());
    for ((id, destination), counter) in ids.iter().zip(destinations).zip(counters) {
        let front = s.transformed_fronts.get(id).cloned();
        let from = s.state.objects[id].zone;
        let fresh = s
            .state
            .move_object(*id, destination)
            .map_err(|_| Error::Capacity)?;
        combat::remove_destination(s, *id);
        s.battle_protectors.remove(id);
        s.transformed_fronts.remove(id);
        if let Some(front) = front {
            if from == Zone::Stack && destination == Zone::Battlefield {
                s.transformed_fronts.insert(fresh, front);
            } else {
                s.state.objects.get_mut(&fresh).unwrap().card = front;
            }
        }
        if let Some(counter) = counter {
            s.state
                .add_counters(fresh, counter, 1)
                .map_err(|_| Error::Capacity)?;
        }
        s.exile_play_permissions.retain(|p| p.card != *id);
        s.tap_unready.remove(id);
        moved.push(fresh);
    }
    if moved
        .iter()
        .all(|id| s.state.objects[id].zone != Zone::Battlefield)
    {
        continuous::refresh(defs, s)?;
    }
    for trigger in death_triggers {
        trigger.queue(s)?;
    }
    Ok(moved)
}
fn affected(object: &crate::Object) -> Player {
    if matches!(object.zone, Zone::Battlefield | Zone::Stack) {
        object.controller
    } else {
        object.owner
    }
}

#[cfg(test)]
mod tests;
