//! Authored M02 cases. No original-method translation credit.
use super::*;
use Player::{One as A, Two as B};

fn definitions(effect: Effect) -> Definitions {
    Definitions::from([
        (
            "damage".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "counter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect,
            },
        ),
        (
            "grant".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::SpellsCantBeCounteredUntilEndOfTurn],
            },
        ),
    ])
}
fn game(defs: &Definitions) -> Game<'_> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                SetupObject {
                    card: "damage".into(),
                    owner: A,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "counter".into(),
                    owner: B,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "grant".into(),
                    owner: A,
                    zone: Zone::Hand,
                },
            ],
        },
    )
    .unwrap()
}
fn pass_pair(g: &mut Game<'_>) {
    let actor = g.snapshot.state.priority;
    g.act(actor, &Action::Pass).unwrap();
    g.act(actor.opponent(), &Action::Pass).unwrap();
}
fn cast_damage(g: &mut Game<'_>) -> ObjectId {
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Player(B),
            payment: [0; 6],
        },
    )
    .unwrap();
    g.snapshot.stack.last().unwrap().object
}
fn cast_counter(g: &mut Game<'_>, target: ObjectId) {
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: ObjectId(2),
            target: Target::Object(target),
            payment: [0; 6],
        },
    )
    .unwrap();
}
#[test]
fn ordinary_counter_and_exile_regression_and_prohibited_outcomes() {
    for effect in [
        Effect::Counter,
        Effect::CounterNoncreatureAndExile,
        Effect::CounterIfColor { color: Color::Red },
        Effect::CounterTriggeredOrColorless,
    ] {
        for protected in [false, true] {
            let defs = definitions(effect.clone());
            let mut g = game(&defs);
            let target = cast_damage(&mut g);
            if protected {
                grant_until_cleanup(&mut g.snapshot, A);
            }
            // The prohibition never changes the legal-target predicate.
            assert!(effect_target(
                &defs,
                &g.snapshot,
                &effect,
                Target::Object(target)
            ));
            cast_counter(&mut g, target);
            pass_pair(&mut g);
            // The test damage fixture is colorless: red-conditional counter does nothing.
            let survives = protected || matches!(effect, Effect::CounterIfColor { .. });
            assert_eq!(
                g.snapshot.stack.iter().any(|s| s.object == target),
                survives
            );
            if survives {
                pass_pair(&mut g);
                assert_eq!(g.snapshot.state.life, [20, 17]);
            } else {
                assert_eq!(
                    g.snapshot
                        .state
                        .objects
                        .values()
                        .find(|o| o.card == "damage")
                        .unwrap()
                        .zone,
                    if effect == Effect::CounterNoncreatureAndExile {
                        Zone::Exile
                    } else {
                        Zone::Graveyard
                    }
                );
                assert_eq!(g.snapshot.state.life, [20, 20]);
            }
        }
    }
}
#[test]
fn grant_resolves_after_counter_cast_and_protects_existing_spell() {
    let defs = definitions(Effect::Counter);
    let mut g = game(&defs);
    let target = cast_damage(&mut g);
    cast_counter(&mut g, target);
    g.act(B, &Action::Pass).unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass_pair(&mut g);
    assert_eq!(g.observe(A).uncounterable_players, BTreeSet::from([A]));
    assert_eq!(
        g.observe(A).uncounterable_players,
        g.observe(B).uncounterable_players
    );
    pass_pair(&mut g);
    assert_eq!(g.snapshot.stack[0].object, target);
    pass_pair(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 17]);
}
#[test]
fn future_spells_duplicate_grants_and_cleanup() {
    let defs = definitions(Effect::Counter);
    let mut g = game(&defs);
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass_pair(&mut g);
    grant_until_cleanup(&mut g.snapshot, A);
    assert_eq!(g.snapshot.uncounterable_players.len(), 1);
    let target = cast_damage(&mut g);
    cast_counter(&mut g, target);
    pass_pair(&mut g);
    pass_pair(&mut g);
    g.snapshot.turn.as_mut().unwrap().step = Step::End;
    pass_pair(&mut g);
    assert!(g.observe(A).uncounterable_players.is_empty());
    assert!(g.snapshot.uncounterable_players.is_empty());
}
#[test]
fn current_stack_controller_not_owner_or_underlying_card_controller() {
    let defs = definitions(Effect::Counter);
    let mut g = game(&defs);
    let target = cast_damage(&mut g);
    grant_until_cleanup(&mut g.snapshot, A);
    g.snapshot
        .state
        .objects
        .get_mut(&target)
        .unwrap()
        .controller = B;
    assert!(!permits(&defs, &g.snapshot, &g.snapshot.stack[0]));
    g.snapshot.stack[0].controller = B;
    assert!(permits(&defs, &g.snapshot, &g.snapshot.stack[0]));
    grant_until_cleanup(&mut g.snapshot, B);
    assert!(!permits(&defs, &g.snapshot, &g.snapshot.stack[0]));
    counter_target(
        &defs,
        &mut g.snapshot,
        Target::Object(target),
        &Effect::Counter,
    )
    .unwrap();
    assert_eq!(g.snapshot.stack.len(), 1);
    g.snapshot.uncounterable_players.clear();
    counter_target(
        &defs,
        &mut g.snapshot,
        Target::Object(target),
        &Effect::Counter,
    )
    .unwrap();
    assert!(g.snapshot.stack.is_empty());
}
#[test]
fn graveyard_limit_uses_the_live_stack_controller_in_both_checks() {
    let effect = Effect::CounterSpellByControllerGraveyardSize;
    let mut defs = definitions(effect.clone());
    defs.insert(
        "damage".into(),
        Definition::Instant {
            cost: ManaCost {
                generic: 1,
                ..Default::default()
            },
            effect: Effect::Damage { amount: 3 },
        },
    );
    let mut g = game(&defs);
    g.snapshot.mana[A.index()][Mana::Colorless.index()] = 1;
    g.snapshot
        .state
        .insert("grant".into(), B, Zone::Graveyard)
        .unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Player(B),
            payment: [0, 0, 0, 0, 0, 1],
        },
    )
    .unwrap();
    let target = g.snapshot.stack[0].object;
    let source = targeting::Source::spell(&defs, &g.snapshot, B, ObjectId(2));
    let candidate = |s: &Snapshot| spell_target(&defs, s, &source, &effect, Target::Object(target));
    assert!(!candidate(&g.snapshot));
    g.snapshot.stack[0].controller = B;
    assert!(candidate(&g.snapshot));
    cast_counter(&mut g, target);

    g.snapshot.stack[0].controller = A;
    pass_pair(&mut g);
    assert_eq!(g.snapshot.stack[0].object, target);
    pass_pair(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 17]);
}

#[test]
fn abilities_are_not_spells_even_for_protected_controller() {
    let defs = definitions(Effect::CounterAbility);
    let mut g = game(&defs);
    let id = ObjectId(90);
    g.snapshot.stack.push(Spell {
        cost_choice: None,
        object: id,
        controller: A,
        kind: SpellKind::TriggeredAbility {
            source: ObjectId(1),
            source_card: "damage".into(),
            instructions: vec![],
        },
    });
    grant_until_cleanup(&mut g.snapshot, A);
    assert!(effect_target(
        &defs,
        &g.snapshot,
        &Effect::CounterAbility,
        Target::Object(id)
    ));
    counter_target(
        &defs,
        &mut g.snapshot,
        Target::Object(id),
        &Effect::CounterAbility,
    )
    .unwrap();
    assert!(g.snapshot.stack.is_empty());
}
#[test]
fn conditional_payment_rejection_is_atomic_decline_cannot_counter_and_extra_effect_runs() {
    for additional in [false, true] {
        let mut defs = definitions(Effect::CounterUnlessPay { amount: 1 });
        if additional {
            defs.insert(
                "counter".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: vec![
                        Instruction::CounterUnlessPay {
                            target: ObjectId(4),
                            amount: 1,
                        },
                        Instruction::GainLife { amount: 2 },
                    ],
                },
            );
        }
        for protected in [false, true] {
            for pay in [false, true] {
                let mut g = game(&defs);
                let target = cast_damage(&mut g);
                if protected {
                    grant_until_cleanup(&mut g.snapshot, A);
                }
                if additional {
                    g.act(A, &Action::Pass).unwrap();
                    g.act(
                        B,
                        &Action::CastSpell {
                            spell: ObjectId(2),
                            payment: [0; 6],
                        },
                    )
                    .unwrap();
                } else {
                    cast_counter(&mut g, target);
                }
                pass_pair(&mut g);
                assert!(matches!(
                    g.resolution_prompt(A).unwrap(),
                    Some(ResolutionPrompt::PayMana { .. })
                ));
                let before = g.snapshot.clone();
                let views = [g.observe(A), g.observe(B)];
                assert!(
                    g.act(
                        A,
                        &Action::Resolve {
                            choice: ResolutionChoice::PayMana {
                                payment: Some([0; 6]),
                            }
                        }
                    )
                    .is_err()
                );
                assert_eq!(g.snapshot, before);
                assert_eq!([g.observe(A), g.observe(B)], views);
                g.snapshot.mana[A.index()][0] = 1;
                g.act(
                    A,
                    &Action::Resolve {
                        choice: ResolutionChoice::PayMana {
                            payment: pay.then_some([1, 0, 0, 0, 0, 0]),
                        },
                    },
                )
                .unwrap();
                assert_eq!(g.snapshot.mana[A.index()][0], u16::from(!pay));
                assert_eq!(
                    g.snapshot.state.life,
                    [20, if additional { 22 } else { 20 }]
                );
                assert_eq!(
                    g.snapshot.stack.iter().any(|s| s.object == target),
                    protected || pay
                );
            }
        }
    }
}

#[test]
fn snapshot_and_view_round_trip_with_and_without_prohibition() {
    let defs = definitions(Effect::Counter);
    let mut g = game(&defs);
    for protected in [false, true] {
        if protected {
            grant_until_cleanup(&mut g.snapshot, A);
        }
        let bytes = serde_json::to_string(&g.snapshot).unwrap();
        assert_eq!(bytes.contains("uncounterable_players"), protected);
        assert_eq!(
            serde_json::from_str::<Snapshot>(&bytes).unwrap(),
            g.snapshot
        );
        let view = g.observe(A);
        let bytes = serde_json::to_string(&view).unwrap();
        assert_eq!(bytes.contains("uncounterable_players"), protected);
        assert_eq!(serde_json::from_str::<View>(&bytes).unwrap(), view);
    }
}
#[test]
fn matching_color_counter_respects_prohibition() {
    let mut defs = definitions(Effect::CounterIfColor { color: Color::Red });
    defs.insert(
        "damage".into(),
        Definition::Instant {
            cost: ManaCost {
                required: [0, 0, 0, 1, 0, 0],
                ..Default::default()
            },
            effect: Effect::Damage { amount: 3 },
        },
    );
    for protected in [false, true] {
        let mut g = game(&defs);
        g.snapshot.mana[A.index()][3] = 1;
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Player(B),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        let target = g.snapshot.stack[0].object;
        if protected {
            grant_until_cleanup(&mut g.snapshot, A);
        }
        cast_counter(&mut g, target);
        pass_pair(&mut g);
        assert_eq!(
            g.snapshot.stack.iter().any(|s| s.object == target),
            protected
        );
    }
}
#[test]
fn future_copy_uses_its_own_controller_and_can_still_resolve() {
    let defs = definitions(Effect::Counter);
    let mut g = game(&defs);
    let target = cast_damage(&mut g);
    let original = Spell {
        cost_choice: None,
        object: target,
        controller: A,
        kind: SpellKind::ReplicatedTargeted {
            target: Target::Player(B),
            effect: Effect::Damage { amount: 3 },
            replicate_count: 0,
        },
    };
    grant_until_cleanup(&mut g.snapshot, A);
    for actor in [A, B] {
        stack_copy::copy_single(&defs, &mut g.snapshot, actor, &original, "damage", None).unwrap();
        let copy = g.snapshot.stack.last().unwrap().object;
        assert!(g.snapshot.state.objects[&copy].spell_copy);
        assert!(effect_target(
            &defs,
            &g.snapshot,
            &Effect::Counter,
            Target::Object(copy)
        ));
        counter_target(
            &defs,
            &mut g.snapshot,
            Target::Object(copy),
            &Effect::CounterNoncreatureAndExile,
        )
        .unwrap();
        assert_eq!(
            g.snapshot.stack.iter().any(|s| s.object == copy),
            actor == A
        );
        if actor == A {
            pass_pair(&mut g);
            assert_eq!(g.snapshot.state.life, [20, 17]);
        }
    }
}
#[test]
fn grant_is_not_effective_before_resolution_and_invalid_target_preserves_it() {
    let defs = definitions(Effect::Counter);
    let mut g = game(&defs);
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    let grant_spell = g.snapshot.stack[0].object;
    cast_counter(&mut g, grant_spell);
    pass_pair(&mut g);
    assert!(g.snapshot.stack.is_empty());
    assert!(g.snapshot.uncounterable_players.is_empty());

    let mut g = game(&defs);
    let target = cast_damage(&mut g);
    grant_until_cleanup(&mut g.snapshot, A);
    g.act(A, &Action::Pass).unwrap();
    let before = g.snapshot.clone();
    assert!(
        g.act(
            B,
            &Action::Cast {
                spell: ObjectId(2),
                target: Target::Object(ObjectId(3)),
                payment: [0; 6],
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot, before);
    g.act(
        B,
        &Action::Cast {
            spell: ObjectId(2),
            target: Target::Object(target),
            payment: [0; 6],
        },
    )
    .unwrap();
}
