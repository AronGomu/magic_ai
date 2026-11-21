//! Class level bars are sorcery-speed activated abilities, not counters (CR 717).
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassLevel {
    pub cost: ManaCost,
    pub on_gain: Option<Effect>,
    pub cast_triggers: Vec<CastTrigger>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassLevelPrompt {
    pub actor: Player,
    pub source: ObjectId,
    pub level: u8,
    pub cost: ManaCost,
    pub available: [u16; 6],
}
fn next_level<'a>(
    defs: &'a Definitions,
    s: &Snapshot,
    actor: Player,
    source: ObjectId,
) -> Result<(u8, &'a ManaCost), Error> {
    if !turns::sorcery_timing(s, actor) {
        return Err(Error::Timing);
    }
    let o = s.state.objects.get(&source).ok_or(Error::Object)?;
    if o.zone != Zone::Battlefield || o.controller != actor {
        return Err(Error::IllegalObject);
    }
    let Definition::Class { levels, .. } = &defs[&o.card] else {
        return Err(Error::IllegalObject);
    };
    prohibitions::check_nonmana_activation(defs, s, source)?;
    let current = o.class_level.max(1);
    let level = levels
        .get(usize::from(current - 1))
        .ok_or(Error::IllegalObject)?;
    Ok((current.checked_add(1).ok_or(Error::Capacity)?, &level.cost))
}
impl Game<'_> {
    pub fn class_level_prompt(
        &self,
        actor: Player,
        source: ObjectId,
    ) -> Result<ClassLevelPrompt, Error> {
        self.class_level_prompt_for_payment(actor, source, false)
    }

    /// Describe the announcement before funding, even if the current pool is short.
    pub fn class_level_prompt_for_payment(
        &self,
        actor: Player,
        source: ObjectId,
        staged: bool,
    ) -> Result<ClassLevelPrompt, Error> {
        self.require_priority(actor)?;
        let (level, cost) = next_level(self.definitions, &self.snapshot, actor, source)?;
        let available = self.snapshot.mana[actor.index()];
        if !staged && !can_pay(cost, &available) {
            return Err(Error::Payment);
        }
        Ok(ClassLevelPrompt {
            actor,
            source,
            level,
            cost: cost.clone(),
            available,
        })
    }
}
pub(super) fn activate(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    payment: &[u16; 6],
) -> Result<(), Error> {
    let (level, cost) = next_level(defs, s, actor, source)?;
    let source_card = s.state.objects[&source].card.clone();
    mana_payment::spend(defs, s, actor, cost, payment)?;
    let object = ObjectId(s.state.next_id);
    s.state.next_id = s.state.next_id.checked_add(1).ok_or(Error::Capacity)?;
    s.stack.push(Spell {
        cost_choice: None,
        object,
        controller: actor,
        kind: SpellKind::Ability {
            source,
            source_card,
            instructions: vec![Instruction::SetClassLevel { level }],
        },
    });
    s.passes = 0;
    Ok(())
}
pub(super) fn gain(
    defs: &Definitions,
    s: &mut Snapshot,
    source: ObjectId,
    level: u8,
) -> Result<(), Error> {
    let Some(o) = s
        .state
        .objects
        .get_mut(&source)
        .filter(|o| o.zone == Zone::Battlefield)
    else {
        return Ok(());
    };
    if o.class_level == level {
        return Ok(());
    }
    o.class_level = level;
    let Definition::Class { levels, .. } = &defs[&o.card] else {
        return Ok(());
    };
    let effect = level
        .checked_sub(2)
        .and_then(|index| levels.get(usize::from(index)))
        .and_then(|l| l.on_gain.clone());
    if let Some(effect) = effect {
        let controller = o.controller;
        let source_card = o.card.clone();
        triggers::queue_targeted(s, source, source_card, controller, effect)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn defs() -> Definitions {
        Definitions::from([
            (
                "class".into(),
                Definition::Class {
                    cost: ManaCost::default(),
                    enter_triggers: vec![],
                    levels: vec![ClassLevel {
                        cost: ManaCost::default(),
                        on_gain: Some(Effect::ReturnGraveyardSpell),
                        cast_triggers: vec![],
                    }],
                },
            ),
            (
                "instant".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::Damage { amount: 1 },
                },
            ),
        ])
    }
    fn setup() -> Setup {
        Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                SetupObject {
                    card: "class".into(),
                    owner: A,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "instant".into(),
                    owner: A,
                    zone: Zone::Graveyard,
                },
                SetupObject {
                    card: "instant".into(),
                    owner: B,
                    zone: Zone::Graveyard,
                },
            ],
        }
    }
    fn activate(g: &mut Game<'_>) {
        g.act(
            A,
            &Action::GainClassLevel {
                source: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
    }
    fn pair(g: &mut Game<'_>) {
        for _ in 0..2 {
            g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
        }
    }
    #[test]
    fn source_zone_change_prevents_level_change_but_control_change_uses_new_trigger_controller() {
        let defs = defs();
        for leave in [false, true] {
            let mut g = Game::with_turns(&defs, &setup()).unwrap();
            activate(&mut g);
            if leave {
                let hand = g
                    .snapshot
                    .state
                    .move_object(ObjectId(1), Zone::Hand)
                    .unwrap();
                g.snapshot
                    .state
                    .move_object(hand, Zone::Battlefield)
                    .unwrap();
            } else {
                g.snapshot
                    .state
                    .objects
                    .get_mut(&ObjectId(1))
                    .unwrap()
                    .controller = B;
            }
            pair(&mut g);
            if leave {
                assert!(g.trigger_target_prompt(A).unwrap().is_none());
                assert!(
                    g.observe(A)
                        .state
                        .public_objects
                        .iter()
                        .all(|o| o.class_level == 1)
                );
            } else {
                assert_eq!(g.decision_actor(), Some(B));
                let p = g.trigger_target_prompt(B).unwrap().unwrap();
                assert_eq!(p.targets, vec![Target::Object(ObjectId(3))]);
                assert_eq!(p.ability.controller, B);
                g.act(
                    B,
                    &Action::ChooseTriggerTarget {
                        ability: p.ability.object,
                        target: Some(p.targets[0]),
                    },
                )
                .unwrap();
                pair(&mut g);
                assert_eq!(g.observe(B).state.own_hand.len(), 1);
            }
        }
    }
    #[test]
    fn graveyard_target_and_original_identity_are_revalidated_after_selection() {
        let defs = defs();
        for source_leaves in [false, true] {
            let mut g = Game::with_turns(&defs, &setup()).unwrap();
            activate(&mut g);
            pair(&mut g);
            let p = g.trigger_target_prompt(A).unwrap().unwrap();
            g.act(
                A,
                &Action::ChooseTriggerTarget {
                    ability: p.ability.object,
                    target: Some(Target::Object(ObjectId(2))),
                },
            )
            .unwrap();
            if source_leaves {
                g.snapshot
                    .state
                    .move_object(ObjectId(1), Zone::Hand)
                    .unwrap();
            } else {
                let exile = g
                    .snapshot
                    .state
                    .move_object(ObjectId(2), Zone::Exile)
                    .unwrap();
                g.snapshot
                    .state
                    .move_object(exile, Zone::Graveyard)
                    .unwrap();
            }
            pair(&mut g);
            assert_eq!(
                g.observe(A)
                    .state
                    .own_hand
                    .iter()
                    .filter(|o| o.card == "instant")
                    .count(),
                usize::from(source_leaves)
            );
        }
    }
    #[test]
    fn targeted_trigger_group_preserves_order_then_apnap_without_priority_between_targets() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        for controller in [B, A, A] {
            triggers::queue_targeted(
                &mut g.snapshot,
                ObjectId(1),
                "class".into(),
                controller,
                Effect::ReturnGraveyardSpell,
            )
            .unwrap();
        }
        triggers::prepare(&defs, &mut g.snapshot).unwrap();
        let p = g.trigger_prompt(A).unwrap().unwrap();
        let ids: Vec<_> = p.abilities.iter().rev().map(|t| t.object).collect();
        g.act(
            A,
            &Action::OrderTriggers {
                abilities: ids.clone(),
            },
        )
        .unwrap();
        for id in &ids {
            let before = g.snapshot().clone();
            assert!(g.act(A, &Action::Pass).is_err());
            assert_eq!(g.snapshot(), &before);
            assert_eq!(
                g.trigger_target_prompt(A).unwrap().unwrap().ability.object,
                *id
            );
            g.act(
                A,
                &Action::ChooseTriggerTarget {
                    ability: *id,
                    target: Some(Target::Object(ObjectId(2))),
                },
            )
            .unwrap();
        }
        let p = g.trigger_target_prompt(B).unwrap().unwrap();
        assert_eq!(
            g.observe(A)
                .stack
                .iter()
                .map(|t| t.object)
                .collect::<Vec<_>>(),
            ids
        );
        g.act(
            B,
            &Action::ChooseTriggerTarget {
                ability: p.ability.object,
                target: Some(Target::Object(ObjectId(3))),
            },
        )
        .unwrap();
        assert_eq!(
            g.observe(A)
                .stack
                .iter()
                .map(|t| t.controller)
                .collect::<Vec<_>>(),
            vec![A, A, B]
        );
        pair(&mut g);
        pair(&mut g);
        pair(&mut g); // The second A return has lost its target.
        assert_eq!(g.observe(A).state.own_hand.len(), 1);
        assert_eq!(g.observe(B).state.own_hand.len(), 1);
    }
    #[test]
    fn level_trigger_allocation_failure_rolls_back_level_and_resolution() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        activate(&mut g);
        g.act(A, &Action::Pass).unwrap();
        g.snapshot.state.next_id = u64::MAX;
        let before = g.snapshot().clone();
        assert_eq!(g.act(B, &Action::Pass), Err(Error::Capacity));
        assert_eq!(g.snapshot(), &before);
    }
    #[test]
    fn class_abilities_cannot_activate_at_instant_speed_or_out_of_turn() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        g.snapshot.turn.as_mut().unwrap().step = Step::Upkeep;
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                A,
                &Action::GainClassLevel {
                    source: ObjectId(1),
                    payment: [0; 6]
                }
            ),
            Err(Error::Timing)
        );
        assert_eq!(g.snapshot(), &before);
        g.snapshot.turn.as_mut().unwrap().step = Step::PrecombatMain;
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .controller = B;
        g.act(A, &Action::Pass).unwrap();
        assert_eq!(
            g.act(
                B,
                &Action::GainClassLevel {
                    source: ObjectId(1),
                    payment: [0; 6]
                }
            ),
            Err(Error::Timing)
        );
    }
}
