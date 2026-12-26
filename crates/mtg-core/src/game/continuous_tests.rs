use super::*;
use Player::{One as A, Two as B};
fn creature() -> Definition {
    Definition::Creature {
        cost: Default::default(),
        additional_types: Default::default(),
        keywords: Default::default(),
        abilities: Default::default(),
        stats: Stats::Fixed {
            power: 2,
            toughness: 2,
        },
    }
}
fn enchant() -> Definition {
    Definition::Enchantment {
        static_abilities: Default::default(),
        cost: Default::default(),
        enter_triggers: vec![],
        cast_triggers: vec![],
    }
}
fn targeted(changes: Vec<Change>, duration: Duration) -> Definition {
    Definition::TargetedSpell {
        cost: Default::default(),
        timing: SpellTiming::Instant,
        effect: Effect::ChangeCharacteristics {
            target_type: None,
            changes,
            duration,
        },
    }
}
fn setup(objects: Vec<(&str, Player, Zone)>) -> Setup {
    Setup {
        active: A,
        life: [20; 2],
        objects: objects
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .chain([A, B].into_iter().map(|owner| SetupObject {
                card: "Island".into(),
                owner,
                zone: Zone::Library,
            }))
            .collect(),
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn cast(g: &mut Game<'_>, id: u64, target: Option<u64>) {
    let actor = g.decision_actor().unwrap();
    let action = match target {
        Some(id2) => Action::Cast {
            spell: ObjectId(id),
            target: Target::Object(ObjectId(id2)),
            payment: [0; 6],
        },
        None => Action::CastSpell {
            spell: ObjectId(id),
            payment: [0; 6],
        },
    };
    g.act(actor, &action).unwrap();
    pair(g);
}
fn defs() -> Definitions {
    Definitions::from([
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        ("body".into(), creature()),
        ("first".into(), enchant()),
        ("second".into(), enchant()),
        (
            "erase".into(),
            targeted(vec![Change::RemoveAbilities], Duration::UntilCleanup),
        ),
        (
            "flight".into(),
            targeted(
                vec![Change::Ability("Flying".into())],
                Duration::UntilCleanup,
            ),
        ),
        (
            "bounce".into(),
            Definition::TargetedSpell {
                cost: Default::default(),
                timing: SpellTiming::Instant,
                effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
            },
        ),
    ])
}

#[test]
fn attached_effect_moves_to_the_new_recipient_at_its_new_timestamp() {
    let mut defs = defs();
    defs.insert(
        "aura".into(),
        Definition::Aura {
            cost: ManaCost::default(),
            enchant: Enchant::Permanent(CardType::Creature),
        },
    );
    defs.set_continuous_effects(
        "aura",
        vec![StaticEffect {
            selection: Selection::AttachedPermanent,
            changes: vec![Change::RemoveAbilities, Change::BaseStats(0, 2)],
        }],
    )
    .unwrap();
    defs.insert(
        "shape".into(),
        targeted(
            vec![Change::Ability("Flying".into()), Change::BaseStats(3, 3)],
            Duration::UntilCleanup,
        ),
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("aura", A, Zone::Hand),
            ("body", A, Zone::Battlefield),
            ("body", B, Zone::Battlefield),
            ("shape", A, Zone::Hand),
        ]),
    )
    .unwrap();
    let first = ObjectId(2);
    let second = ObjectId(3);
    assert!(!active(&defs, &g.snapshot.state));
    cast(&mut g, 1, Some(first.0));
    let aura = g
        .snapshot
        .state
        .objects
        .values()
        .find(|object| object.attached_to == Some(first))
        .unwrap()
        .id;
    assert_eq!(g.observe(A).characteristics[&first].stats, Some((0, 2)));
    let entered_at = g.snapshot.state.layers.objects[&aura].timestamp;
    cast(&mut g, 4, Some(second.0));
    g.snapshot
        .state
        .objects
        .get_mut(&second)
        .unwrap()
        .counters
        .insert(crate::CounterKind::PlusOnePlusOne, 1);
    let before = g.observe(A).characteristics;
    assert_eq!(before[&second].stats, Some((4, 4)));
    assert!(before[&second].abilities.contains("Flying"));

    assert!(attachments::attach(
        &defs,
        &mut g.snapshot,
        aura,
        second,
        attachments::Kind::Aura,
    ));
    refresh(&defs, &mut g.snapshot).unwrap();
    let reattached_at = g.snapshot.state.layers.objects[&aura].timestamp;
    assert!(reattached_at > entered_at);
    let after = g.observe(B).characteristics;
    assert_eq!(after[&first].stats, Some((2, 2)));
    assert!(after[&first].abilities.contains("printed"));
    assert_eq!(after[&second].stats, Some((1, 3)));
    assert!(after[&second].abilities.is_empty());

    assert!(attachments::attach(
        &defs,
        &mut g.snapshot,
        aura,
        second,
        attachments::Kind::Aura,
    ));
    refresh(&defs, &mut g.snapshot).unwrap();
    assert_eq!(
        g.snapshot.state.layers.objects[&aura].timestamp,
        reattached_at
    );
}

#[test]
fn printed_devoid_works_without_runtime_effects_and_follows_definition_metadata() {
    let mut source = defs();
    let Definition::Creature { cost, .. } = source.get_mut("body").unwrap() else {
        unreachable!();
    };
    cost.required[Mana::Blue.index()] = 1;
    assert_eq!(source.mark_devoid("unknown"), Err(Error::Object));
    source.mark_devoid("body").unwrap();

    let mut defs = Definitions::default();
    defs.extend_disjoint(&source).unwrap();
    let mut defs: Definitions =
        serde_json::from_slice(&serde_json::to_vec(&defs).unwrap()).unwrap();
    let game = Game::new(&defs, &setup(vec![("body", A, Zone::Hand)])).unwrap();
    let id = ObjectId(1);
    assert!(!active(&defs, &game.snapshot.state));
    assert_eq!(defs["body"].colors(), [Color::Blue].into());
    assert!(defs.colors("body").is_empty());
    assert!(colors(&defs, &game.snapshot.state, id).is_empty());
    let visible = game.observe(A).characteristics;
    assert!(visible[&id].colors.is_empty());
    assert!(visible[&id].abilities.contains(layers::DEVOID));
    assert!(!game.observe(B).characteristics.contains_key(&id));

    let original = defs["body"].clone();
    defs.insert("body".into(), original.clone());
    assert_eq!(defs.colors("body"), [Color::Blue].into());
    defs.mark_devoid("body").unwrap();
    defs.retain(|name, _| name != "body");
    assert!(!defs.has_devoid("body"));
    defs.insert("body".into(), original);
    defs.mark_devoid("body").unwrap();
    defs.remove("body");
    assert!(!defs.has_devoid("body"));
}

#[test]
fn cost_modifier_tracks_current_control_and_printed_abilities() {
    let mut defs = defs();
    defs.insert(
        "Refraction Coil".into(),
        Definition::Enchantment {
            static_abilities: [StaticAbility::ModifySpellCost {
                player: SpellCostPlayer::Controller,
                change: GenericCostChange::Reduce(3),
            }]
            .into(),
            cost: ManaCost::default(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    defs.insert(
        "Rewire Coil".into(),
        targeted(vec![Change::Control(A)], Duration::UntilCleanup),
    );
    let mut game = Game::with_turns(
        &defs,
        &setup(vec![
            ("Refraction Coil", B, Zone::Battlefield),
            ("Rewire Coil", A, Zone::Hand),
            ("erase", A, Zone::Hand),
        ]),
    )
    .unwrap();
    let cost = |game: &Game<'_>, viewer| {
        game.observe(viewer)
            .spell_cost_modifiers
            .spell_cost(
                "specimen",
                &ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                &[],
            )
            .unwrap()
            .generic
    };
    assert_eq!([cost(&game, A), cost(&game, B)], [2, 0]);
    cast(&mut game, 2, Some(1));
    assert_eq!([cost(&game, A), cost(&game, B)], [0, 2]);
    cast(&mut game, 3, Some(1));
    assert_eq!([cost(&game, A), cost(&game, B)], [2, 2]);
}

#[test]
fn runtime_discovers_type_dependency_in_both_timestamp_orders() {
    for reverse in [false, true] {
        let mut defs = defs();
        defs.set_continuous_effects(
            "first",
            vec![StaticEffect {
                selection: Selection::Matching {
                    zone: Zone::Battlefield,
                    card_type: Some(CardType::Artifact),
                    color: None,
                    controller: None,
                },
                changes: vec![
                    Change::AddTypesAndSubtypes {
                        types: [CardType::Creature].into(),
                        subtypes: Default::default(),
                    },
                    Change::BaseStats(3, 3),
                ],
            }],
        )
        .unwrap();
        defs.set_continuous_effects(
            "second",
            vec![StaticEffect {
                selection: Selection::Matching {
                    zone: Zone::Battlefield,
                    card_type: Some(CardType::Land),
                    color: None,
                    controller: None,
                },
                changes: vec![Change::Types {
                    add: [CardType::Artifact].into(),
                    remove: Default::default(),
                }],
            }],
        )
        .unwrap();
        let mut g = Game::with_turns(
            &defs,
            &setup(vec![
                ("Island", A, Zone::Battlefield),
                ("first", A, Zone::Hand),
                ("second", A, Zone::Hand),
            ]),
        )
        .unwrap();
        for id in if reverse { [3, 2] } else { [2, 3] } {
            cast(&mut g, id, None);
        }
        for actor in [A, B] {
            let v = g.observe(actor);
            let land = &v.characteristics[&ObjectId(1)];
            assert!(land.types.contains(&CardType::Artifact));
            assert!(land.types.contains(&CardType::Creature));
            assert_eq!(land.stats, Some((3, 3)));
        }
        // No semantic dependency or timestamp was supplied by the test/caller.
        let restored: Snapshot =
            serde_json::from_slice(&serde_json::to_vec(g.snapshot()).unwrap()).unwrap();
        let mut restored = Game {
            definitions: &defs,
            snapshot: restored,
        };
        assert_eq!(restored.observe(A), g.observe(A));
        restored.act(A, &Action::Pass).unwrap();
        g.act(A, &Action::Pass).unwrap();
        assert_eq!(restored.snapshot(), g.snapshot());
    }
}
#[test]
fn runtime_removes_static_ability_then_reapplies_resolving_grant() {
    let mut defs = defs();
    defs.set_continuous_effects(
        "first",
        vec![StaticEffect {
            selection: Selection::CreaturesYouControl,
            changes: vec![Change::Ability("Flying".into())],
        }],
    )
    .unwrap();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("body", A, Zone::Battlefield),
            ("first", A, Zone::Battlefield),
            ("erase", A, Zone::Hand),
            ("flight", A, Zone::Hand),
        ]),
    )
    .unwrap();
    assert!(characteristics::has_keyword(
        &defs,
        &g.snapshot.state,
        ObjectId(1),
        Keyword::Flying
    ));
    cast(&mut g, 3, Some(2));
    assert!(!characteristics::has_keyword(
        &defs,
        &g.snapshot.state,
        ObjectId(1),
        Keyword::Flying
    ));
    cast(&mut g, 4, Some(1));
    assert!(
        g.observe(A).characteristics[&ObjectId(1)]
            .abilities
            .contains("Flying")
    );
}
#[test]
fn source_lifetime_control_reverts_and_never_restores_readiness() {
    let mut defs = defs();
    defs.set_continuous_effects(
        "first",
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Creature),
                color: None,
                controller: None,
            },
            changes: vec![Change::Control(B)],
        }],
    )
    .unwrap();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("body", A, Zone::Battlefield),
            ("first", A, Zone::Hand),
            ("bounce", A, Zone::Hand),
        ]),
    )
    .unwrap();
    assert!(
        g.snapshot
            .turn
            .as_ref()
            .unwrap()
            .ready
            .contains(&ObjectId(1))
    );
    cast(&mut g, 2, None);
    let source = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "first")
        .unwrap()
        .id;
    assert_eq!(g.snapshot.state.objects[&ObjectId(1)].controller, B);
    assert!(g.snapshot.tap_unready.contains(&ObjectId(1)));
    cast(&mut g, 3, Some(source.0));
    assert_eq!(g.snapshot.state.objects[&ObjectId(1)].controller, A);
    assert!(
        !g.snapshot
            .turn
            .as_ref()
            .unwrap()
            .ready
            .contains(&ObjectId(1))
    );
    assert!(g.snapshot.tap_unready.contains(&ObjectId(1)));
    assert!(!g.snapshot.state.objects.contains_key(&source));
    // Returning the source is a fresh identity and receives fresh static timestamps.
    let returned = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "first")
        .unwrap()
        .id;
    cast(&mut g, returned.0, None);
    assert_eq!(g.snapshot.state.objects[&ObjectId(1)].controller, B);
}
#[test]
fn invalid_keyword_is_an_atomic_resolution_failure() {
    let mut defs = defs();
    defs.insert(
        "bad".into(),
        targeted(
            vec![Change::Ability("invented ability".into())],
            Duration::UntilCleanup,
        ),
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![("body", A, Zone::Battlefield), ("bad", A, Zone::Hand)]),
    )
    .unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(2),
            target: Target::Object(ObjectId(1)),
            payment: [0; 6],
        },
    )
    .unwrap();
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    let before = g.snapshot().clone();
    assert!(g.act(g.decision_actor().unwrap(), &Action::Pass).is_err());
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn runtime_clock_exhaustion_rolls_back_resolution() {
    let defs = defs();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("body", A, Zone::Battlefield),
            ("flight", A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(2),
            target: Target::Object(ObjectId(1)),
            payment: [0; 6],
        },
    )
    .unwrap();
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    g.snapshot.state.layers.clock = u64::MAX;
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(g.decision_actor().unwrap(), &Action::Pass),
        Err(Error::Capacity)
    );
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn graveyard_type_layers_feed_delirium_and_flow_state_conditions() {
    let mut defs = defs();
    defs.insert(
        "delirious".into(),
        Definition::Creature {
            cost: Default::default(),
            additional_types: Default::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            keywords: Default::default(),
            abilities: CreatureAbilities {
                conditional: Some(ConditionalCreatureEffect {
                    condition: Condition::ControllerGraveyardCardTypes { minimum: 4 },
                    power: 2,
                    toughness: 2,
                    keywords: [Keyword::Flying].into(),
                    attacks_if_able: true,
                }),
                ..Default::default()
            },
        },
    );
    defs.set_continuous_effects(
        "first",
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Zone::Graveyard,
                card_type: Some(CardType::Land),
                color: None,
                controller: None,
            },
            changes: vec![Change::Types {
                add: [CardType::Instant, CardType::Sorcery, CardType::Artifact].into(),
                remove: Default::default(),
            }],
        }],
    )
    .unwrap();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("delirious", A, Zone::Battlefield),
            ("Island", A, Zone::Graveyard),
            ("first", A, Zone::Hand),
            ("erase", A, Zone::Hand),
        ]),
    )
    .unwrap();
    let flow = Condition::ControllerGraveyardContains {
        types: [CardType::Instant, CardType::Sorcery].into(),
    };
    assert!(!flow.evaluate(&defs, &g.snapshot.state, A));
    assert_eq!(
        characteristics::creature_stats(&defs, &g.snapshot.state, ObjectId(1)),
        Some((1, 1))
    );
    cast(&mut g, 3, None);
    assert!(flow.evaluate(&defs, &g.snapshot.state, A));
    for actor in [A, B] {
        assert_eq!(
            g.observe(actor).characteristics[&ObjectId(1)].stats,
            Some((3, 3))
        );
    }
    assert!(characteristics::must_attack(
        &defs,
        &g.snapshot.state,
        ObjectId(1)
    ));
    cast(&mut g, 4, Some(1));
    assert_eq!(
        characteristics::creature_stats(&defs, &g.snapshot.state, ObjectId(1)),
        Some((1, 1))
    );
    assert!(!characteristics::must_attack(
        &defs,
        &g.snapshot.state,
        ObjectId(1)
    ));
}

#[test]
fn removing_supported_graveyard_cda_uses_zero_for_star() {
    let mut defs = defs();
    defs.insert(
        "star".into(),
        Definition::Creature {
            cost: Default::default(),
            additional_types: Default::default(),
            stats: Stats::GraveyardCardTypes {
                power_offset: 0,
                toughness_offset: 1,
                controller_only: false,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("star", A, Zone::Battlefield),
            ("Island", A, Zone::Graveyard),
            ("erase", A, Zone::Hand),
        ]),
    )
    .unwrap();
    assert_eq!(
        g.observe(A).characteristics[&ObjectId(1)].stats,
        Some((1, 2))
    );
    cast(&mut g, 3, Some(1));
    for actor in [A, B] {
        assert_eq!(
            g.observe(actor).characteristics[&ObjectId(1)].stats,
            Some((0, 1))
        );
    }
}

#[test]
fn dependency_probes_do_not_apply_a_hypothetical_overflowing_stat_order() {
    let mut defs = defs();
    for (name, changes) in [
        ("set", vec![Change::BaseStats(i32::MAX, i32::MAX)]),
        ("down", vec![Change::ModifyStats(-1, -1)]),
        ("up", vec![Change::ModifyStats(1, 1)]),
    ] {
        defs.insert(name.into(), targeted(changes, Duration::Indefinite));
    }
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("body", A, Zone::Battlefield),
            ("set", A, Zone::Hand),
            ("down", A, Zone::Hand),
            ("up", A, Zone::Hand),
        ]),
    )
    .unwrap();
    for id in [2, 3, 4] {
        cast(&mut g, id, Some(1));
    }
    assert_eq!(
        g.observe(A).characteristics[&ObjectId(1)].stats,
        Some((i32::MAX, i32::MAX))
    );
}

#[test]
fn non_battlefield_control_is_rejected_without_a_partial_projection() {
    let mut defs = defs();
    defs.insert(
        "bad control".into(),
        Definition::Spell {
            cost: Default::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::ContinuousEffect {
                selection: Selection::Matching {
                    zone: Zone::Hand,
                    card_type: None,
                    color: None,
                    controller: None,
                },
                changes: vec![Change::Control(B)],
                duration: Duration::Indefinite,
            }],
        },
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("body", A, Zone::Hand),
            ("bad control", A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(2),
            payment: [0; 6],
        },
    )
    .unwrap();
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    let before = g.snapshot().clone();
    assert!(
        matches!(g.act(g.decision_actor().unwrap(),&Action::Pass),Err(Error::Unsupported(message)) if message.contains("non-battlefield control"))
    );
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn legacy_mana_action_uses_current_abilities_and_animation_readiness() {
    let mut defs = defs();
    defs.insert(
        "animate".into(),
        targeted(
            vec![
                Change::AddTypesAndSubtypes {
                    types: [CardType::Creature].into(),
                    subtypes: Default::default(),
                },
                Change::BaseStats(2, 2),
            ],
            Duration::UntilCleanup,
        ),
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("Island", A, Zone::Hand),
            ("animate", A, Zone::Hand),
            ("flight", A, Zone::Hand),
            ("erase", A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(A, &Action::PlayLand { land: ObjectId(1) }).unwrap();
    let land = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Island" && o.zone == Zone::Battlefield)
        .unwrap()
        .id;
    cast(&mut g, 2, Some(land.0));
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(A, &Action::TapForMana { source: land }),
        Err(Error::IllegalObject)
    );
    assert_eq!(g.snapshot(), &before);
    drop(g);
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("Island", A, Zone::Battlefield),
            ("erase", A, Zone::Hand),
        ]),
    )
    .unwrap();
    cast(&mut g, 2, Some(1));
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::TapForMana {
                source: ObjectId(1)
            }
        ),
        Err(Error::IllegalObject)
    );
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn source_lifetime_already_ended_before_resolution_is_a_noop() {
    let mut defs = defs();
    defs.insert(
        "lifetime source".into(),
        Definition::Enchantment {
            cost: Default::default(),
            static_abilities: Default::default(),
            cast_triggers: vec![],
            enter_triggers: vec![TriggeredAbility {
                instructions: vec![Instruction::ContinuousEffect {
                    selection: Selection::Matching {
                        zone: Zone::Battlefield,
                        card_type: Some(CardType::Creature),
                        color: None,
                        controller: None,
                    },
                    changes: vec![Change::Control(B)],
                    duration: Duration::UntilSourceLeaves,
                }],
            }],
        },
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("body", A, Zone::Battlefield),
            ("lifetime source", A, Zone::Hand),
            ("bounce", A, Zone::Hand),
        ]),
    )
    .unwrap();
    cast(&mut g, 2, None);
    let source = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "lifetime source" && o.zone == Zone::Battlefield)
        .unwrap()
        .id;
    assert_eq!(g.snapshot.stack.len(), 1);
    cast(&mut g, 3, Some(source.0));
    assert!(!g.snapshot.state.objects.contains_key(&source));
    pair(&mut g);
    assert!(g.snapshot.stack.is_empty());
    for actor in [A, B] {
        assert_eq!(g.observe(actor).characteristics[&ObjectId(1)].controller, A);
    }
}
#[test]
fn runtime_reconsiders_dependencies_after_each_effect_in_a_loop() {
    let mut defs = defs();
    defs.insert(
        "artifact".into(),
        Definition::Artifact {
            cost: Default::default(),
            mana_ability: None,
            enter_triggers: vec![],
            static_abilities: Default::default(),
            ability: None,
        },
    );
    let mut body = creature();
    if let Definition::Creature {
        additional_types, ..
    } = &mut body
    {
        *additional_types = [CardType::Artifact, CardType::Land].into();
    }
    defs.insert("mixed".into(), body);
    let effects = [
        (CardType::Creature, CardType::Land, Some(CardType::Creature)),
        (CardType::Land, CardType::Artifact, None),
        (
            CardType::Artifact,
            CardType::Creature,
            Some(CardType::Artifact),
        ),
        (CardType::Artifact, CardType::Land, Some(CardType::Artifact)),
    ]
    .into_iter()
    .map(|(selector, add, remove)| {
        let mut changes = vec![Change::Types {
            add: [add].into(),
            remove: remove.into_iter().collect(),
        }];
        if add == CardType::Creature {
            changes.push(Change::BaseStats(3, 3));
        }
        StaticEffect {
            selection: Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(selector),
                color: None,
                controller: None,
            },
            changes,
        }
    })
    .collect();
    defs.set_continuous_effects("first", effects).unwrap();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("artifact", A, Zone::Battlefield),
            ("mixed", A, Zone::Battlefield),
            ("first", A, Zone::Hand),
        ]),
    )
    .unwrap();
    cast(&mut g, 3, None);
    // Initially effects 2/3 form a loop. Applying 2 changes dependencies:
    // the correct remaining order is 0,1,3, not the rest of the old cycle.
    for actor in [A, B] {
        for id in [ObjectId(1), ObjectId(2)] {
            assert_eq!(
                g.observe(actor).characteristics[&id].types,
                [CardType::Land].into()
            );
        }
    }
}

#[test]
fn stamp_ids_json_matches_btreemap_byte_for_byte() {
    for def_count in [0usize, 1, 2, 10, 12] {
        let mut expected = BTreeMap::new();
        expected.insert("conditional".to_string(), 11u64);
        expected.insert("equipment".to_string(), 12u64);
        expected.insert("anthem".to_string(), 13u64);
        expected.insert("adjustments".to_string(), 14u64);
        let mut definitions = Vec::with_capacity(def_count);
        for i in 0..def_count {
            let id = 100 + i as u64;
            expected.insert(format!("definition:{i}"), id);
            definitions.push(id);
        }
        let stamp_ids = StampIds {
            conditional: 11,
            equipment: 12,
            anthem: 13,
            adjustments: 14,
            definitions,
            extra: BTreeMap::new(),
        };
        let actual_json = serde_json::to_string(&stamp_ids).unwrap();
        let expected_json = serde_json::to_string(&expected).unwrap();
        assert_eq!(actual_json, expected_json, "mismatch for def_count={def_count}");
        let roundtrip: StampIds = serde_json::from_str(&actual_json).unwrap();
        assert_eq!(roundtrip, stamp_ids);
    }
}

#[test]
fn cache_matches_uncached_across_mutations_attachments_rollbacks_and_fast_pass() {
    let mut defs = defs();
    defs.insert(
        "moon".into(),
        Definition::Enchantment {
            cost: Default::default(),
            static_abilities: Default::default(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    defs.set_continuous_effects(
        "moon",
        vec![StaticEffect {
            selection: Selection::NonbasicLands,
            changes: vec![Change::SetBasicLandTypes([BasicLandType::Mountain].into())],
        }],
    )
    .unwrap();
    defs.insert(
        "dual".into(),
        Definition::TypedLand {
            types: [BasicLandType::Island, BasicLandType::Mountain].into(),
            life_for_untapped: None,
        },
    );
    defs.insert(
        "steal".into(),
        targeted(vec![Change::Control(B)], Duration::UntilCleanup),
    );
    defs.insert(
        "sword".into(),
        Definition::Equipment {
            cost: Default::default(),
            equip_cost: Default::default(),
            power: 2,
            toughness: 1,
            keywords: [Keyword::Flying].into(),
            cast_triggers: vec![],
        },
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            ("body", A, Zone::Battlefield),
            ("dual", A, Zone::Battlefield),
            ("sword", A, Zone::Battlefield),
            ("moon", A, Zone::Hand),
            ("bounce", A, Zone::Hand),
            ("steal", A, Zone::Hand),
            ("flight", A, Zone::Hand),
        ]),
    )
    .unwrap();
    let assert_cache_matches = |g: &Game<'_>, d: &Definitions| {
        let s = &g.snapshot.state;
        let sum = summary(d, s);
        assert_eq!(sum, compute_summary(d, s));
        if sum.active {
            let cached = evaluate_state_arc(d, s).unwrap();
            let fresh = evaluate_state_uncached(d, s, sum.any_devoid).unwrap();
            assert_eq!(*cached, fresh);
        }
    };

    // K=0 initial state, equipment attach, and temporary stat mutation.
    assert_cache_matches(&g, &defs);
    assert_eq!(g.observe(A).characteristics[&ObjectId(1)].stats, Some((2, 2)));
    g.act(
        A,
        &Action::Equip {
            source: ObjectId(3),
            target: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_cache_matches(&g, &defs);
    assert_eq!(g.observe(A).characteristics[&ObjectId(1)].stats, Some((4, 3)));
    assert!(g.observe(A).characteristics[&ObjectId(1)]
        .abilities
        .contains("Flying"));

    // Add continuous effect (Blood Moon).
    cast(&mut g, 4, None);
    let moon_id = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "moon" && o.zone == Zone::Battlefield)
        .unwrap()
        .id;
    assert_cache_matches(&g, &defs);
    assert_eq!(
        g.observe(A).characteristics[&ObjectId(2)].subtypes,
        ["Mountain".into()].into()
    );

    // 1st Action::Pass fast-path produces exact same snapshot as un-fast-pathed Pass.
    let mut unfast = Game {
        definitions: &defs,
        snapshot: g.snapshot.clone(),
    };
    unfast.snapshot.clear_settled_pass();
    g.act(A, &Action::Pass).unwrap();
    unfast.act(A, &Action::Pass).unwrap();
    assert_eq!(g.snapshot(), unfast.snapshot());
    assert_eq!(
        serde_json::to_vec(g.snapshot()).unwrap(),
        serde_json::to_vec(unfast.snapshot()).unwrap()
    );
    assert_cache_matches(&g, &defs);

    // Illegal action rollback preserves state and cache consistency.
    let before = g.snapshot.clone();
    assert!(g.act(A, &Action::Pass).is_err());
    assert_eq!(g.snapshot, before);
    assert_cache_matches(&g, &defs);

    // Clone divergence: mutating a clone must not corrupt the original cache.
    let mut cloned = g.snapshot.clone();
    cloned.state.objects.get_mut(&ObjectId(1)).unwrap().temporary_stats = [3, 3];
    assert_eq!(
        evaluate_state_arc(&defs, &g.snapshot.state).unwrap()[&ObjectId(1)].stats,
        Some((4, 3))
    );
    assert_eq!(
        evaluate_state_arc(&defs, &cloned.state).unwrap()[&ObjectId(1)].stats,
        Some((7, 6))
    );

    // Capacity error rollback leaves original snapshot and cache intact.
    g.act(B, &Action::Pass).unwrap(); // advance to BeginningCombat so A has priority again
    let before_cap = g.snapshot.clone();
    let mut cap_game = Game {
        definitions: &defs,
        snapshot: g.snapshot.clone(),
    };
    cap_game.snapshot.state.layers.clock = u64::MAX;
    assert_eq!(
        cap_game.act(
            A,
            &Action::Cast {
                spell: ObjectId(7),
                target: Target::Object(ObjectId(1)),
                payment: [0; 6],
            }
        ),
        Ok(())
    );
    cap_game.act(A, &Action::Pass).unwrap();
    let before_resolve = cap_game.snapshot.clone();
    assert_eq!(cap_game.act(B, &Action::Pass), Err(Error::Capacity));
    assert_eq!(cap_game.snapshot, before_resolve);
    assert_cache_matches(&cap_game, &defs);
    drop(cap_game);
    assert_eq!(g.snapshot, before_cap);

    // Control change + temporary UntilCleanup effect + zone change (bounce moon).
    cast(&mut g, 6, Some(1));
    assert_cache_matches(&g, &defs);
    assert_eq!(g.observe(A).characteristics[&ObjectId(1)].controller, B);

    cast(&mut g, 5, Some(moon_id.0));
    assert_cache_matches(&g, &defs);
    assert_eq!(
        g.observe(A).characteristics[&ObjectId(2)].subtypes,
        ["Island".into(), "Mountain".into()].into()
    );

    // Mutating Definitions invalidates EvalCache via DefsVersion.
    let state_only = g.snapshot.state.clone();
    let mut defs2 = defs.clone();
    assert_eq!(
        evaluate_state_arc(&defs2, &state_only).unwrap()[&ObjectId(1)].stats,
        Some((4, 3))
    );
    if let Definition::Creature { stats, .. } = defs2.get_mut("body").unwrap() {
        *stats = Stats::Fixed {
            power: 9,
            toughness: 9,
        };
    }
    assert_eq!(
        evaluate_state_arc(&defs2, &state_only).unwrap()[&ObjectId(1)].stats,
        Some((11, 10))
    );
}
