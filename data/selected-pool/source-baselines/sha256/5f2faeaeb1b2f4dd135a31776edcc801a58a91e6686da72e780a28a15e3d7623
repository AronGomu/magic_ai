use super::*;
use Player::{One as A, Two as B};
fn creature() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 1,
        },
        keywords: BTreeSet::new(),
        abilities: CreatureAbilities::default(),
    }
}
fn watcher(subject: DeathSubject, controller: EntryController, nontoken: bool) -> DeathWatcher {
    DeathWatcher {
        subject,
        controller,
        nontoken,
        subtypes: BTreeSet::new(),
        ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
    }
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

#[test]
fn subtype_filters_use_pre_event_additions_and_do_not_constrain_separate_self_trigger() {
    let mut defs = Definitions::from([
        ("watcher".into(), creature()),
        ("victim".into(), creature()),
    ]);
    defs.set_death_watchers(
        "watcher",
        vec![
            watcher(DeathSubject::This, EntryController::Any, false),
            DeathWatcher {
                subtypes: ["Goblin".into()].into(),
                ..watcher(DeathSubject::Another, EntryController::You, false)
            },
        ],
    )
    .unwrap();
    for owner in [A, B] {
        for goblin in [false, true] {
            let mut g = game(
                &defs,
                &[
                    ("watcher", A, Zone::Battlefield),
                    ("victim", owner, Zone::Battlefield),
                ],
            );
            if goblin {
                g.snapshot
                    .state
                    .objects
                    .get_mut(&ObjectId(2))
                    .unwrap()
                    .added_subtypes
                    .insert("Goblin".into());
            }
            zones::move_batch(
                &defs,
                &mut g.snapshot,
                &[ObjectId(1), ObjectId(2)],
                Zone::Graveyard,
            )
            .unwrap();
            assert_eq!(
                g.snapshot.waiting_triggers.len(),
                1 + usize::from(goblin && owner == A)
            );
        }
    }
}

#[test]
fn simultaneous_deaths_see_departing_sources_and_stack_in_apnap_order() {
    let mut defs = Definitions::from([
        ("watcher".into(), creature()),
        (
            "hit".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Sorcery,
                instructions: vec![
                    Instruction::Damage {
                        target: Target::Object(ObjectId(1)),
                        amount: 1,
                    },
                    Instruction::Damage {
                        target: Target::Object(ObjectId(2)),
                        amount: 1,
                    },
                ],
            },
        ),
    ]);
    defs.set_death_watchers(
        "watcher",
        vec![watcher(DeathSubject::Any, EntryController::Any, false)],
    )
    .unwrap();
    let mut g = game(
        &defs,
        &[
            ("watcher", A, Zone::Battlefield),
            ("watcher", B, Zone::Battlefield),
            ("hit", A, Zone::Hand),
        ],
    );
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    assert!(g.observe(A).creatures.is_empty());
    for actor in [A, B] {
        let prompt = g.trigger_prompt(actor).unwrap().unwrap();
        assert_eq!(prompt.abilities.len(), 2);
        assert!(prompt.abilities.iter().all(|a| a.controller == actor));
        let before = g.snapshot.clone();
        assert_eq!(g.act(actor, &Action::Pass), Err(Error::PendingDecision));
        assert_eq!(g.snapshot, before);
        g.act(
            actor,
            &Action::OrderTriggers {
                abilities: prompt.abilities.iter().map(|a| a.object).collect(),
            },
        )
        .unwrap();
    }
    assert_eq!(
        g.observe(A)
            .stack
            .iter()
            .map(|a| a.controller)
            .collect::<Vec<_>>(),
        vec![A, A, B, B]
    );
    for _ in 0..4 {
        pass(&mut g);
        pass(&mut g);
    }
    assert_eq!(g.observe(A).state.life, [22, 22]);
}

#[test]
fn replacements_precede_death_detection_and_token_cleanup_follows_it() {
    for include_tokens in [false, true] {
        let mut defs = Definitions::from([
            ("creature".into(), creature()),
            (
                "replacement".into(),
                Definition::BasicLand { mana: Mana::Black },
            ),
            (
                "token".into(),
                Definition::TokenCreature {
                    additional_types: Default::default(),
                    stats: Stats::Fixed {
                        power: 1,
                        toughness: 1,
                    },
                    colors: BTreeSet::new(),
                    subtypes: BTreeSet::new(),
                    keywords: BTreeSet::new(),
                    abilities: CreatureAbilities::default(),
                },
            ),
        ]);
        for name in ["creature", "token"] {
            defs.set_death_watchers(
                name,
                vec![watcher(DeathSubject::Any, EntryController::Any, false)],
            )
            .unwrap();
        }
        defs.set_graveyard_replacements(
            "replacement",
            vec![GraveyardReplacement {
                counter: None,
                player: ReplacementPlayer::Opponent,
                include_tokens,
            }],
        )
        .unwrap();
        let mut g = game(
            &defs,
            &[
                ("creature", A, Zone::Battlefield),
                ("token", A, Zone::Battlefield),
                ("replacement", B, Zone::Battlefield),
            ],
        );
        zones::move_batch(
            &defs,
            &mut g.snapshot,
            &[ObjectId(1), ObjectId(2), ObjectId(3)],
            Zone::Graveyard,
        )
        .unwrap();
        // Even the source exiled in this batch observes the token's actual death.
        assert_eq!(
            g.snapshot.waiting_triggers.len(),
            if include_tokens { 0 } else { 2 }
        );
        assert!(g.snapshot.state.objects.values().any(|o| o.token
            && o.zone
                == if include_tokens {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }));
        state_based_actions(&defs, &mut g.snapshot).unwrap();
        assert!(!g.snapshot.state.objects.values().any(|o| o.token));
        assert_eq!(
            g.snapshot.waiting_triggers.len(),
            if include_tokens { 0 } else { 2 }
        );
    }
}

#[test]
fn death_filters_use_last_controller_and_only_battlefield_creatures() {
    for subject in [DeathSubject::This, DeathSubject::Another, DeathSubject::Any] {
        for controller in [
            EntryController::Any,
            EntryController::You,
            EntryController::Opponent,
        ] {
            for nontoken in [false, true] {
                let mut defs = Definitions::from([
                    ("watcher".into(), creature()),
                    ("victim".into(), creature()),
                    ("land".into(), Definition::BasicLand { mana: Mana::Green }),
                ]);
                defs.set_death_watchers("watcher", vec![watcher(subject, controller, nontoken)])
                    .unwrap();
                for zone in [Zone::Battlefield, Zone::Hand, Zone::Library, Zone::Exile] {
                    let mut g = game(
                        &defs,
                        &[
                            ("watcher", A, Zone::Battlefield),
                            ("victim", B, zone),
                            ("land", B, Zone::Battlefield),
                        ],
                    );
                    // Last controller A differs from owner B; the library/hand
                    // fixtures retain ordinary ownership and are not deaths.
                    if zone == Zone::Battlefield {
                        let o = g.snapshot.state.objects.get_mut(&ObjectId(2)).unwrap();
                        o.controller = A;
                        o.token = true;
                    }
                    zones::move_batch(
                        &defs,
                        &mut g.snapshot,
                        &[ObjectId(1), ObjectId(2), ObjectId(3)],
                        Zone::Graveyard,
                    )
                    .unwrap();
                    let self_match =
                        subject != DeathSubject::Another && controller != EntryController::Opponent;
                    let other_match = zone == Zone::Battlefield
                        && subject != DeathSubject::This
                        && controller != EntryController::Opponent
                        && !nontoken;
                    assert_eq!(
                        g.snapshot.waiting_triggers.len(),
                        usize::from(self_match) + usize::from(other_match)
                    );
                }
            }
        }
    }
}

#[test]
fn death_trigger_targets_are_chosen_after_sbas_and_allocation_failure_rolls_back() {
    let mut defs = Definitions::from([
        ("watcher".into(), creature()),
        (
            "hit".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 1 },
            },
        ),
    ]);
    defs.set_death_watchers(
        "watcher",
        vec![DeathWatcher {
            ability: EntryTrigger::Targeted(Effect::Damage { amount: 1 }),
            ..watcher(DeathSubject::This, EntryController::Any, false)
        }],
    )
    .unwrap();
    for exhausted in [false, true] {
        let mut g = game(
            &defs,
            &[("watcher", A, Zone::Battlefield), ("hit", B, Zone::Hand)],
        );
        pass(&mut g);
        g.act(
            B,
            &Action::Cast {
                spell: ObjectId(2),
                target: Target::Object(ObjectId(1)),
                payment: [0; 6],
            },
        )
        .unwrap();
        pass(&mut g);
        if exhausted {
            g.snapshot.state.next_id = u64::MAX - 2;
        }
        let before = g.snapshot.clone();
        let actor = g.decision_actor().unwrap();
        if exhausted {
            assert_eq!(g.act(actor, &Action::Pass), Err(Error::Capacity));
            assert_eq!(g.snapshot, before);
        } else {
            g.act(actor, &Action::Pass).unwrap();
            let prompt = g.trigger_target_prompt(A).unwrap().unwrap();
            assert_eq!(prompt.targets, vec![Target::Player(A), Target::Player(B)]);
            assert_eq!(prompt.ability.kind.source(), Some(ObjectId(1)));
        }
    }
}

#[test]
fn death_metadata_round_trips_and_does_not_survive_card_replacement() {
    let mut defs = Definitions::from([("watcher".into(), creature())]);
    let plain = serde_json::to_vec(&defs).unwrap();
    for operation in 0..4 {
        defs.set_death_watchers(
            "watcher",
            vec![watcher(DeathSubject::This, EntryController::Any, false)],
        )
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<Definitions>(&serde_json::to_vec(&defs).unwrap()).unwrap(),
            defs
        );
        match operation {
            0 => {
                defs.set_death_watchers("watcher", vec![]).unwrap();
            }
            1 => {
                defs.insert("watcher".into(), creature());
            }
            2 => {
                defs.remove("watcher");
                defs.insert("watcher".into(), creature());
            }
            _ => {
                defs.retain(|_, _| false);
                defs.insert("watcher".into(), creature());
            }
        }
        assert_eq!(serde_json::to_vec(&defs).unwrap(), plain);
    }
    assert!(defs.set_death_watchers("missing", vec![]).is_err());
}
