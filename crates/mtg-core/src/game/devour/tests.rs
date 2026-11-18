use super::*;
use crate::CounterKind::PlusOnePlusOne;
use Player::{One as A, Two as B};

fn creature(power: i16, toughness: i16, multipliers: &[u16]) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed { power, toughness },
        keywords: Default::default(),
        abilities: CreatureAbilities {
            static_abilities: multipliers
                .iter()
                .map(|n| StaticAbility::Devour { multiplier: *n })
                .collect(),
            ..Default::default()
        },
    }
}
fn definitions() -> Definitions {
    let mut d = Definitions::from([
        ("devourer".into(), creature(2, 2, &[1])),
        ("watcher".into(), creature(1, 1, &[])),
        ("bear".into(), creature(2, 2, &[])),
        ("land".into(), Definition::BasicLand { mana: Mana::Green }),
    ]);
    d.set_death_watchers(
        "watcher",
        vec![DeathWatcher {
            subject: DeathSubject::Any,
            controller: EntryController::You,
            nontoken: false,
            subtypes: Default::default(),
            ability: EntryTrigger::Instructions(vec![
                Instruction::EachOpponentLosesLife { amount: 1 },
                Instruction::GainLife { amount: 1 },
            ]),
        }],
    )
    .unwrap();
    d
}
fn game<'a>(d: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        d,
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
fn resolve_creature(g: &mut Game<'_>) {
    g.act(
        A,
        &Action::CastCreature {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(g);
    pass(g);
}
fn choose(g: &mut Game<'_>, ids: &[u64]) {
    g.act(
        g.decision_actor().unwrap(),
        &Action::Resolve {
            choice: ResolutionChoice::Devour {
                creatures: ids.iter().map(|id| ObjectId(*id)).collect(),
            },
        },
    )
    .unwrap();
}
fn prompt(g: &Game<'_>, actor: Player) -> DevourPrompt {
    let Some(ResolutionPrompt::Devour(p)) = g.resolution_prompt(actor).unwrap() else {
        panic!("no devour choice")
    };
    p
}
fn order(g: &mut Game<'_>) {
    let actor = g.decision_actor().unwrap();
    if let Some(p) = g.trigger_prompt(actor).unwrap() {
        g.act(
            actor,
            &Action::OrderTriggers {
                abilities: p.abilities.iter().map(|t| t.object).collect(),
            },
        )
        .unwrap();
    }
}
fn settle(g: &mut Game<'_>) {
    for _ in 0..20 {
        order(g);
        if g.snapshot.stack.is_empty() {
            return;
        }
        pass(g);
        pass(g);
    }
    panic!("unsettled stack");
}

#[test]
fn choice_precedes_entry_and_invalid_actions_are_atomic() {
    let d = definitions();
    let mut g = game(
        &d,
        &[
            ("devourer", A, Zone::Hand),
            ("bear", A, Zone::Battlefield),
            ("land", A, Zone::Battlefield),
            ("bear", B, Zone::Battlefield),
        ],
    );
    resolve_creature(&mut g);
    let p = prompt(&g, A);
    assert_eq!(p.candidates, vec![ObjectId(2)]);
    assert_eq!(p.card, "devourer");
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .all(|o| o.card != "devourer" || o.zone == Zone::Stack)
    );
    assert!(g.observe(A).resolving.is_some());
    let before = g.snapshot.clone();
    for (actor, action) in [
        (
            B,
            Action::Resolve {
                choice: ResolutionChoice::Devour { creatures: vec![] },
            },
        ),
        (A, Action::Pass),
        (
            A,
            Action::Resolve {
                choice: ResolutionChoice::Devour {
                    creatures: vec![ObjectId(2), ObjectId(2)],
                },
            },
        ),
        (
            A,
            Action::Resolve {
                choice: ResolutionChoice::Devour {
                    creatures: vec![ObjectId(3)],
                },
            },
        ),
        (
            A,
            Action::Resolve {
                choice: ResolutionChoice::Devour {
                    creatures: vec![ObjectId(4)],
                },
            },
        ),
        (
            A,
            Action::Resolve {
                choice: ResolutionChoice::Devour {
                    creatures: vec![p.source.unwrap()],
                },
            },
        ),
    ] {
        assert!(g.act(actor, &action).is_err());
        assert_eq!(g.snapshot, before);
    }
    assert!(g.priority_prompt(A).is_err());
    assert!(g.resolution_prompt(B).is_err());
    assert!(g.turn_prompt(A).unwrap().is_none());
    assert!(g.trigger_prompt(A).unwrap().is_none());
    choose(&mut g, &[]);
    let view = g.observe(A);
    let slime = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "devourer")
        .unwrap();
    assert_eq!(slime.zone, Zone::Battlefield);
    assert!(slime.counters.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == ObjectId(2) && o.zone == Zone::Battlefield)
    );
}

#[test]
fn simultaneous_sacrifices_include_watcher_self_death_and_resolve_after_entry() {
    let d = definitions();
    let mut g = game(
        &d,
        &[
            ("devourer", A, Zone::Hand),
            ("watcher", A, Zone::Battlefield),
            ("bear", A, Zone::Battlefield),
        ],
    );
    resolve_creature(&mut g);
    choose(&mut g, &[2, 3]);
    let view = g.observe(A);
    let slime = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "devourer")
        .unwrap();
    assert_eq!(slime.counters[&PlusOnePlusOne], 2);
    assert_eq!(
        creature_stats(&d, &g.snapshot.state, slime.id),
        Some((4, 4))
    );
    assert_eq!(g.snapshot.state.life, [20; 2]);
    assert_eq!(g.snapshot.waiting_triggers.len(), 2);
    assert!(
        g.snapshot
            .waiting_triggers
            .iter()
            .all(|t| t.kind.source() == Some(ObjectId(2)))
    );
    assert!(g.snapshot.resolving.is_none());
    settle(&mut g);
    assert_eq!(g.snapshot.state.life, [22, 18]);
}

#[test]
fn counters_precede_sbas_and_indestructible_does_not_prevent_sacrifice() {
    let mut d = definitions();
    d.insert("devourer".into(), creature(0, 0, &[2]));
    let mut bear = creature(2, 2, &[]);
    if let Definition::Creature { keywords, .. } = &mut bear {
        keywords.insert(Keyword::Indestructible);
    }
    d.insert("bear".into(), bear);
    let mut g = game(
        &d,
        &[("devourer", A, Zone::Hand), ("bear", A, Zone::Battlefield)],
    );
    resolve_creature(&mut g);
    choose(&mut g, &[2]);
    let view = g.observe(A);
    let slime = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "devourer")
        .unwrap();
    assert_eq!(slime.zone, Zone::Battlefield);
    assert_eq!(slime.counters[&PlusOnePlusOne], 2);
    assert_eq!(
        creature_stats(&d, &g.snapshot.state, slime.id),
        Some((2, 2))
    );
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "bear" && o.zone == Zone::Graveyard)
    );
}

#[test]
fn replacement_journal_resumes_without_duplicate_sacrifices_or_triggers() {
    let mut d = definitions();
    for name in ["exiler1", "exiler2"] {
        d.insert(name.into(), creature(1, 1, &[]));
        d.set_graveyard_replacements(
            name,
            vec![GraveyardReplacement {
                player: ReplacementPlayer::Any,
                include_tokens: true,
                counter: None,
            }],
        )
        .unwrap();
    }
    let mut g = game(
        &d,
        &[
            ("devourer", A, Zone::Hand),
            ("watcher", A, Zone::Battlefield),
            ("bear", A, Zone::Battlefield),
            ("exiler1", B, Zone::Battlefield),
            ("exiler2", B, Zone::Battlefield),
        ],
    );
    resolve_creature(&mut g);
    choose(&mut g, &[2, 3]);
    for i in 0..2 {
        assert!(g.resolution_prompt(A).unwrap().is_none());
        let p = g.replacement_prompt(A).unwrap().unwrap();
        assert!(matches!(
            p.event,
            ReplacementEvent::Zone {
                from: Zone::Battlefield,
                ..
            }
        ));
        assert_eq!(g.snapshot.state.life, [20; 2]);
        assert!(g.snapshot.waiting_triggers.is_empty());
        assert!(
            g.snapshot
                .state
                .objects
                .values()
                .all(|o| o.card != "devourer" || o.zone == Zone::Stack)
        );
        // Nested journal decisions survive a serialized snapshot, including the
        // earlier devour choice and every preceding replacement choice.
        g.snapshot = serde_json::from_str(&serde_json::to_string(&g.snapshot).unwrap()).unwrap();
        g.act(
            A,
            &Action::ChooseReplacement {
                effect: p.effects[i].id,
            },
        )
        .unwrap();
    }
    assert!(g.snapshot.replacement.is_none() && g.snapshot.devour.is_none());
    assert!(g.snapshot.stack.is_empty() && g.snapshot.waiting_triggers.is_empty());
    let view = g.observe(A);
    assert_eq!(
        view.state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Exile)
            .count(),
        2
    );
    assert_eq!(
        view.state
            .public_objects
            .iter()
            .find(|o| o.card == "devourer")
            .unwrap()
            .counters[&PlusOnePlusOne],
        2
    );
    assert_eq!(g.snapshot.state.life, [20; 2]);
}

#[test]
fn multiple_devour_abilities_cannot_reuse_a_sacrifice_and_overflow_is_atomic() {
    let mut d = definitions();
    d.insert("devourer".into(), creature(2, 2, &[1, 2]));
    let mut g = game(
        &d,
        &[
            ("devourer", A, Zone::Hand),
            ("bear", A, Zone::Battlefield),
            ("bear", A, Zone::Battlefield),
        ],
    );
    resolve_creature(&mut g);
    let replacement = g.replacement_prompt(A).unwrap().unwrap();
    assert_eq!(replacement.effects.len(), 2);
    g.act(
        A,
        &Action::ChooseReplacement {
            effect: replacement.effects[1].id,
        },
    )
    .unwrap();
    assert_eq!(prompt(&g, A).multiplier, 2);
    choose(&mut g, &[2]);
    let p = prompt(&g, A);
    assert_eq!(p.multiplier, 1);
    assert_eq!(p.candidates, vec![ObjectId(3)]);
    choose(&mut g, &[3]);
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "devourer")
            .unwrap()
            .counters[&PlusOnePlusOne],
        3
    );
    d.insert("devourer".into(), creature(2, 2, &[u16::MAX]));
    let mut g = game(
        &d,
        &[
            ("devourer", A, Zone::Hand),
            ("bear", A, Zone::Battlefield),
            ("bear", A, Zone::Battlefield),
        ],
    );
    resolve_creature(&mut g);
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::Devour {
                    creatures: vec![ObjectId(2), ObjectId(3)]
                }
            }
        ),
        Err(Error::Capacity)
    );
    assert_eq!(g.snapshot, before);
}

#[test]
fn token_batch_choices_precede_all_creation_and_cannot_devour_each_other() {
    let mut d = definitions();
    d.insert(
        "token".into(),
        Definition::TokenCreature {
            additional_types: Default::default(),
            stats: Stats::Fixed {
                power: 0,
                toughness: 0,
            },
            colors: Default::default(),
            subtypes: Default::default(),
            keywords: Default::default(),
            abilities: CreatureAbilities {
                static_abilities: [StaticAbility::Devour { multiplier: 2 }].into(),
                ..Default::default()
            },
        },
    );
    d.insert(
        "maker".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::CreateTokens {
                token: "token".into(),
                count: 2,
            }],
        },
    );
    let mut g = game(
        &d,
        &[
            ("maker", A, Zone::Hand),
            ("watcher", A, Zone::Battlefield),
            ("bear", A, Zone::Battlefield),
        ],
    );
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    assert_eq!(prompt(&g, A).source, None);
    choose(&mut g, &[2]);
    assert_eq!(prompt(&g, A).candidates, vec![ObjectId(3)]);
    assert!(!g.observe(A).state.public_objects.iter().any(|o| o.token));
    choose(&mut g, &[3]);
    let view = g.observe(A);
    let tokens: Vec<_> = view
        .state
        .public_objects
        .iter()
        .filter(|o| o.token)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(
        tokens
            .iter()
            .all(|o| o.zone == Zone::Battlefield && o.counters[&PlusOnePlusOne] == 2)
    );
    assert_eq!(
        g.snapshot.waiting_triggers.len() + g.snapshot.stack.len(),
        2
    );
    settle(&mut g);
    assert_eq!(g.snapshot.state.life, [22, 18]);
}

#[test]
fn no_available_creatures_skips_choice_and_declining_zero_toughness_still_dies() {
    let mut d = definitions();
    d.insert("devourer".into(), creature(0, 0, &[1]));
    for available in [false, true] {
        let mut objects = vec![("devourer", A, Zone::Hand)];
        if available {
            objects.push(("bear", A, Zone::Battlefield));
        }
        let mut g = game(&d, &objects);
        resolve_creature(&mut g);
        if available {
            choose(&mut g, &[]);
        } else {
            assert!(g.resolution_prompt(A).unwrap().is_none());
        }
        assert_eq!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "devourer")
                .unwrap()
                .zone,
            Zone::Graveyard
        );
    }
}

#[test]
fn death_drain_uses_event_controller_and_life_gain_prohibition() {
    for prevent in [false, true] {
        let mut d = definitions();
        if prevent {
            d.insert(
                "stopper".into(),
                Definition::Creature {
                    additional_types: Default::default(),
                    cost: ManaCost::default(),
                    stats: Stats::Fixed {
                        power: 1,
                        toughness: 1,
                    },
                    keywords: Default::default(),
                    abilities: CreatureAbilities {
                        static_abilities: [StaticAbility::PlayersCantGainLife].into(),
                        ..Default::default()
                    },
                },
            );
        }
        let mut objects = vec![
            ("watcher", A, Zone::Battlefield),
            ("bear", A, Zone::Battlefield),
        ];
        if prevent {
            objects.push(("stopper", A, Zone::Battlefield));
        }
        let mut g = game(&d, &objects);
        for id in [ObjectId(1), ObjectId(2)] {
            g.snapshot.state.objects.get_mut(&id).unwrap().controller = B;
        }
        zones::move_batch(
            &d,
            &mut g.snapshot,
            &[ObjectId(1), ObjectId(2)],
            Zone::Graveyard,
        )
        .unwrap();
        triggers::prepare(&d, &mut g.snapshot).unwrap();
        settle(&mut g);
        assert_eq!(g.snapshot.state.life, [18, if prevent { 20 } else { 22 }]);
    }
}

#[test]
fn entry_trigger_suppression_does_not_suppress_devour_or_death_triggers() {
    let mut d = definitions();
    let mut suppressor = creature(1, 1, &[]);
    if let Definition::Creature { abilities, .. } = &mut suppressor {
        abilities
            .static_abilities
            .insert(StaticAbility::SuppressCreatureEntryTriggers);
    }
    d.insert("suppressor".into(), suppressor);
    let mut g = game(
        &d,
        &[
            ("devourer", A, Zone::Hand),
            ("watcher", A, Zone::Battlefield),
            ("suppressor", B, Zone::Battlefield),
        ],
    );
    resolve_creature(&mut g);
    choose(&mut g, &[2]);
    settle(&mut g);
    assert_eq!(g.snapshot.state.life, [21, 19]);
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "devourer")
            .unwrap()
            .counters[&PlusOnePlusOne],
        1
    );
}

#[test]
fn returned_creature_has_a_fresh_devour_choice_and_no_old_counters() {
    let d = definitions();
    let mut g = game(
        &d,
        &[("devourer", A, Zone::Hand), ("bear", A, Zone::Battlefield)],
    );
    resolve_creature(&mut g);
    choose(&mut g, &[2]);
    let first = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "devourer")
        .unwrap()
        .id;
    let hand = zones::move_object(&d, &mut g.snapshot, first, Zone::Hand).unwrap();
    let bear = g
        .snapshot
        .state
        .insert("bear".into(), A, Zone::Battlefield)
        .unwrap();
    g.act(
        A,
        &Action::CastCreature {
            spell: hand,
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    assert_eq!(prompt(&g, A).candidates, vec![bear]);
    choose(&mut g, &[]);
    let view = g.observe(A);
    let new = view
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "devourer")
        .unwrap();
    assert_ne!(new.id, first);
    assert!(new.counters.is_empty());
}
