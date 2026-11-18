use super::*;
use Player::{One as A, Two as B};
use PlayerCounterKind::Rad;

fn creature() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 2,
            toughness: 2,
        },
        keywords: BTreeSet::new(),
        abilities: Default::default(),
    }
}
fn definitions() -> Definitions {
    Definitions::from([
        ("creature".into(), creature()),
        ("land".into(), Definition::BasicLand { mana: Mana::Green }),
    ])
}
fn game<'a>(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20; 2],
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
fn pass(g: &mut Game<'_>) {
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
}
fn enter_main(g: &mut Game<'_>, active: Player, step: Step) {
    g.snapshot.active = active;
    g.snapshot.state.priority = active;
    g.snapshot.turn.as_mut().unwrap().step = step;
    pass(g);
    pass(g);
    assert_eq!(g.snapshot.turn.as_ref().unwrap().step, Step::PrecombatMain);
}

#[test]
fn counters_are_public_normalized_and_overflow_is_atomic() {
    let mut s = State::default();
    let original = serde_json::to_value(&s).unwrap();
    assert!(original.get("player_counters").is_none());
    s.add_player_counters(A, Rad, 0).unwrap();
    assert_eq!(original, serde_json::to_value(&s).unwrap());
    s.add_player_counters(A, Rad, u32::MAX).unwrap();
    s.add_player_counters(B, Rad, 7).unwrap();
    let before = s.clone();
    assert!(s.add_player_counters(A, Rad, 1).is_err());
    assert_eq!(s, before);
    for player in [A, B] {
        let view = s.observe(player);
        assert_eq!(view.player_counters[0][&Rad], u32::MAX);
        assert_eq!(view.player_counters[1][&Rad], 7);
    }
    assert_eq!(s.remove_player_counters(A, Rad, u32::MAX), u32::MAX);
    assert_eq!(s.remove_player_counters(B, Rad, 99), 7);
    assert_eq!(s.remove_player_counters(B, Rad, 1), 0);
    assert_eq!(original, serde_json::to_value(&s).unwrap());
    assert_eq!(serde_json::from_value::<State>(original).unwrap(), s);
}

#[test]
fn precombat_trigger_is_sourceless_and_only_for_active_player() {
    for active in [A, B] {
        for step in [Step::Upkeep, Step::Draw] {
            let defs = definitions();
            let mut g = game(&defs, &[]);
            g.snapshot
                .state
                .add_player_counters(active, Rad, 2)
                .unwrap();
            g.snapshot
                .state
                .add_player_counters(active.opponent(), Rad, 4)
                .unwrap();
            enter_main(&mut g, active, step);
            assert_eq!(g.snapshot.stack.len(), 1);
            let ability = &g.snapshot.stack[0];
            assert_eq!(ability.controller, active);
            assert!(ability.kind.is_ability() && ability.kind.is_triggered_ability());
            assert_eq!(ability.kind.source(), None);
            assert!(!g.snapshot.state.objects.contains_key(&ability.object));
            assert!(matches!(
                ability.kind,
                SpellKind::PlayerTrigger {
                    ability: PlayerTriggeredAbility::Radiation
                }
            ));
            pass(&mut g);
            pass(&mut g);
            assert!(g.snapshot.stack.is_empty());
            assert_eq!(g.snapshot.state.player_counter(active, Rad), 2);
            assert_eq!(g.snapshot.state.player_counter(active.opponent(), Rad), 4);
            assert_eq!(g.snapshot.failed_draw, [false; 2]);
        }
    }
    let defs = definitions();
    let mut g = game(&defs, &[]);
    g.snapshot.state.add_player_counters(B, Rad, 2).unwrap();
    enter_main(&mut g, A, Step::Draw);
    assert!(g.snapshot.stack.is_empty());
    g.snapshot.state.add_player_counters(A, Rad, 1).unwrap();
    pass(&mut g);
    pass(&mut g);
    assert_eq!(
        g.snapshot.turn.as_ref().unwrap().step,
        Step::BeginningCombat
    );
    assert!(g.snapshot.stack.is_empty());
}

#[test]
fn resolution_rechecks_current_count_and_only_nonlands_remove_counters() {
    for current in [0, 1, 2, 5] {
        let defs = definitions();
        let mut g = game(
            &defs,
            &[
                ("land", A, Zone::Library),
                ("creature", A, Zone::Library),
                ("creature", A, Zone::Library),
            ],
        );
        g.snapshot.state.add_player_counters(A, Rad, 1).unwrap();
        enter_main(&mut g, A, Step::Draw);
        g.snapshot.state.remove_player_counters(A, Rad, 99);
        g.snapshot
            .state
            .add_player_counters(A, Rad, current)
            .unwrap();
        pass(&mut g);
        pass(&mut g);
        let nonlands = current.min(3).saturating_sub(1);
        assert_eq!(g.snapshot.state.life, [20 - nonlands as i32, 20]);
        assert_eq!(g.snapshot.state.player_counter(A, Rad), current - nonlands);
        assert_eq!(
            g.snapshot.turn.as_ref().unwrap().libraries[0].len(),
            3 - current.min(3) as usize
        );
        assert_eq!(g.snapshot.failed_draw, [false; 2]);
    }
}

#[test]
fn competing_mill_replacements_do_not_repeat_loss_or_counter_removal() {
    let mut defs = definitions();
    for name in ["exiler1", "exiler2"] {
        defs.insert(name.into(), creature());
        defs.set_graveyard_replacements(
            name,
            vec![GraveyardReplacement {
                player: ReplacementPlayer::Any,
                include_tokens: true,
                counter: None,
            }],
        )
        .unwrap();
    }
    defs.set_mill_watchers(
        "creature",
        vec![MillWatcher {
            player: MillPlayer::Any,
            source_zone: MillSourceZone::Battlefield,
            nonland: true,
            ability: MillAbility::Instructions(vec![Instruction::GainLife { amount: 1 }]),
        }],
    )
    .unwrap();
    let mut g = game(
        &defs,
        &[
            ("creature", B, Zone::Battlefield),
            ("exiler1", B, Zone::Battlefield),
            ("exiler2", B, Zone::Battlefield),
            ("creature", A, Zone::Library),
            ("creature", A, Zone::Library),
        ],
    );
    g.snapshot.state.add_player_counters(A, Rad, 3).unwrap();
    enter_main(&mut g, A, Step::Draw);
    pass(&mut g);
    pass(&mut g);
    for index in 0..2 {
        let prompt = g.replacement_prompt(A).unwrap().unwrap();
        assert!(matches!(
            prompt.event,
            ReplacementEvent::Zone {
                from: Zone::Library,
                ..
            }
        ));
        assert_eq!(g.snapshot.state.life, [20; 2]);
        assert_eq!(g.snapshot.state.player_counter(A, Rad), 3);
        assert!(g.snapshot.waiting_triggers.is_empty());
        let before = g.snapshot.clone();
        assert!(
            g.act(
                B,
                &Action::ChooseReplacement {
                    effect: prompt.effects[0].id
                }
            )
            .is_err()
        );
        assert_eq!(before, g.snapshot);
        g.act(
            A,
            &Action::ChooseReplacement {
                effect: prompt.effects[index].id,
            },
        )
        .unwrap();
    }
    assert_eq!(g.snapshot.state.life, [18, 20]);
    assert_eq!(g.snapshot.state.player_counter(A, Rad), 1);
    assert_eq!(g.snapshot.waiting_triggers.len(), 2);
    let prompt = g.trigger_prompt(B).unwrap().unwrap();
    g.act(
        B,
        &Action::OrderTriggers {
            abilities: prompt.abilities.iter().map(|t| t.object).collect(),
        },
    )
    .unwrap();
    for _ in 0..4 {
        pass(&mut g);
    }
    assert_eq!(g.snapshot.state.life, [18, 22]);
    assert_eq!(
        g.snapshot
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Exile)
            .count(),
        2
    );
}

#[test]
fn lethal_radiation_precedes_life_gain_triggers() {
    let mut defs = definitions();
    defs.set_mill_watchers(
        "creature",
        vec![MillWatcher {
            player: MillPlayer::Any,
            source_zone: MillSourceZone::Battlefield,
            nonland: true,
            ability: MillAbility::Instructions(vec![Instruction::GainLife { amount: 1 }]),
        }],
    )
    .unwrap();
    let mut g = game(
        &defs,
        &[
            ("creature", A, Zone::Battlefield),
            ("creature", A, Zone::Library),
        ],
    );
    g.snapshot.state.life[0] = 1;
    g.snapshot.state.add_player_counters(A, Rad, 1).unwrap();
    enter_main(&mut g, A, Step::Draw);
    pass(&mut g);
    pass(&mut g);
    assert_eq!(g.snapshot.state.life, [0, 20]);
    assert_ne!(g.snapshot.progress, Progress::Active);
    assert_eq!(g.snapshot.state.player_counter(A, Rad), 0);
}

#[test]
fn combat_trigger_captures_amount_player_and_controller_before_source_leaves() {
    for amount in [CombatDamageAmount::Fixed(4), CombatDamageAmount::Dealt] {
        let mut defs = definitions();
        defs.set_combat_damage_player_abilities(
            "creature",
            vec![CombatDamagePlayerAbility::AddCounters { kind: Rad, amount }],
        )
        .unwrap();
        let mut g = game(&defs, &[("creature", A, Zone::Battlefield)]);
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .controller = B;
        combat_triggers::detect(&defs, &mut g.snapshot, ObjectId(1), A, 0).unwrap();
        assert!(g.snapshot.waiting_triggers.is_empty());
        combat_triggers::detect(&defs, &mut g.snapshot, ObjectId(1), A, 2).unwrap();
        assert_eq!(g.snapshot.waiting_triggers[0].controller, B);
        zones::move_object(&defs, &mut g.snapshot, ObjectId(1), Zone::Graveyard).unwrap();
        triggers::prepare(&defs, &mut g.snapshot).unwrap();
        assert_eq!(g.snapshot.state.player_counter(A, Rad), 0);
        pass(&mut g);
        pass(&mut g);
        assert_eq!(
            g.snapshot.state.player_counter(A, Rad),
            if matches!(amount, CombatDamageAmount::Dealt) {
                2
            } else {
                4
            }
        );
        assert_eq!(g.snapshot.state.player_counter(B, Rad), 0);
    }
}

#[test]
fn combat_metadata_is_validated_and_removed_when_definition_changes() {
    let ability = CombatDamagePlayerAbility::AddCounters {
        kind: Rad,
        amount: CombatDamageAmount::Dealt,
    };
    for operation in 0..4 {
        let mut defs = definitions();
        assert!(
            defs.set_combat_damage_player_abilities("missing", vec![ability.clone()])
                .is_err()
        );
        assert!(
            defs.set_combat_damage_player_abilities("land", vec![ability.clone()])
                .is_err()
        );
        defs.set_combat_damage_player_abilities("creature", vec![ability.clone()])
            .unwrap();
        match operation {
            0 => {
                defs.insert("creature".into(), creature());
            }
            1 => {
                defs.remove("creature");
            }
            2 => defs.retain(|n, _| n != "creature"),
            _ => defs
                .set_combat_damage_player_abilities("creature", vec![])
                .unwrap(),
        }
        assert!(defs.combat_damage_player_abilities("creature").is_empty());
        assert!(
            !serde_json::to_string(&defs)
                .unwrap()
                .contains("combat_damage_player_abilities")
        );
    }
}

#[test]
fn combat_damage_steps_trample_and_dying_sources_preserve_rad_triggers() {
    // Exercise actual assignment/commit boundaries, including simultaneous lethal damage.
    for (keywords, power, blocked, expected) in [
        (vec![], 2, false, 2),
        (vec![Keyword::FirstStrike], 2, false, 2),
        (vec![Keyword::DoubleStrike], 2, false, 4),
        (vec![], 0, false, 0),
        (vec![], 2, true, 0),
        (vec![Keyword::Trample], 3, true, 1),
    ] {
        let mut defs = definitions();
        defs.insert(
            "attacker".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power,
                    toughness: 2,
                },
                keywords: keywords.into_iter().collect(),
                abilities: Default::default(),
            },
        );
        defs.set_combat_damage_player_abilities(
            "attacker",
            vec![CombatDamagePlayerAbility::AddCounters {
                kind: Rad,
                amount: CombatDamageAmount::Dealt,
            }],
        )
        .unwrap();
        let mut objects = vec![("attacker", A, Zone::Battlefield)];
        if blocked {
            objects.push(("creature", B, Zone::Battlefield));
        }
        let mut g = game(&defs, &objects);
        for _ in 0..50 {
            if g.observe(A).turn.unwrap().step == Step::EndCombat {
                break;
            }
            let actor = g.decision_actor().unwrap();
            let action = match g.turn_prompt(actor).unwrap() {
                Some(TurnPrompt::Attackers(p)) => Action::DeclareAttackers {
                    attackers: p.candidates,
                },
                Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers {
                    blocks: if blocked {
                        vec![Block {
                            blocker: ObjectId(2),
                            attacker: ObjectId(1),
                        }]
                    } else {
                        vec![]
                    },
                },
                Some(TurnPrompt::CombatDamage(p)) => Action::AssignCombatDamage {
                    assignments: p
                        .sources
                        .iter()
                        .map(|s| {
                            let damage = if s.trample_to.is_some() {
                                vec![
                                    DamagePortion {
                                        recipient: Target::Object(ObjectId(2)),
                                        amount: 2,
                                    },
                                    DamagePortion {
                                        recipient: Target::Player(B),
                                        amount: 1,
                                    },
                                ]
                            } else {
                                vec![DamagePortion {
                                    recipient: s.recipients[0],
                                    amount: s.power,
                                }]
                            };
                            DamageAssignment {
                                source: s.source,
                                damage,
                            }
                        })
                        .collect(),
                },
                None => Action::Pass,
                _ => panic!("unexpected choice"),
            };
            g.act(actor, &action).unwrap();
        }
        assert_eq!(g.observe(A).turn.unwrap().step, Step::EndCombat);
        assert_eq!(g.snapshot.state.player_counter(B, Rad), expected);
        assert_eq!(g.snapshot.state.life, [20, 20 - expected as i32]);
        if blocked {
            assert!(!g.snapshot.state.objects.contains_key(&ObjectId(1)));
        }
    }
}

#[test]
fn noncombat_damage_never_queues_combat_rad_abilities() {
    let mut defs = definitions();
    defs.set_combat_damage_player_abilities(
        "creature",
        vec![CombatDamagePlayerAbility::AddCounters {
            kind: Rad,
            amount: CombatDamageAmount::Fixed(4),
        }],
    )
    .unwrap();
    let mut g = game(&defs, &[("creature", A, Zone::Battlefield)]);
    triggers::queue(
        &mut g.snapshot,
        ObjectId(1),
        "creature".into(),
        A,
        vec![Instruction::Damage {
            target: Target::Player(B),
            amount: 2,
        }],
    )
    .unwrap();
    triggers::prepare(&defs, &mut g.snapshot).unwrap();
    pass(&mut g);
    pass(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 18]);
    assert_eq!(g.snapshot.state.player_counter(B, Rad), 0);
    assert!(g.snapshot.waiting_triggers.is_empty() && g.snapshot.stack.is_empty());
}
