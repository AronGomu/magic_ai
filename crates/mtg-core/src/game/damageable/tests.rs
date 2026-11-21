//! Authored M03 domain tests. These are not upstream originals or card qualification.
use super::*;
use Player::{One as A, Two as B};
fn defs() -> Definitions {
    Definitions::from([
        (
            "walker".into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost::default(),
                loyalty: 4,
                static_abilities: Default::default(),
            },
        ),
        (
            "battle".into(),
            Definition::NonSiegeBattle {
                cost: ManaCost::default(),
                defense: 3,
            },
        ),
        (
            "creature".into(),
            Definition::Creature {
                cost: ManaCost::default(),
                additional_types: BTreeSet::new(),
                abilities: CreatureAbilities::default(),
                keywords: BTreeSet::new(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 3,
                },
            },
        ),
        (
            "bolt".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "heat".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::DamageToCreatureOrPlaneswalker {
                    amount: DamageAmount::Fixed(2),
                },
            },
        ),
        (
            "bounce".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
            },
        ),
    ])
}
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("bolt", A, Zone::Hand),
            ("heat", A, Zone::Hand),
            ("walker", B, Zone::Battlefield),
            ("battle", B, Zone::Battlefield),
            ("creature", B, Zone::Battlefield),
            ("bounce", B, Zone::Hand),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}
fn resolve(g: &mut Game<'_>) {
    let p = g.snapshot.state.priority;
    g.act(p, &Action::Pass).unwrap();
    g.act(p.opponent(), &Action::Pass).unwrap();
}
fn cast(g: &mut Game<'_>, actor: Player, spell: u64, target: Target) {
    g.act(
        actor,
        &Action::Cast {
            spell: ObjectId(spell),
            target,
            payment: [0; 6],
        },
    )
    .unwrap();
}
#[test]
fn target_sets_and_illegal_choices_are_atomic() {
    let d = defs();
    let mut g = Game::new(&d, &setup()).unwrap();
    let bolt = g.cast_prompt(A, ObjectId(1)).unwrap().targets;
    assert_eq!(bolt.len(), 5);
    for t in [
        Target::Player(A),
        Target::Player(B),
        Target::Object(ObjectId(3)),
        Target::Object(ObjectId(4)),
        Target::Object(ObjectId(5)),
    ] {
        assert!(bolt.contains(&t));
    }
    let heat = g.cast_prompt(A, ObjectId(2)).unwrap().targets;
    assert_eq!(heat.len(), 2);
    assert!(heat.contains(&Target::Object(ObjectId(3))));
    assert!(heat.contains(&Target::Object(ObjectId(5))));
    for target in [
        Target::Player(A),
        Target::Player(B),
        Target::Object(ObjectId(4)),
        Target::Object(ObjectId(99)),
    ] {
        let before = g.snapshot.clone();
        assert_eq!(
            g.act(
                A,
                &Action::Cast {
                    spell: ObjectId(2),
                    target,
                    payment: [0; 6]
                }
            ),
            Err(Error::Target)
        );
        assert_eq!(g.snapshot, before);
    }
}
#[test]
fn loyalty_and_defense_damage_have_public_counters_and_lethal_sbas() {
    for (target, kind, survives) in [
        (3, CounterKind::Loyalty, true),
        (4, CounterKind::Defense, false),
        (5, CounterKind::PlusOnePlusOne, false),
    ] {
        let d = defs();
        let mut g = Game::new(&d, &setup()).unwrap();
        cast(&mut g, A, 1, Target::Object(ObjectId(target)));
        resolve(&mut g);
        assert_eq!(
            g.snapshot.state.objects.contains_key(&ObjectId(target)),
            survives
        );
        if survives {
            assert_eq!(
                g.snapshot.state.objects[&ObjectId(target)].counters[&kind],
                1
            );
            assert!(!g.snapshot.damage.contains_key(&ObjectId(target)));
        } else {
            assert!(
                g.snapshot
                    .state
                    .objects
                    .values()
                    .any(|o| o.zone == Zone::Graveyard
                        && o.card == if target == 4 { "battle" } else { "creature" })
            );
        }
        assert_eq!(
            g.observe(A).state.public_objects,
            g.observe(B).state.public_objects
        );
    }
}
#[test]
fn heat_damages_walker_and_player_bolt_still_loses_life() {
    let d = defs();
    let mut g = Game::new(&d, &setup()).unwrap();
    cast(&mut g, A, 2, Target::Object(ObjectId(3)));
    resolve(&mut g);
    assert_eq!(
        g.snapshot.state.objects[&ObjectId(3)].counters[&CounterKind::Loyalty],
        2
    );
    cast(&mut g, A, 1, Target::Player(B));
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 17]);
}
#[test]
fn stale_zone_identity_fizzles_without_harming_returned_walker() {
    let d = defs();
    let mut initial = setup();
    // A owns/controls the walker; B's bounce must not draw in this test.
    initial.objects[2].owner = A;
    let mut g = Game::new(&d, &initial).unwrap();
    cast(&mut g, A, 1, Target::Object(ObjectId(3)));
    g.act(A, &Action::Pass).unwrap();
    cast(&mut g, B, 6, Target::Object(ObjectId(3)));
    resolve(&mut g);
    let returned = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "walker")
        .unwrap();
    let fresh = returned.id;
    assert_eq!(returned.zone, Zone::Hand);
    assert!(returned.counters.is_empty());
    assert_ne!(fresh, ObjectId(3));
    resolve(&mut g);
    assert_eq!(g.snapshot.state.objects[&fresh].zone, Zone::Hand);
    assert!(g.snapshot.damage.is_empty());
    assert!(g.snapshot.stack.is_empty());
    assert_eq!(g.snapshot.state.life, [20, 20]);
}
#[test]
fn entry_reinitializes_counters_and_signed_cost_is_atomic_and_defers_sba() {
    let d = defs();
    let mut g = Game::new(&d, &setup()).unwrap();
    let before = g.snapshot.state.clone();
    assert_eq!(
        pay_loyalty_cost(&d, &mut g.snapshot.state, ObjectId(3), -5),
        Err(Error::Payment)
    );
    assert_eq!(g.snapshot.state, before);
    assert_eq!(
        pay_loyalty_cost(&d, &mut g.snapshot.state, ObjectId(4), 1),
        Err(Error::IllegalObject)
    );
    pay_loyalty_cost(&d, &mut g.snapshot.state, ObjectId(3), 1).unwrap();
    pay_loyalty_cost(&d, &mut g.snapshot.state, ObjectId(3), -5).unwrap();
    assert!(g.snapshot.state.objects.contains_key(&ObjectId(3)));
    state_based_actions(&d, &mut g.snapshot).unwrap();
    assert!(!g.snapshot.state.objects.contains_key(&ObjectId(3)));
    let old = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "walker")
        .unwrap()
        .id;
    let fresh = entries::enter_battlefield(&d, &mut g.snapshot, old)
        .unwrap()
        .unwrap();
    assert_ne!(old, fresh);
    assert_eq!(
        g.snapshot.state.objects[&fresh].counters[&CounterKind::Loyalty],
        4
    );
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .all(|o| o.card != "walker" || o.zone == Zone::Battlefield)
    );
}
#[test]
fn real_permanent_cast_path_uses_sorcery_timing_and_intrinsic_counters() {
    let d = defs();
    for (card, kind, count) in [
        ("walker", CounterKind::Loyalty, 4),
        ("battle", CounterKind::Defense, 3),
    ] {
        let mut initial = setup();
        initial.objects[0].card = card.into();
        let mut g = Game::with_turns(&d, &initial).unwrap();
        assert!(
            g.priority_prompt(A)
                .unwrap()
                .untargeted_spells
                .contains(&ObjectId(1))
        );
        g.act(
            A,
            &Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        assert!(!legal_target(
            &d,
            &g.snapshot.state,
            Target::Object(g.snapshot.stack[0].object)
        ));
        resolve(&mut g);
        let o = g
            .snapshot
            .state
            .objects
            .values()
            .find(|o| o.card == card && o.controller == A && o.zone == Zone::Battlefield)
            .unwrap();
        assert_ne!(o.id, ObjectId(1));
        assert_eq!(o.counters[&kind], count);
        assert!(creature_stats(&d, &g.snapshot.state, o.id).is_none());
    }
}
#[test]
fn m01_shroud_applies_to_new_types_at_cast_and_resolution() {
    let mut d = defs();
    d.set_targeting_restrictions("battle", vec![TargetingRestriction::Shroud])
        .unwrap();
    let mut g = Game::new(&d, &setup()).unwrap();
    assert!(
        !g.cast_prompt(A, ObjectId(1))
            .unwrap()
            .targets
            .contains(&Target::Object(ObjectId(4)))
    );
    cast(&mut g, A, 1, Target::Object(ObjectId(3)));
    // Simulate an intervening continuous grant using M01's authoritative state.
    g.snapshot.targeting_grants.push(TargetingGrant {
        target: Target::Object(ObjectId(3)),
        restriction: TargetingRestriction::Shroud,
    });
    resolve(&mut g);
    assert_eq!(
        g.snapshot.state.objects[&ObjectId(3)].counters[&CounterKind::Loyalty],
        4
    );
}
#[test]
fn zero_counter_sbas_are_simultaneous_and_excess_damage_cannot_underflow() {
    let d = defs();
    let mut g = Game::new(&d, &setup()).unwrap();
    let damage_source = prevention::Source::object(&d, &g.snapshot, ObjectId(3));
    deal_damage(
        &d,
        &mut g.snapshot,
        &damage_source,
        Target::Object(ObjectId(3)),
        u32::MAX,
    )
    .unwrap();
    deal_damage(
        &d,
        &mut g.snapshot,
        &damage_source,
        Target::Object(ObjectId(4)),
        u32::MAX,
    )
    .unwrap();
    deal_damage(
        &d,
        &mut g.snapshot,
        &damage_source,
        Target::Object(ObjectId(5)),
        3,
    )
    .unwrap();
    assert!(g.snapshot.state.objects.contains_key(&ObjectId(3)));
    assert!(g.snapshot.state.objects.contains_key(&ObjectId(4)));
    state_based_actions(&d, &mut g.snapshot).unwrap();
    for id in [3, 4, 5] {
        assert!(!g.snapshot.state.objects.contains_key(&ObjectId(id)));
    }
    for card in ["walker", "battle", "creature"] {
        let o = g
            .snapshot
            .state
            .objects
            .values()
            .find(|o| o.card == card)
            .unwrap();
        assert_eq!(o.zone, Zone::Graveyard);
        assert!(o.counters.is_empty());
    }
}
