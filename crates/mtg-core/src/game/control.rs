//! Control changes preserve object identity and reset continuous-control readiness.
//! Resolved changes persist in the shared runtime; general control restrictions
//! remain outside this bounded validator.
use super::*;

pub(super) fn gain(s: &mut Snapshot, id: ObjectId, controller: Player) -> bool {
    gain_from(s, id, controller, id)
}
pub(super) fn gain_from(
    s: &mut Snapshot,
    id: ObjectId,
    controller: Player,
    source: ObjectId,
) -> bool {
    if s.state
        .objects
        .get(&id)
        .is_some_and(|o| o.zone == Zone::Battlefield)
        && continuous::record_control(s, source, id, controller).is_err()
    {
        return false;
    }
    materialize(s, id, controller)
}
pub(super) fn materialize(s: &mut Snapshot, id: ObjectId, controller: Player) -> bool {
    let Some(object) = s.state.objects.get(&id) else {
        return false;
    };
    if object.zone != Zone::Battlefield {
        return false;
    }
    if object.controller == controller {
        return true;
    }
    s.state.objects.get_mut(&id).unwrap().controller = controller;
    combat::remove_destination(s, id);
    s.tap_unready.insert(id);
    if let Some(turn) = s.turn.as_mut() {
        turn.ready.remove(&id);
        turn.combat.attackers.remove(&id);
        turn.combat.blockers.remove(&id);
        for attacker in turn.combat.attackers.values_mut() {
            attacker.blockers.retain(|b| *b != id);
        }
        for attackers in turn.combat.blockers.values_mut() {
            attackers.retain(|a| *a != id);
        }
    }
    true
}

pub(super) fn exchange(s: &mut Snapshot, first: ObjectId, second: ObjectId) -> bool {
    let Some(a) = s.state.objects.get(&first) else {
        return false;
    };
    let Some(b) = s.state.objects.get(&second) else {
        return false;
    };
    if a.zone != Zone::Battlefield || b.zone != Zone::Battlefield || a.controller == b.controller {
        return false;
    }
    let controllers = [a.controller, b.controller];
    let before = s.clone();
    if !gain_from(s, first, controllers[1], first) || !gain_from(s, second, controllers[0], first) {
        *s = before;
        return false;
    }
    true
}

/// Gilded Drake's resolution explicitly survives a missing/illegal target.
/// Sacrifice can only be performed by the permanent's current controller.
pub(super) fn exchange_or_sacrifice(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    source: ObjectId,
    target: Option<Target>,
) -> Result<(), Error> {
    if let Some(Target::Object(target)) = target
        && creature_stats(defs, &s.state, target).is_some()
        && s.state.objects[&target].controller != actor
        && exchange(s, source, target)
    {
        return Ok(());
    }
    sacrifice(defs, s, actor, source)
}

/// Sacrifice the specified battlefield identity if the actor still controls it.
pub(super) fn sacrifice(
    defs: &Definitions,
    s: &mut Snapshot,
    actor: Player,
    target: ObjectId,
) -> Result<(), Error> {
    if s.state
        .objects
        .get(&target)
        .is_some_and(|o| o.zone == Zone::Battlefield && o.controller == actor)
    {
        zones::move_object(defs, s, target, Zone::Graveyard)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{One as A, Two as B};
    fn defs() -> Definitions {
        Definitions::from([(
            "creature".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 3,
                    toughness: 3,
                },
                keywords: BTreeSet::new(),
                abilities: Default::default(),
            },
        )])
    }
    fn setup() -> Setup {
        Setup {
            active: A,
            life: [20, 20],
            objects: [A, B, A]
                .into_iter()
                .map(|owner| SetupObject {
                    card: "creature".into(),
                    owner,
                    zone: Zone::Battlefield,
                })
                .collect(),
        }
    }
    #[test]
    fn targeted_control_preserves_battlefield_identity_and_untaps_if_requested() {
        let target = ObjectId(2);
        let spell = ObjectId(4);
        for untap in [false, true] {
            let mut defs = defs();
            defs.insert(
                "control".into(),
                Definition::TargetedSpell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Sorcery,
                    effect: Effect::GainControlOfPermanent {
                        types: [CardType::Creature].into(),
                        untap,
                    },
                },
            );
            let mut setup = setup();
            setup.objects.push(SetupObject {
                card: "control".into(),
                owner: A,
                zone: Zone::Hand,
            });
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            game.snapshot.state.objects.get_mut(&target).unwrap().tapped = true;
            game.act(
                A,
                &Action::Cast {
                    spell,
                    target: Target::Object(target),
                    payment: [0; 6],
                },
            )
            .unwrap();
            assert!(game.snapshot.state.objects[&target].tapped);
            game.act(A, &Action::Pass).unwrap();
            game.act(B, &Action::Pass).unwrap();
            let object = &game.snapshot.state.objects[&target];
            assert_eq!(
                (object.zone, object.owner, object.controller),
                (Zone::Battlefield, B, A)
            );
            assert_eq!(object.tapped, !untap);
            assert!(game.snapshot.tap_unready.contains(&target));
        }
    }

    #[test]
    fn exchange_preserves_identity_and_marks_but_removes_readiness_and_combat() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let a = ObjectId(1);
        let b = ObjectId(2);
        g.snapshot
            .state
            .add_permanent_counters(a, crate::CounterKind::PlusOnePlusOne, 2)
            .unwrap();
        g.snapshot.state.objects.get_mut(&a).unwrap().tapped = true;
        g.snapshot
            .state
            .objects
            .get_mut(&a)
            .unwrap()
            .temporary_stats = [1, 2];
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(3))
            .unwrap()
            .attached_to = Some(a);
        g.snapshot.damage.insert(a, 1);
        g.snapshot.deathtouch_damage.insert(b);
        let turn = g.snapshot.turn.as_mut().unwrap();
        turn.combat.attackers.insert(
            a,
            combat::AttackState {
                blocked: true,
                blockers: [b].into(),
                ..Default::default()
            },
        );
        turn.combat.blockers.insert(b, [a].into());
        assert!(exchange(&mut g.snapshot, a, b));
        let state = &g.snapshot.state;
        assert_eq!(state.objects[&a].controller, B);
        assert_eq!(state.objects[&a].owner, A);
        assert_eq!(state.objects[&b].controller, A);
        assert_eq!(state.objects[&b].owner, B);
        assert!(state.objects[&a].tapped);
        let persisted = serde_json::to_value(&state.layers).unwrap();
        assert_eq!(persisted["effects"].as_array().unwrap().len(), 2);
        for effect in persisted["effects"].as_array().unwrap() {
            // Both halves of the exchange are caused by the same source, not
            // by the permanent whose controller is being changed.
            assert_eq!(effect["source"], serde_json::json!(a));
        }
        assert_eq!(state.objects[&a].temporary_stats, [1, 2]);
        assert_eq!(
            state.objects[&a].counters[&crate::CounterKind::PlusOnePlusOne],
            2
        );
        assert_eq!(state.objects[&ObjectId(3)].attached_to, Some(a));
        assert_eq!(g.snapshot.damage[&a], 1);
        assert!(g.snapshot.deathtouch_damage.contains(&b));
        let turn = g.snapshot.turn.as_ref().unwrap();
        assert!(!turn.ready.contains(&a));
        assert!(!turn.ready.contains(&b));
        assert!(turn.combat.attackers.is_empty());
        assert!(turn.combat.blockers.is_empty());
    }
    #[test]
    fn gaining_control_back_does_not_restore_summoning_readiness() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let a = ObjectId(1);
        let b = ObjectId(2);
        assert!(
            combat::attack_prompt(&defs, &g.snapshot)
                .candidates
                .contains(&a)
        );
        assert!(exchange(&mut g.snapshot, a, b));
        assert!(exchange(&mut g.snapshot, a, b));
        assert_eq!(g.snapshot.state.objects[&a].controller, A);
        assert!(
            !combat::attack_prompt(&defs, &g.snapshot)
                .candidates
                .contains(&a)
        );
    }
    #[test]
    fn exchange_is_all_or_nothing_and_cannot_sacrifice_another_players_permanent() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let a = ObjectId(1);
        let b = ObjectId(2);
        for target in [ObjectId(3), ObjectId(99)] {
            let before = g.snapshot.clone();
            assert!(!exchange(&mut g.snapshot, a, target));
            assert_eq!(g.snapshot, before);
        }
        // The old trigger controller has lost its source; it cannot sacrifice it.
        assert!(exchange(&mut g.snapshot, a, b));
        let before = g.snapshot.clone();
        exchange_or_sacrifice(&defs, &mut g.snapshot, A, a, None).unwrap();
        assert_eq!(g.snapshot, before);
    }
    #[test]
    fn returning_source_is_a_new_object_and_is_not_exchanged_or_sacrificed() {
        let defs = defs();
        let mut g = Game::with_turns(&defs, &setup()).unwrap();
        let old = ObjectId(1);
        let target = ObjectId(2);
        let hand = g.snapshot.state.move_object(old, Zone::Hand).unwrap();
        let returned = g
            .snapshot
            .state
            .move_object(hand, Zone::Battlefield)
            .unwrap();
        exchange_or_sacrifice(&defs, &mut g.snapshot, A, old, Some(Target::Object(target)))
            .unwrap();
        assert_eq!(g.snapshot.state.objects[&returned].controller, A);
        assert_eq!(g.snapshot.state.objects[&target].controller, B);
        exchange_or_sacrifice(
            &defs,
            &mut g.snapshot,
            A,
            returned,
            Some(Target::Object(ObjectId(3))),
        )
        .unwrap();
        assert!(!g.snapshot.state.objects.contains_key(&returned));
        assert!(
            g.snapshot
                .state
                .objects
                .values()
                .any(|o| o.owner == A && o.zone == Zone::Graveyard)
        );
    }
}
