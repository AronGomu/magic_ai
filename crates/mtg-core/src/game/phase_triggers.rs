//! Battlefield triggers at the beginning of upkeep and end steps.
//! This two-player engine has exactly one eligible opponent for random targets.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhaseEvent {
    Upkeep,
    EndStep,
    EachEndStep,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhaseAbility {
    DamageController {
        amount: u16,
    },
    /// Targets the sole opponent in the supported two-player game.
    RandomOpponentGainsControl,
    Instructions(Vec<Instruction>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseWatcher {
    pub event: PhaseEvent,
    pub ability: PhaseAbility,
}

pub(super) fn detect(defs: &Definitions, s: &mut Snapshot, event: PhaseEvent) -> Result<(), Error> {
    let active = s.active;
    let state = &s.state;
    let detected: Vec<_> = state
        .objects
        .values()
        .filter(|o| o.zone == Zone::Battlefield)
        .flat_map(|o| {
            defs.phase_watchers(&o.card)
                .iter()
                .filter(move |w| {
                    ((w.event == event && o.controller == active)
                        || (event == PhaseEvent::EndStep && w.event == PhaseEvent::EachEndStep))
                        && continuous::printed_abilities(defs, state, o.id)
                })
                .map(move |w| (o.id, o.card.clone(), o.controller, w.ability.clone()))
        })
        .collect();
    for (source, source_card, controller, ability) in detected {
        match ability {
            PhaseAbility::DamageController { amount } => {
                triggers::queue(
                    s,
                    source,
                    source_card,
                    controller,
                    vec![Instruction::Damage {
                        target: Target::Player(controller),
                        amount,
                    }],
                )?;
            }
            PhaseAbility::RandomOpponentGainsControl => {
                let object = ObjectId(s.state.next_id);
                s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
                s.waiting_triggers.push(Spell {
                    cost_choice: None,
                    object,
                    controller,
                    kind: SpellKind::TargetedTrigger {
                        source,
                        source_card,
                        target: Some(Target::Player(controller.opponent())),
                        effect: Effect::GainControlOfSource,
                    },
                });
            }
            PhaseAbility::Instructions(instructions) => {
                triggers::queue(s, source, source_card, controller, instructions)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
