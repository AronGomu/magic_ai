use super::*;
use Player::{One as A, Two as B};
use continuous::{Selection, StaticEffect};

fn watcher(types: BTreeSet<CardType>, controller: EntryController, another: bool) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 1,
        },
        keywords: BTreeSet::new(),
        abilities: CreatureAbilities {
            draw_watchers: vec![],
            entry_watchers: vec![EntryWatcher {
                types,
                controller,
                another,
                ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
            }],
            ..Default::default()
        },
    }
}
fn game<'a>(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects: objects
                .iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: (*card).into(),
                    owner: *owner,
                    zone: *zone,
                })
                .collect(),
        },
    )
    .unwrap()
}

#[test]
fn land_entry_threshold_excludes_other_simultaneous_entrants() {
    let defs = Definitions::from([
        (
            "threshold land".into(),
            Definition::TriggeredLand {
                types: [BasicLandType::Island].into(),
                enters_tapped: false,
                enter_triggers: vec![],
                enters_tapped_unless: Some(LandTypeCount {
                    types: [BasicLandType::Island].into(),
                    minimum: 3,
                }),
                untapped_triggers: vec![EntryTrigger::Instructions(vec![Instruction::Draw {
                    count: 1,
                }])],
            },
        ),
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
    ]);
    for preexisting in [2, 3] {
        for order in [[ObjectId(1), ObjectId(2)], [ObjectId(2), ObjectId(1)]] {
            let mut objects =
                [("threshold land", A, Zone::Hand), ("Island", A, Zone::Hand)].to_vec();
            objects.extend((0..preexisting).map(|_| ("Island", A, Zone::Battlefield)));
            let mut g = game(&defs, &objects);
            let entrants = enter_batch(&defs, &mut g.snapshot, &order).unwrap();
            let land_id = entrants[usize::from(order[0] != ObjectId(1))];
            let land = &g.snapshot.state.objects[&land_id];
            assert_eq!(land.tapped, preexisting < 3);
            assert_eq!(
                g.snapshot.waiting_triggers.len(),
                usize::from(preexisting >= 3)
            );
        }
    }
}

#[test]
fn simultaneous_newcomers_see_one_another_and_a_new_suppressor_sees_the_whole_batch() {
    let defs = Definitions::from([
        (
            "watcher".into(),
            watcher([CardType::Creature].into(), EntryController::Any, true),
        ),
        (
            "suppressor".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
                keywords: BTreeSet::new(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::SuppressCreatureEntryTriggers].into(),
                    ..Default::default()
                },
            },
        ),
    ]);
    for order in [
        [ObjectId(1), ObjectId(2), ObjectId(3)],
        [ObjectId(3), ObjectId(2), ObjectId(1)],
    ] {
        for suppress in [false, true] {
            let mut g = game(
                &defs,
                &[
                    ("watcher", A, Zone::Hand),
                    ("watcher", B, Zone::Hand),
                    (
                        if suppress { "suppressor" } else { "watcher" },
                        A,
                        Zone::Hand,
                    ),
                ],
            );
            enter_batch(&defs, &mut g.snapshot, &order).unwrap();
            let triggers = &g.snapshot.waiting_triggers;
            assert_eq!(triggers.len(), if suppress { 0 } else { 6 });
            if !suppress {
                assert_eq!(triggers.iter().filter(|t| t.controller == A).count(), 4);
                assert_eq!(triggers.iter().filter(|t| t.controller == B).count(), 2);
                for o in g.snapshot.state.objects.values() {
                    assert_eq!(
                        triggers
                            .iter()
                            .filter(|t| t.kind.source() == Some(o.id))
                            .count(),
                        2
                    );
                }
            }
        }
    }
}

#[test]
fn simultaneous_modifier_counts_entry_triggers_from_the_committed_battlefield() {
    let mut newcomer = watcher([CardType::Creature].into(), EntryController::Any, true);
    let Definition::Creature { abilities, .. } = &mut newcomer else {
        unreachable!();
    };
    abilities
        .enter_triggers
        .push(EntryTrigger::Instructions(vec![Instruction::GainLife {
            amount: 2,
        }]));
    let modifier = |static_abilities| Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities,
        ability: None,
    };
    let mut defs = Definitions::from([
        ("Newcomer".into(), newcomer),
        (
            "Resonator".into(),
            modifier(
                [
                    StaticAbility::AdditionalEntryTrigger {
                        entrant_type: Some(CardType::Creature),
                        controller: EntryController::You,
                    },
                    StaticAbility::AdditionalEntryTrigger {
                        entrant_type: Some(CardType::Land),
                        controller: EntryController::Any,
                    },
                ]
                .into(),
            ),
        ),
        (
            "Silencer".into(),
            modifier([StaticAbility::SuppressCreatureEntryTriggers].into()),
        ),
        ("Blanket".into(), Definition::BasicLand { mana: Mana::Blue }),
    ]);
    defs.set_continuous_effects(
        "Blanket",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Artifact),
                color: None,
                controller: Some(B),
            },
            changes: vec![layers::Change::RemoveAbilities],
        }],
    )
    .unwrap();
    for (extra, expected) in [(None, [2, 4]), (Some(4), [0, 0]), (Some(5), [2, 2])] {
        for order in [[1, 2, 3], [3, 2, 1]] {
            let mut g = game(
                &defs,
                &[
                    ("Newcomer", A, Zone::Hand),
                    ("Newcomer", B, Zone::Hand),
                    ("Resonator", A, Zone::Hand),
                    ("Silencer", A, Zone::Hand),
                    ("Blanket", A, Zone::Hand),
                ],
            );
            // The entering modifier's controller differs from its owner.
            g.snapshot
                .state
                .objects
                .get_mut(&ObjectId(3))
                .unwrap()
                .controller = B;
            let batch: Vec<_> = order.into_iter().chain(extra).map(ObjectId).collect();
            let entered = enter_batch(&defs, &mut g.snapshot, &batch).unwrap();
            let resonator = entered[order.iter().position(|id| *id == 3).unwrap()];
            zones::move_object(&defs, &mut g.snapshot, resonator, Zone::Graveyard).unwrap();
            for player in [A, B] {
                let mut amounts: Vec<_> = g
                    .snapshot
                    .waiting_triggers
                    .iter()
                    .filter(|t| t.controller == player)
                    .map(|t| match &t.kind {
                        SpellKind::TriggeredAbility { instructions, .. } => {
                            let [Instruction::GainLife { amount }] = instructions.as_slice() else {
                                panic!("unexpected instructions");
                            };
                            *amount
                        }
                        _ => panic!("unexpected trigger"),
                    })
                    .collect();
                amounts.sort_unstable();
                let copies = expected[player.index()] / 2;
                assert_eq!(amounts, [vec![1; copies], vec![2; copies]].concat());
            }
        }
    }
}

#[test]
fn a_simultaneous_artifact_watcher_uses_the_committed_battlefield() {
    let lamp = |static_abilities| Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities,
        ability: None,
    };
    let mut defs = Definitions::from([
        ("observer".into(), lamp(Default::default())),
        (
            "silencer".into(),
            lamp([StaticAbility::SuppressCreatureEntryTriggers].into()),
        ),
        (
            "blanket".into(),
            Definition::BasicLand { mana: Mana::Green },
        ),
        (
            "creature".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: Default::default(),
            },
        ),
    ]);
    defs.set_battlefield_watchers(
        "observer",
        BattlefieldWatchers {
            entry: vec![EntryWatcher {
                types: [CardType::Creature].into(),
                controller: EntryController::Opponent,
                another: true,
                ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
            }],
            ..Default::default()
        },
    )
    .unwrap();
    defs.set_continuous_effects(
        "blanket",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Artifact),
                color: None,
                controller: Some(B),
            },
            changes: vec![layers::Change::RemoveAbilities],
        }],
    )
    .unwrap();
    for (batch, blanket, expected) in [
        (vec![ObjectId(1), ObjectId(2)], Zone::Hand, 1),
        (vec![ObjectId(1), ObjectId(2), ObjectId(3)], Zone::Hand, 0),
        (vec![ObjectId(1), ObjectId(2)], Zone::Battlefield, 0),
    ] {
        let mut g = game(
            &defs,
            &[
                ("creature", A, Zone::Hand),
                ("observer", B, Zone::Hand),
                ("silencer", A, Zone::Hand),
                ("blanket", A, blanket),
            ],
        );
        let moved = enter_batch(&defs, &mut g.snapshot, &batch).unwrap();
        let waiting = &g.snapshot.waiting_triggers;
        assert_eq!(waiting.len(), expected);
        if let Some(trigger) = waiting.first() {
            assert_eq!(trigger.kind.source(), Some(moved[1]));
            assert_eq!(trigger.controller, B);
            assert_ne!(trigger.kind.source(), Some(ObjectId(2)));
        }
    }
}

#[test]
fn suppression_uses_event_type_and_watchers_filter_current_controller() {
    for filter in [
        EntryController::Any,
        EntryController::You,
        EntryController::Opponent,
    ] {
        for event_controller in [A, B] {
            for kind in [CardType::Land, CardType::Artifact, CardType::Creature] {
                for suppressor in [
                    StaticAbility::SuppressCreatureEntryTriggers,
                    StaticAbility::SuppressArtifactAndCreatureEntryTriggers,
                ] {
                    let entering = match kind {
                        CardType::Land => Definition::BasicLand { mana: Mana::Green },
                        CardType::Artifact => Definition::Artifact {
                            mana_ability: None,
                            cost: ManaCost::default(),
                            static_abilities: BTreeSet::new(),
                            enter_triggers: vec![],
                            ability: None,
                        },
                        _ => Definition::Creature {
                            additional_types: Default::default(),
                            cost: ManaCost::default(),
                            stats: Stats::Fixed {
                                power: 1,
                                toughness: 1,
                            },
                            keywords: BTreeSet::new(),
                            abilities: Default::default(),
                        },
                    };
                    let defs = Definitions::from([
                        ("watcher".into(), watcher([kind].into(), filter, true)),
                        ("entering".into(), entering),
                        (
                            "suppressor".into(),
                            Definition::Artifact {
                                mana_ability: None,
                                cost: ManaCost::default(),
                                static_abilities: [suppressor.clone()].into(),
                                enter_triggers: vec![],
                                ability: None,
                            },
                        ),
                    ]);
                    let mut g = game(
                        &defs,
                        &[
                            ("watcher", A, Zone::Battlefield),
                            ("entering", event_controller, Zone::Hand),
                            ("suppressor", B, Zone::Battlefield),
                        ],
                    );
                    // Controller is deliberately different from owner.
                    g.snapshot
                        .state
                        .objects
                        .get_mut(&ObjectId(1))
                        .unwrap()
                        .controller = B;
                    enter_battlefield(&defs, &mut g.snapshot, ObjectId(2)).unwrap();
                    let suppressed = kind == CardType::Creature
                        || (kind == CardType::Artifact
                            && suppressor
                                == StaticAbility::SuppressArtifactAndCreatureEntryTriggers);
                    let matches = match filter {
                        EntryController::Any => true,
                        EntryController::You => event_controller == B,
                        EntryController::Opponent => event_controller != B,
                    };
                    assert_eq!(
                        g.snapshot.waiting_triggers.len(),
                        usize::from(matches && !suppressed)
                    );
                    assert!(
                        g.snapshot
                            .waiting_triggers
                            .iter()
                            .all(|t| t.controller == B)
                    );
                }
            }
        }
    }
}

#[test]
fn life_gain_overflow_rejects_the_whole_resolving_action() {
    let defs = Definitions::from([(
        "gain".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![
                Instruction::GainLife { amount: 1 },
                Instruction::GainLife { amount: 1 },
            ],
        },
    )]);
    let mut g = game(&defs, &[("gain", A, Zone::Hand)]);
    g.snapshot.state.life[0] = i32::MAX - 1;
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    g.act(A, &Action::Pass).unwrap();
    let before = g.snapshot.clone();
    assert_eq!(g.act(B, &Action::Pass), Err(Error::Capacity));
    assert_eq!(g.snapshot, before);
}

#[test]
fn entry_exile_can_preempt_devour_and_reexiles_a_fresh_identity() {
    let mut devourer = watcher(Default::default(), EntryController::Any, false);
    let Definition::Creature { abilities, .. } = &mut devourer else {
        unreachable!()
    };
    abilities
        .static_abilities
        .insert(StaticAbility::Devour { multiplier: 1 });
    let blocker = Definition::Enchantment {
        cost: ManaCost::default(),
        static_abilities: [StaticAbility::ExileUncastCreatureEntry].into(),
        enter_triggers: vec![],
        cast_triggers: vec![],
    };
    let defs = Definitions::from([("entrant".into(), devourer), ("blocker".into(), blocker)]);
    for devour_first in [false, true] {
        let mut g = game(
            &defs,
            &[
                ("blocker", B, Zone::Battlefield),
                ("entrant", A, Zone::Exile),
                ("entrant", A, Zone::Battlefield),
            ],
        );
        let before = g.snapshot.clone();
        let Err(Error::ReplacementRequired(prompt)) =
            enter_battlefield(&defs, &mut g.snapshot, ObjectId(2))
        else {
            panic!("expected entry replacement");
        };
        assert_eq!(g.snapshot, before);
        assert_eq!(prompt.actor, A);
        assert_eq!(prompt.effects.len(), 2);
        let effect = prompt.effects[usize::from(devour_first)].id;
        g.snapshot
            .zone_decisions
            .push_back(zones::Decision::Replacement {
                prompt: *prompt,
                effect,
            });
        if devour_first {
            g.snapshot
                .zone_decisions
                .push_back(zones::Decision::Devour {
                    prompt: DevourPrompt {
                        actor: A,
                        source: Some(ObjectId(2)),
                        card: "entrant".into(),
                        multiplier: 1,
                        candidates: vec![ObjectId(3)],
                    },
                    creatures: vec![ObjectId(3)],
                });
        }
        let fresh = enter_battlefield(&defs, &mut g.snapshot, ObjectId(2))
            .unwrap()
            .unwrap();
        assert_ne!(fresh, ObjectId(2));
        assert_eq!(g.snapshot.state.objects[&fresh].zone, Zone::Exile);
        assert!(!g.snapshot.state.objects.contains_key(&ObjectId(2)));
        assert_eq!(
            g.snapshot.state.objects.contains_key(&ObjectId(3)),
            !devour_first
        );
        assert!(g.snapshot.waiting_triggers.is_empty());
    }
}

#[test]
fn entry_uses_prospective_land_abilities_and_ignores_simultaneous_new_sources() {
    use continuous::{Selection, StaticEffect};
    use layers::Change;
    let land = Definition::TriggeredLand {
        types: [BasicLandType::Island].into(),
        enters_tapped: true,
        enter_triggers: vec![],
        enters_tapped_unless: None,
        untapped_triggers: vec![],
    };
    let terrain = Definition::Enchantment {
        cost: ManaCost::default(),
        static_abilities: [StaticAbility::PermanentsEnterTapped {
            card_type: Some(CardType::Land),
            controller: EntryController::Any,
        }]
        .into(),
        enter_triggers: vec![],
        cast_triggers: vec![],
    };
    let mut defs = Definitions::from([
        ("land".into(), land),
        ("terrain".into(), terrain),
        (
            "blanket".into(),
            Definition::BasicLand { mana: Mana::Green },
        ),
    ]);
    defs.set_continuous_effects(
        "blanket",
        vec![StaticEffect {
            selection: Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Land),
                color: None,
                controller: Some(A),
            },
            changes: vec![Change::RemoveAbilities],
        }],
    )
    .unwrap();
    let mut g = game(
        &defs,
        &[
            ("blanket", B, Zone::Battlefield),
            ("land", A, Zone::Hand),
            ("terrain", B, Zone::Hand),
            ("land", A, Zone::Hand),
        ],
    );
    let newcomers = enter_batch(&defs, &mut g.snapshot, &[ObjectId(2), ObjectId(3)]).unwrap();
    assert!(!g.snapshot.state.objects[&newcomers[0]].tapped);
    let later = enter_battlefield(&defs, &mut g.snapshot, ObjectId(4))
        .unwrap()
        .unwrap();
    assert!(g.snapshot.state.objects[&later].tapped);
}

#[test]
fn simultaneous_entry_orders_replacement_choices_by_player_before_committing() {
    let defs = Definitions::from([
        ("land".into(), Definition::BasicLand { mana: Mana::Green }),
        (
            "terrain".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::PermanentsEnterTapped {
                    card_type: None,
                    controller: EntryController::Any,
                }]
                .into(),
                cast_triggers: vec![],
                enter_triggers: vec![],
            },
        ),
    ]);
    let mut g = game(
        &defs,
        &[
            ("terrain", B, Zone::Battlefield),
            ("terrain", A, Zone::Battlefield),
            ("land", B, Zone::Hand),
            ("land", A, Zone::Hand),
        ],
    );
    let ids = [ObjectId(3), ObjectId(4)];
    let mut decisions = vec![];
    for (actor, object) in [(A, ids[1]), (B, ids[0])] {
        g.snapshot.zone_decisions = decisions.clone().into();
        let Err(Error::ReplacementRequired(prompt)) = enter_batch(&defs, &mut g.snapshot, &ids)
        else {
            panic!("expected a replacement choice");
        };
        assert_eq!(prompt.actor, actor);
        assert_eq!(
            prompt.event,
            ReplacementEvent::Zone {
                object,
                from: Zone::Hand,
                destination: Zone::Battlefield,
            }
        );
        assert!(
            ids.iter()
                .all(|id| g.snapshot.state.objects[id].zone == Zone::Hand)
        );
        let effect = prompt.effects[0].id;
        decisions.push(zones::Decision::Replacement {
            prompt: *prompt,
            effect,
        });
    }
    g.snapshot.zone_decisions = decisions.into();
    let entered = enter_batch(&defs, &mut g.snapshot, &ids).unwrap();
    for (id, owner) in entered.into_iter().zip([B, A]) {
        let object = &g.snapshot.state.objects[&id];
        assert_eq!(
            (object.owner, object.zone, object.tapped),
            (owner, Zone::Battlefield, true)
        );
    }
}

#[test]
fn copy_uses_effective_printed_values_and_projects_them_before_rechecking_abilities() {
    use continuous::{Selection, StaticEffect};
    use layers::Change;

    let mut definitions = Definitions::from([
        (
            "Wax Press".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::MayEnterAsCopy {
                    template_type: CardType::Creature,
                }]
                .into(),
                ability: None,
            },
        ),
        (
            "Silt Walker".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 3,
                },
                keywords: [Keyword::Vigilance].into(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::Devour { multiplier: 1 }].into(),
                    ..Default::default()
                },
            },
        ),
        (
            "Quiet Field".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
    ]);
    definitions
        .set_continuous_effects(
            "Quiet Field",
            vec![StaticEffect {
                selection: Selection::Matching {
                    zone: Zone::Battlefield,
                    card_type: Some(CardType::Creature),
                    color: None,
                    controller: Some(A),
                },
                changes: vec![Change::RemoveAbilities],
            }],
        )
        .unwrap();

    let mut g = game(
        &definitions,
        &[
            ("Silt Walker", B, Zone::Battlefield),
            ("Silt Walker", A, Zone::Battlefield),
            ("Quiet Field", B, Zone::Battlefield),
            ("Wax Press", A, Zone::Hand),
            ("Wax Press", A, Zone::Hand),
        ],
    );
    let original = ObjectId(1);
    g.snapshot
        .state
        .add_permanent_counters(original, crate::CounterKind::PlusOnePlusOne, 4)
        .unwrap();
    g.snapshot.state.objects.get_mut(&original).unwrap().tapped = true;
    g.snapshot
        .state
        .objects
        .get_mut(&original)
        .unwrap()
        .added_subtypes
        .insert("Robot".into());
    continuous::refresh(&definitions, &mut g.snapshot).unwrap();

    let mut template = original;
    for spell in [ObjectId(4), ObjectId(5)] {
        g.act(
            A,
            &Action::CastSpell {
                spell,
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::Pass).unwrap();
        let prompt = g.replacement_prompt(A).unwrap().unwrap();
        let ReplacementEvent::EntryCopy { entry_copy, .. } = prompt.event else {
            panic!("copy prompt")
        };
        assert!(entry_copy.contains(&template));
        g.act(
            A,
            &Action::ChooseEntryCopy {
                template: Some(template),
            },
        )
        .unwrap();
        assert!(g.resolution_prompt(A).unwrap().is_none());
        let view = g.observe(A);
        let copy = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.uncopied_face.as_deref() == Some("Wax Press"))
            .max_by_key(|o| o.id)
            .unwrap();
        let value = &view.characteristics[&copy.id];
        assert!(!copy.tapped && copy.counters.is_empty());
        assert_eq!(value.stats, Some((2, 3)));
        assert_eq!(value.types, [CardType::Creature].into());
        assert!(!value.subtypes.contains("Robot") && value.abilities.is_empty());
        assert_eq!(copy.card, "Silt Walker");
        template = copy.id;
    }
    let fresh =
        zones::move_object(&definitions, &mut g.snapshot, template, Zone::Graveyard).unwrap();
    assert_ne!(fresh, template);
    assert_eq!(g.snapshot.state.objects[&fresh].card, "Wax Press");
    assert_eq!(g.snapshot.state.objects[&fresh].uncopied_face, None);
}

#[test]
fn creation_uses_only_existing_sources_with_current_abilities() {
    let double = StaticAbility::ReplaceTokenCreation {
        controller: EntryController::You,
        replacement: TokenCreationReplacement::Double,
    };
    let mut defs = Definitions::from([
        (
            "Bud".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: Default::default(),
                subtypes: Default::default(),
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    static_abilities: [double.clone()].into(),
                    ..Default::default()
                },
            },
        ),
        (
            "Seed Frame".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
                static_abilities: [double].into(),
            },
        ),
        (
            "Mute Field".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
        (
            "Visitor".into(),
            watcher([CardType::Land].into(), EntryController::Any, true),
        ),
    ]);
    defs.set_continuous_effects(
        "Mute Field",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Artifact),
                color: None,
                controller: None,
            },
            changes: vec![layers::Change::RemoveAbilities],
        }],
    )
    .unwrap();
    let mut g = game(
        &defs,
        &[
            ("Seed Frame", A, Zone::Battlefield),
            ("Mute Field", B, Zone::Battlefield),
            ("Visitor", A, Zone::Hand),
        ],
    );

    // The disabled Frame contributes nothing and the new Bud can only
    // contribute to later creation events.
    assert_eq!(
        create_tokens(&defs, &mut g.snapshot, A, "Bud".into(), 1)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        create_tokens(&defs, &mut g.snapshot, A, "Bud".into(), 1)
            .unwrap()
            .len(),
        2
    );
    let before = g.snapshot.clone();
    assert!(
        create_tokens(&defs, &mut g.snapshot, A, "Bud".into(), 0)
            .unwrap()
            .is_empty()
    );
    assert_eq!(g.snapshot, before);
    let entered = enter_battlefield(&defs, &mut g.snapshot, ObjectId(3))
        .unwrap()
        .unwrap();
    assert!(!g.snapshot.state.objects[&entered].token);
    assert_eq!(
        g.snapshot
            .state
            .objects
            .values()
            .filter(|o| o.token)
            .count(),
        3
    );
}

#[test]
fn creation_count_overflow_is_rejected_before_entry() {
    let defs = Definitions::from([(
        "Seed Frame".into(),
        Definition::Artifact {
            cost: ManaCost::default(),
            mana_ability: None,
            enter_triggers: vec![],
            ability: None,
            static_abilities: [StaticAbility::ReplaceTokenCreation {
                controller: EntryController::Any,
                replacement: TokenCreationReplacement::Double,
            }]
            .into(),
        },
    )]);
    let mut g = game(&defs, &[("Seed Frame", A, Zone::Battlefield)]);
    let before = g.snapshot.clone();
    assert_eq!(
        replace_creation(&defs, &mut g.snapshot, B, "Bud", u16::MAX),
        Err(Error::Capacity)
    );
    assert_eq!(g.snapshot, before);
}

#[test]
fn simultaneously_entering_artifact_suppresses_both_seats_even_if_the_next_sba_removes_it() {
    let artifact = |static_abilities| Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        static_abilities,
        ability: None,
    };
    let mut defs = Definitions::from([
        (
            "silencer".into(),
            artifact([StaticAbility::SuppressCreatureEntryTriggers].into()),
        ),
        ("inert".into(), artifact(Default::default())),
        (
            "entrant".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: Default::default(),
                abilities: CreatureAbilities {
                    enter_triggers: vec![EntryTrigger::Instructions(vec![Instruction::GainLife {
                        amount: 2,
                    }])],
                    ..Default::default()
                },
            },
        ),
        (
            "observer".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
                static_abilities: Default::default(),
            },
        ),
        ("land".into(), Definition::BasicLand { mana: Mana::Green }),
    ]);
    defs.set_battlefield_watchers(
        "observer",
        BattlefieldWatchers {
            entry: vec![
                EntryWatcher {
                    types: [CardType::Creature].into(),
                    controller: EntryController::Any,
                    another: true,
                    ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 3 }]),
                },
                EntryWatcher {
                    types: [CardType::Land].into(),
                    controller: EntryController::Any,
                    another: true,
                    ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 4 }]),
                },
            ],
            ..Default::default()
        },
    )
    .unwrap();
    // Animate the artifact as a 0/0. The batch is detected before the ensuing
    // SBA removes it, so its suppression should never be applied retroactively.
    defs.set_continuous_effects(
        "observer",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Artifact),
                color: None,
                controller: None,
            },
            changes: vec![
                layers::Change::Types {
                    add: [CardType::Creature].into(),
                    remove: Default::default(),
                },
                layers::Change::BaseStats(0, 0),
            ],
        }],
    )
    .unwrap();
    for (artifact, expected) in [("inert", vec![2, 2, 3, 3, 3, 4]), ("silencer", vec![4])] {
        for order in [[1, 2, 3, 4], [4, 3, 2, 1]] {
            let mut g = game(
                &defs,
                &[
                    (artifact, B, Zone::Hand),
                    ("entrant", A, Zone::Hand),
                    ("entrant", B, Zone::Hand),
                    ("land", A, Zone::Hand),
                    ("observer", A, Zone::Battlefield),
                ],
            );
            let moved = enter_batch(&defs, &mut g.snapshot, &order.map(ObjectId)).unwrap();
            let artifact_id = moved[order.iter().position(|id| *id == 1).unwrap()];
            assert_eq!(
                g.snapshot.state.objects[&artifact_id].zone,
                Zone::Battlefield
            );
            let waiting = g.snapshot.waiting_triggers.clone();
            let mut amounts: Vec<_> = waiting
                .iter()
                .map(|trigger| {
                    let SpellKind::TriggeredAbility { instructions, .. } = &trigger.kind else {
                        panic!("unexpected trigger");
                    };
                    let [Instruction::GainLife { amount }] = instructions.as_slice() else {
                        panic!("unexpected instructions");
                    };
                    *amount
                })
                .collect();
            amounts.sort_unstable();
            assert_eq!(amounts, expected);
            state_based_actions(&defs, &mut g.snapshot).unwrap();
            assert!(!g.snapshot.state.objects.contains_key(&artifact_id));
            assert!(
                g.snapshot
                    .state
                    .objects
                    .values()
                    .any(|o| o.card == artifact && o.zone == Zone::Graveyard)
            );
            assert_eq!(g.snapshot.waiting_triggers, waiting);
        }
    }
}

fn subtype_choice_definitions() -> Definitions {
    let mut engineer = watcher(Default::default(), EntryController::Any, true);
    let Definition::Creature {
        stats, abilities, ..
    } = &mut engineer
    else {
        unreachable!();
    };
    *stats = Stats::Fixed {
        power: 2,
        toughness: 2,
    };
    *abilities = CreatureAbilities {
        static_abilities: [StaticAbility::ChooseCreatureTypeOnEntry].into(),
        ..Default::default()
    };
    let mut defs = Definitions::from([("Engineer".into(), engineer)]);
    defs.set_creature_subtypes("Engineer", ["Carrier".into()])
        .unwrap();
    defs.set_continuous_effects(
        "Engineer",
        vec![StaticEffect {
            selection: Selection::OpposingCreaturesOfChosenType,
            changes: vec![layers::Change::ModifyStats(-1, -1)],
        }],
    )
    .unwrap();
    defs
}

#[test]
fn simultaneous_creature_type_choices_commit_only_after_apnap_planning() {
    let defs = subtype_choice_definitions();
    let mut g = game(
        &defs,
        &[
            ("Engineer", B, Zone::Graveyard),
            ("Engineer", A, Zone::Graveyard),
        ],
    );
    let ids = [ObjectId(1), ObjectId(2)];
    let mut journal = vec![];
    let pre_entry = g.snapshot.state.clone();
    for (actor, index, choice) in [(A, 1, "Carrier"), (B, 0, "Elf")] {
        g.snapshot.zone_decisions = journal.clone().into();
        let Err(Error::ReplacementRequired(prompt)) = enter_batch(&defs, &mut g.snapshot, &ids)
        else {
            panic!("expected an as-enters type choice");
        };
        assert_eq!(prompt.actor, actor);
        assert_eq!(prompt.effects[0].id.source, ids[index]);
        assert_eq!(
            prompt.event,
            ReplacementEvent::EntryCreatureType {
                creature_type_entry: index
            }
        );
        assert_eq!(g.snapshot.state, pre_entry);
        journal.push(zones::Decision::CreatureType {
            prompt: *prompt,
            creature_type: choice.into(),
        });
    }
    // The actual transaction stores the same journal in its pending snapshot.
    let serialized = serde_json::to_vec(&journal).unwrap();
    assert_eq!(
        serde_json::from_slice::<Vec<zones::Decision>>(&serialized).unwrap(),
        journal
    );
    g.snapshot.zone_decisions = journal.into();
    let entered = enter_batch(&defs, &mut g.snapshot, &ids).unwrap();
    for (id, who, choice, size) in [(entered[0], B, "Elf", 1), (entered[1], A, "Carrier", 2)] {
        let object = &g.snapshot.state.objects[&id];
        assert_eq!(object.controller, who);
        assert_eq!(object.chosen_creature_type.as_deref(), Some(choice));
        assert_eq!(
            continuous::current(&defs, &g.snapshot.state, id)
                .unwrap()
                .stats,
            Some((size, size))
        );
    }
}

#[test]
fn creature_type_choice_follows_entry_control_and_projected_abilities() {
    let mut defs = subtype_choice_definitions();
    for (name, static_abilities) in [
        (
            "Claim",
            [StaticAbility::ControlOpponentCreatureEntry].into(),
        ),
        ("Silence", Default::default()),
    ] {
        defs.insert(
            name.into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities,
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
    }
    defs.set_continuous_effects(
        "Silence",
        vec![StaticEffect {
            selection: Selection::CreaturesYouControl,
            changes: vec![layers::Change::RemoveAbilities],
        }],
    )
    .unwrap();
    for suppress in [false, true] {
        let mut objects = vec![("Engineer", A, Zone::Hand), ("Claim", B, Zone::Battlefield)];
        if suppress {
            objects.push(("Silence", B, Zone::Battlefield));
        }
        let mut g = game(&defs, &objects);
        g.act(
            A,
            &Action::CastCreature {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        g.act(A, &Action::Pass).unwrap();
        g.act(B, &Action::Pass).unwrap();
        if suppress {
            assert!(g.replacement_prompt(B).unwrap().is_none());
        } else {
            let pending = g.replacement_prompt(B).unwrap().unwrap();
            assert!(matches!(
                pending.event,
                ReplacementEvent::EntryCreatureType { .. }
            ));
            assert_eq!(g.replacement_prompt(A), Err(Error::Priority));
            g.act(
                B,
                &Action::ChooseCreatureType {
                    creature_type: "Elf".into(),
                },
            )
            .unwrap();
        }
        let view = g.observe(B);
        let actual = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Engineer")
            .unwrap();
        assert_eq!(
            (actual.zone, actual.owner, actual.controller),
            (Zone::Battlefield, A, B)
        );
        assert_eq!(
            actual.chosen_creature_type.as_deref(),
            (!suppress).then_some("Elf")
        );
    }
}
