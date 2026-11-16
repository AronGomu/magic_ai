use mtg_core::{
    ObjectId as Id, Player,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(extra: Vec<SetupObject>) -> Setup {
    let mut objects = vec![
        object("Mishra's Bauble", B, Zone::Hand),
        object("Dragon's Rage Channeler", B, Zone::Battlefield),
        object("Consign to Memory", A, Zone::Hand),
        object("Island", A, Zone::Battlefield),
        object("Mountain", A, Zone::Battlefield),
        object("Forest", A, Zone::Battlefield),
    ];
    objects.extend(extra);
    Setup {
        active: B,
        life: [20, 20],
        objects,
    }
}
fn prepare(g: &mut Game<'_>) -> [Id; 2] {
    g.act(
        B,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    let stack = g.observe(B).stack;
    g.act(B, &Action::Pass).unwrap();
    for id in [4, 5, 6] {
        g.act(A, &Action::TapForMana { source: Id(id) }).unwrap();
    }
    [stack[0].object, stack[1].object]
}
fn cast(g: &mut Game<'_>, target: Id, times: u16) {
    g.act(
        A,
        &Action::CastReplicate {
            spell: Id(3),
            target: Target::Object(target),
            times,
            payment: match times {
                0 => [0, 1, 0, 0, 0, 0],
                1 => [0, 1, 0, 1, 0, 0],
                2 => [0, 1, 0, 1, 1, 0],
                _ => panic!(),
            },
        },
    )
    .unwrap();
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn choose(g: &mut Game<'_>, target: Option<Id>) {
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: target.map(Target::Object),
            },
        },
    )
    .unwrap();
}
fn zones(g: &Game<'_>, player: Player, zone: Zone) -> Vec<String> {
    g.observe(player)
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.owner == player && o.zone == zone)
        .map(|o| o.card)
        .collect()
}

#[test]
fn normal_cast_has_no_replicate_trigger_and_metadata_is_blue_instant() {
    let defs = mtg_cards::turn_scenario_definitions();
    let def = &defs["Consign to Memory"];
    assert_eq!(def.colors(), [Color::Blue].into());
    assert_eq!(def.card_types(), [CardType::Instant].into());
    for legacy_action in [false, true] {
        let mut g = Game::with_turns(&defs, &setup(vec![])).unwrap();
        let ids = prepare(&mut g);
        let prompt = g.cast_prompt(A, Id(3)).unwrap();
        assert_eq!(prompt.targets, ids.map(Target::Object));
        assert_eq!(
            prompt.replicate.unwrap(),
            ReplicatePrompt {
                cost: ManaCost {
                    hybrid: [0; 10],
                    phyrexian: [0; 5],
                    required: [0; 6],
                    generic: 1
                },
                maximum: 2
            }
        );
        assert!(g.cast_prompt(B, Id(3)).is_err());
        if legacy_action {
            g.act(
                A,
                &Action::Cast {
                    spell: Id(3),
                    target: Target::Object(ids[0]),
                    payment: [0, 1, 0, 0, 0, 0],
                },
            )
            .unwrap();
        } else {
            cast(&mut g, ids[0], 0);
        }
        assert_eq!(g.observe(A).stack.len(), 3);
        pair(&mut g);
        assert_eq!(g.observe(A).stack.len(), 1);
        assert_eq!(zones(&g, A, Zone::Graveyard), ["Consign to Memory"]);
    }
}

#[test]
fn copies_keep_paid_count_choose_targets_and_cease_without_becoming_cards() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(vec![])).unwrap();
    let ids = prepare(&mut g);
    cast(&mut g, ids[0], 2);
    let v = g.observe(A);
    assert_eq!(v.mana[0], [0; 6]);
    assert_eq!(v.stack.len(), 4);
    assert!(v.stack[3].kind.is_triggered_ability());
    assert!(matches!(
        v.stack[2].kind,
        SpellKind::ReplicatedTargeted {
            replicate_count: 2,
            ..
        }
    ));
    pair(&mut g);
    assert_eq!(g.decision_actor(), Some(A));
    assert!(g.priority_prompt(A).is_err());
    assert!(g.resolution_prompt(B).is_err());
    for (target, remaining) in [(Some(ids[1]), 2), (None, 1)] {
        let ResolutionPrompt::CopyTarget {
            remaining: actual,
            targets,
            ..
        } = g.resolution_prompt(A).unwrap().unwrap()
        else {
            panic!()
        };
        assert_eq!(actual, remaining);
        assert_eq!(
            targets,
            vec![
                Target::Object(ids[0]),
                Target::Object(ids[1]),
                Target::Object(v.stack[3].object)
            ]
        );
        let before = g.snapshot().clone();
        for action in [
            Action::Pass,
            Action::Resolve {
                choice: ResolutionChoice::CopyTarget {
                    target: Some(Target::Player(B)),
                },
            },
        ] {
            assert!(g.act(A, &action).is_err());
            assert_eq!(g.snapshot(), &before);
        }
        choose(&mut g, target);
    }
    let copies: Vec<_> = g
        .observe(A)
        .state
        .public_objects
        .into_iter()
        .filter(|o| o.spell_copy)
        .collect();
    assert_eq!(copies.len(), 2);
    assert!(
        copies
            .iter()
            .all(|o| o.owner == A && o.controller == A && !o.token && o.zone == Zone::Stack)
    );
    assert_eq!(g.observe(A).stack.len(), 5);
    for _ in 0..3 {
        pair(&mut g);
    }
    assert!(g.observe(A).stack.is_empty());
    assert_eq!(zones(&g, A, Zone::Graveyard), ["Consign to Memory"]);
    assert_eq!(zones(&g, B, Zone::Graveyard), ["Mishra's Bauble"]);
    assert!(
        !g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.spell_copy)
    );
    assert_eq!(g.observe(A).state.hand_sizes, [0, 0]);
}

#[test]
fn original_countered_still_copies_using_last_known_cast_decisions() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object("Force of Will", B, Zone::Hand),
            object("Hydroblast", B, Zone::Hand),
        ]),
    )
    .unwrap();
    let ids = prepare(&mut g);
    cast(&mut g, ids[0], 1);
    let original = g.observe(A).stack[2].object;
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::CastAlternative {
            spell: Id(7),
            target: Target::Object(original),
            alternative: AlternativePayment::ExileCard { card: Id(8) },
        },
    )
    .unwrap();
    pair(&mut g); // Channeler also triggers for the opposing Force of Will.
    pair(&mut g);
    assert_eq!(zones(&g, A, Zone::Graveyard), ["Consign to Memory"]);
    pair(&mut g);
    choose(&mut g, Some(ids[1]));
    let copy = g.observe(A).stack.last().unwrap().clone();
    assert!(
        matches!(copy.kind, SpellKind::ReplicatedTargeted { replicate_count: 1, target, .. } if target == Target::Object(ids[1]))
    );
    pair(&mut g);
    assert_eq!(
        g.observe(A)
            .stack
            .iter()
            .map(|s| s.object)
            .collect::<Vec<_>>(),
        [ids[0]]
    );
    assert!(
        !g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.spell_copy)
    );
}

#[test]
fn stifling_replicate_does_not_counter_original() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object("Stifle", A, Zone::Hand),
            object("Island", A, Zone::Battlefield),
        ]),
    )
    .unwrap();
    let ids = prepare(&mut g);
    cast(&mut g, ids[0], 1);
    let trigger = g.observe(A).stack.last().unwrap().object;
    g.act(A, &Action::TapForMana { source: Id(8) }).unwrap();
    assert_eq!(
        g.cast_prompt(A, Id(7)).unwrap().targets,
        [Target::Object(ids[1]), Target::Object(trigger)]
    );
    g.act(
        A,
        &Action::Cast {
            spell: Id(7),
            target: Target::Object(trigger),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert!(g.resolution_prompt(A).unwrap().is_none());
    assert_eq!(g.observe(A).stack.len(), 3);
    pair(&mut g);
    assert_eq!(g.observe(A).stack.len(), 1);
}

#[test]
fn stale_original_target_can_be_retained_but_cannot_be_chosen_as_a_new_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object("Force of Will", A, Zone::Hand),
            object("Hydroblast", A, Zone::Hand),
        ]),
    )
    .unwrap();
    let ids = prepare(&mut g);
    cast(&mut g, ids[0], 1);
    g.act(
        A,
        &Action::CastAlternative {
            spell: Id(7),
            target: Target::Object(ids[0]),
            alternative: AlternativePayment::ExileCard { card: Id(8) },
        },
    )
    .unwrap();
    pair(&mut g);
    pair(&mut g);
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::CopyTarget {
                    target: Some(Target::Object(ids[0]))
                }
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot(), &before);
    choose(&mut g, None);
    pair(&mut g);
    pair(&mut g);
    assert_eq!(g.observe(A).stack.len(), 1);
    assert_eq!(g.observe(A).stack[0].object, ids[1]);
}

#[test]
fn invalid_counts_payments_targets_and_nonreplicate_actions_roll_back() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(vec![])).unwrap();
    let ids = prepare(&mut g);
    let before = g.snapshot().clone();
    for action in [
        Action::CastReplicate {
            spell: Id(3),
            target: Target::Object(ids[0]),
            times: 3,
            payment: [0, 1, 0, 1, 1, 0],
        },
        Action::CastReplicate {
            spell: Id(3),
            target: Target::Object(ids[0]),
            times: 1,
            payment: [0, 1, 0, 0, 0, 0],
        },
        Action::CastReplicate {
            spell: Id(3),
            target: Target::Object(ids[0]),
            times: 0,
            payment: [0, 1, 0, 1, 0, 0],
        },
        Action::CastReplicate {
            spell: Id(3),
            target: Target::Object(Id(4)),
            times: 1,
            payment: [0, 1, 0, 1, 0, 0],
        },
        Action::CastReplicate {
            spell: Id(1),
            target: Target::Object(ids[0]),
            times: 1,
            payment: [0, 1, 0, 1, 0, 0],
        },
        Action::CastAlternative {
            spell: Id(3),
            target: Target::Object(ids[0]),
            alternative: AlternativePayment::ReturnLand { land: Id(4) },
        },
    ] {
        assert!(g.act(A, &action).is_err(), "{action:?}");
        assert_eq!(g.snapshot(), &before);
    }
}

#[test]
fn triggered_abilities_are_legal_but_activated_abilities_and_colored_spells_are_not() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = setup(vec![
        object("Dragon's Rage Channeler", B, Zone::Battlefield),
        object("Lightning Bolt", B, Zone::Hand),
        object("Mountain", B, Zone::Battlefield),
        object("Mishra's Bauble", B, Zone::Battlefield),
    ]);
    input.objects[0].zone = Zone::Graveyard;
    input.objects[1].zone = Zone::Graveyard;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(
        B,
        &Action::ActivateArtifact {
            source: Id(10),
            target: A,
        },
    )
    .unwrap();
    let activated = g.observe(B).stack[0].object;
    g.act(B, &Action::TapForMana { source: Id(9) }).unwrap();
    g.act(
        B,
        &Action::Cast {
            spell: Id(8),
            target: Target::Player(A),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    let v = g.observe(B);
    assert_eq!(v.stack.len(), 3);
    let colored = v.stack[1].object;
    let triggered = v.stack[2].object;
    g.act(B, &Action::Pass).unwrap();
    g.act(A, &Action::TapForMana { source: Id(4) }).unwrap();
    assert_eq!(
        g.cast_prompt(A, Id(3)).unwrap().targets,
        [Target::Object(triggered)]
    );
    for bad in [activated, colored] {
        let before = g.snapshot().clone();
        assert_eq!(
            g.act(
                A,
                &Action::Cast {
                    spell: Id(3),
                    target: Target::Object(bad),
                    payment: [0, 1, 0, 0, 0, 0]
                }
            ),
            Err(Error::Target)
        );
        assert_eq!(g.snapshot(), &before);
    }
    cast(&mut g, triggered, 0);
    pair(&mut g);
    assert_eq!(g.observe(A).stack.len(), 2);
    assert_eq!(g.observe(A).stack[0].object, activated);
}

#[test]
fn copied_spells_can_be_countered_to_exile_without_exiling_a_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object("Force of Negation", A, Zone::Hand),
            object("Hydroblast", A, Zone::Hand),
        ]),
    )
    .unwrap();
    let ids = prepare(&mut g);
    cast(&mut g, ids[0], 1);
    pair(&mut g);
    choose(&mut g, Some(ids[1]));
    let copy = g.observe(A).stack.last().unwrap().object;
    g.act(B, &Action::Pass).unwrap();
    assert!(
        g.cast_prompt(A, Id(7))
            .unwrap()
            .targets
            .contains(&Target::Object(copy))
    );
    g.act(
        A,
        &Action::CastAlternative {
            spell: Id(7),
            target: Target::Object(copy),
            alternative: AlternativePayment::ExileCard { card: Id(8) },
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(zones(&g, A, Zone::Exile), ["Hydroblast"]);
    assert!(
        !g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.spell_copy)
    );
    assert_eq!(g.observe(A).stack.len(), 3);
    pair(&mut g);
    assert_eq!(g.observe(A).stack[0].object, ids[1]);
}

#[test]
fn copies_do_not_cast_again_and_replicate_orders_with_other_cast_triggers() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![object(
            "Dragon's Rage Channeler",
            A,
            Zone::Battlefield,
        )]),
    )
    .unwrap();
    let ids = prepare(&mut g);
    cast(&mut g, ids[0], 2);
    let prompt = g.trigger_prompt(A).unwrap().unwrap();
    assert_eq!(prompt.abilities.len(), 2);
    assert!(g.priority_prompt(A).is_err());
    // Detection order is Channeler, then replicate; put replicate on top.
    g.act(
        A,
        &Action::OrderTriggers {
            abilities: prompt.abilities.iter().map(|s| s.object).collect(),
        },
    )
    .unwrap();
    pair(&mut g);
    choose(&mut g, Some(ids[1]));
    choose(&mut g, None);
    assert!(g.trigger_prompt(A).unwrap().is_none());
    assert_eq!(g.observe(A).stack.len(), 6);
    assert_eq!(
        g.observe(A)
            .stack
            .iter()
            .filter(|s| s.kind.is_triggered_ability())
            .count(),
        2
    );
    for _ in 0..4 {
        pair(&mut g);
    }
    assert!(g.observe(A).stack.is_empty());
}

#[test]
fn colorless_creature_spell_is_a_legal_target_and_replicate_does_not_require_sorcery_timing() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "colorless fixture".into(),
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
    );
    let mut input = setup(vec![]);
    input.objects[0].card = "colorless fixture".into();
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(
        B,
        &Action::CastCreature {
            spell: Id(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    let target = g.observe(A).stack[0].object;
    g.act(B, &Action::Pass).unwrap();
    g.act(A, &Action::TapForMana { source: Id(4) }).unwrap();
    assert_eq!(
        g.cast_prompt(A, Id(3)).unwrap().targets,
        [Target::Object(target)]
    );
    cast(&mut g, target, 0);
    pair(&mut g);
    assert_eq!(zones(&g, B, Zone::Graveyard), ["colorless fixture"]);
}

#[test]
fn a_copy_can_target_the_replicate_ability_while_it_is_resolving() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(vec![])).unwrap();
    let ids = prepare(&mut g);
    cast(&mut g, ids[0], 1);
    let trigger = g.observe(A).stack.last().unwrap().object;
    pair(&mut g);
    let ResolutionPrompt::CopyTarget { targets, .. } = g.resolution_prompt(A).unwrap().unwrap()
    else {
        panic!()
    };
    assert!(targets.contains(&Target::Object(trigger)));
    assert_eq!(g.observe(A).stack.last().unwrap().object, trigger);
    choose(&mut g, Some(trigger));
    assert!(!g.observe(A).stack.iter().any(|s| s.object == trigger));
    // The copy retained its target, which ceased to exist as resolution finished.
    pair(&mut g);
    assert_eq!(g.observe(A).stack.len(), 3);
    pair(&mut g);
    assert_eq!(g.observe(A).stack[0].object, ids[1]);
}
