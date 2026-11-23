use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
const DRC: &str = "Dragon's Rage Channeler";
fn object(card: &str, owner: mtg_core::Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(objects: Vec<SetupObject>) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        let p = g.decision_actor().unwrap();
        g.act(p, &Action::Pass).unwrap();
    }
}
fn tap(g: &mut Game<'_>, p: mtg_core::Player, id: u64, mana: Mana) {
    g.act(
        p,
        &Action::TapLand {
            source: Id(id),
            mana,
        },
    )
    .unwrap();
}
fn surveil(g: &mut Game<'_>, mill: bool) {
    let ResolutionPrompt::Surveil { cards, .. } = g.resolution_prompt(A).unwrap().unwrap() else {
        panic!()
    };
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: if mill { vec![cards[0].id] } else { vec![] },
                top: if mill { vec![] } else { vec![cards[0].id] },
            },
        },
    )
    .unwrap();
}
fn power(g: &Game<'_>) -> i32 {
    g.observe(A)
        .creatures
        .iter()
        .find(|c| c.object == Id(1))
        .unwrap()
        .power
}
fn delirium(objects: &mut Vec<SetupObject>) {
    for card in ["Island", "Lightning Bolt", "Ponder", "Grizzly Bears"] {
        objects.push(object(card, A, Zone::Graveyard));
    }
}

#[test]
fn targeted_and_instruction_spells_trigger_surveil_before_the_spell_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for instant in [false, true] {
        let mut g = Game::with_turns(
            &defs,
            &setup(vec![
                object(DRC, A, Zone::Battlefield),
                object(
                    if instant { "Mountain" } else { "Island" },
                    A,
                    Zone::Battlefield,
                ),
                object(
                    if instant { "Lightning Bolt" } else { "Ponder" },
                    A,
                    Zone::Hand,
                ),
                object("Island", A, Zone::Library),
                object("Mountain", A, Zone::Library),
            ]),
        )
        .unwrap();
        tap(&mut g, A, 2, if instant { Mana::Red } else { Mana::Blue });
        let action = if instant {
            Action::Cast {
                spell: Id(3),
                target: Target::Player(B),
                payment: [0, 0, 0, 1, 0, 0],
            }
        } else {
            Action::CastSpell {
                spell: Id(3),
                payment: [0, 1, 0, 0, 0, 0],
            }
        };
        let before = g.snapshot().clone();
        let mut illegal = action.clone();
        match &mut illegal {
            Action::Cast { payment, .. } | Action::CastSpell { payment, .. } => *payment = [0; 6],
            _ => unreachable!(),
        }
        assert!(g.act(A, &illegal).is_err());
        assert_eq!(g.snapshot(), &before);
        g.act(A, &action).unwrap();
        let view = g.observe(A);
        assert_eq!(view.stack.len(), 2);
        assert_eq!(view.state.life, [20, 20]);
        assert!(
            matches!(&view.stack[1].kind,SpellKind::TriggeredAbility {source,..} if *source==Id(1))
        );
        pair(&mut g);
        assert!(g.resolution_prompt(B).is_err());
        assert!(g.priority_prompt(A).is_err());
        surveil(&mut g, true);
        assert_eq!(g.observe(A).stack.len(), 1);
        assert_eq!(g.observe(A).state.life, [20, 20]);
        assert!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Island" && o.zone == Zone::Graveyard)
        );
    }
}

#[test]
fn lands_mana_activations_creatures_and_opponent_spells_do_not_trigger_channeler() {
    let defs = mtg_cards::turn_scenario_definitions();
    for mode in 0..4 {
        let mut g = Game::with_turns(
            &defs,
            &setup(vec![
                object(DRC, A, Zone::Battlefield),
                object("Mountain", A, Zone::Battlefield),
                object(DRC, A, Zone::Hand),
                object("Island", A, Zone::Hand),
                object("Scalding Tarn", A, Zone::Battlefield),
                object("Mountain", B, Zone::Battlefield),
                object("Lightning Bolt", B, Zone::Hand),
            ]),
        )
        .unwrap();
        match mode {
            0 => {
                tap(&mut g, A, 2, Mana::Red);
                assert!(g.observe(A).stack.is_empty());
                g.act(
                    A,
                    &Action::CastCreature {
                        spell: Id(3),
                        payment: [0, 0, 0, 1, 0, 0],
                    },
                )
                .unwrap();
            }
            1 => {
                g.act(A, &Action::PlayLand { land: Id(4) }).unwrap();
            }
            2 => {
                g.act(A, &Action::ActivateFetch { source: Id(5) }).unwrap();
            }
            _ => {
                g.act(A, &Action::Pass).unwrap();
                tap(&mut g, B, 6, Mana::Red);
                g.act(
                    B,
                    &Action::Cast {
                        spell: Id(7),
                        target: Target::Player(A),
                        payment: [0, 0, 0, 1, 0, 0],
                    },
                )
                .unwrap();
            }
        }
        assert!(
            !g.observe(A)
                .stack
                .iter()
                .any(|s| matches!(s.kind, SpellKind::TriggeredAbility { .. }))
        );
    }
}

#[test]
fn alternative_cast_triggers_after_returning_the_land() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(DRC, A, Zone::Battlefield),
            object("Mountain", B, Zone::Battlefield),
            object("Lightning Bolt", B, Zone::Hand),
            object("Island", A, Zone::Battlefield),
            object("Daze", A, Zone::Hand),
        ]),
    )
    .unwrap();
    g.act(A, &Action::Pass).unwrap();
    tap(&mut g, B, 2, Mana::Red);
    g.act(
        B,
        &Action::Cast {
            spell: Id(3),
            target: Target::Player(A),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    let bolt = g.observe(A).stack[0].object;
    g.act(B, &Action::Pass).unwrap();
    g.act(
        A,
        &Action::CastAlternative {
            spell: Id(5),
            target: Target::Object(bolt),
            alternative: AlternativePayment::ReturnLand { land: Id(4) },
        },
    )
    .unwrap();
    assert_eq!(g.observe(A).stack.len(), 3);
    assert_eq!(g.observe(A).state.own_hand[0].card, "Island");
    pair(&mut g); // Empty-library surveil completes, leaving Daze and Bolt.
    assert_eq!(g.observe(A).stack.len(), 2);
    assert_eq!(g.observe(A).progress, Progress::Active);
    pair(&mut g);
    assert_eq!(g.decision_actor(), Some(B));
    g.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        },
    )
    .unwrap();
    assert!(g.observe(A).stack.is_empty());
    assert_eq!(g.observe(A).state.life, [20, 20]);
}

#[test]
fn source_removal_leaves_the_trigger_and_stifle_counters_only_that_trigger() {
    let defs = mtg_cards::turn_scenario_definitions();
    for stifle in [false, true] {
        let mut g = Game::with_turns(
            &defs,
            &setup(vec![
                object(DRC, A, Zone::Battlefield),
                object("Mountain", A, Zone::Battlefield),
                object("Lightning Bolt", A, Zone::Hand),
                object(
                    if stifle { "Island" } else { "Mountain" },
                    B,
                    Zone::Battlefield,
                ),
                object(
                    if stifle { "Stifle" } else { "Lightning Bolt" },
                    B,
                    Zone::Hand,
                ),
                object("Island", A, Zone::Library),
            ]),
        )
        .unwrap();
        tap(&mut g, A, 2, Mana::Red);
        g.act(
            A,
            &Action::Cast {
                spell: Id(3),
                target: Target::Player(B),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        let trigger = g.observe(A).stack[1].object;
        g.act(A, &Action::Pass).unwrap();
        tap(&mut g, B, 4, if stifle { Mana::Blue } else { Mana::Red });
        g.act(
            B,
            &Action::Cast {
                spell: Id(5),
                target: Target::Object(if stifle { trigger } else { Id(1) }),
                payment: if stifle {
                    [0, 1, 0, 0, 0, 0]
                } else {
                    [0, 0, 0, 1, 0, 0]
                },
            },
        )
        .unwrap();
        pair(&mut g);
        if stifle {
            assert_eq!(g.observe(A).stack.len(), 1);
            assert_eq!(g.observe(A).creatures.len(), 1);
        } else {
            assert_eq!(g.observe(A).stack[1].object, trigger);
            assert!(g.observe(A).creatures.is_empty());
            pair(&mut g);
            surveil(&mut g, true);
        }
        pair(&mut g);
        assert_eq!(g.observe(A).state.life, [20, 17]);
        assert!(g.observe(A).stack.is_empty());
        assert_eq!(g.observe(A).state.library_sizes[0], usize::from(stifle));
    }
}

#[test]
fn delirium_counts_distinct_types_in_controllers_graveyard_not_cards_or_other_zones() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "artifact creature fixture".into(),
        Definition::GraveyardFixture {
            types: vec![CardType::Artifact, CardType::Creature],
        },
    );
    for (cards, opponent, expected) in [
        (
            vec!["artifact creature fixture", "Ponder", "Lightning Bolt"],
            false,
            3,
        ),
        (
            vec!["artifact creature fixture", "Ponder", "Ponder", "Ponder"],
            false,
            1,
        ),
        (vec!["Island", "Island", "Island", "Island"], false, 1),
        (
            vec!["Island", "Grizzly Bears", "Ponder", "Lightning Bolt"],
            true,
            1,
        ),
    ] {
        let mut objects = vec![object(DRC, A, Zone::Battlefield)];
        objects.extend(
            cards
                .iter()
                .map(|c| object(c, if opponent { B } else { A }, Zone::Graveyard)),
        );
        objects.extend([
            object("Mountain", A, Zone::Library),
            object("Lightning Bolt", A, Zone::Hand),
        ]);
        let g = Game::with_turns(&defs, &setup(objects)).unwrap();
        assert_eq!(power(&g), expected);
    }
}

#[test]
fn surveil_turns_on_delirium_before_the_original_spell_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(DRC, A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Lightning Bolt", A, Zone::Hand),
            object("Grizzly Bears", A, Zone::Library),
            object("Island", A, Zone::Graveyard),
            object("Ponder", A, Zone::Graveyard),
            object("Lightning Bolt", A, Zone::Graveyard),
        ]),
    )
    .unwrap();
    assert_eq!(power(&g), 1);
    tap(&mut g, A, 2, Mana::Red);
    g.act(
        A,
        &Action::Cast {
            spell: Id(3),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    surveil(&mut g, true);
    assert_eq!(power(&g), 3);
    assert_eq!(g.observe(A).state.life, [20, 20]);
    assert_eq!(g.observe(A).stack.len(), 1);
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 17]);
}

#[test]
fn flying_and_required_attack_apply_only_when_eligible() {
    for mode in ["ready", "reach", "defender", "summoning"] {
        let mut defs = mtg_cards::turn_scenario_definitions();
        if mode == "defender"
            && let Definition::Creature { keywords, .. } = defs.get_mut(DRC).unwrap()
        {
            keywords.insert(Keyword::Defender);
        }
        if mode == "reach"
            && let Definition::Creature { keywords, .. } = defs.get_mut("Grizzly Bears").unwrap()
        {
            keywords.insert(Keyword::Reach);
        }
        let mut objects = vec![
            object(
                DRC,
                A,
                if mode == "summoning" {
                    Zone::Hand
                } else {
                    Zone::Battlefield
                },
            ),
            object("Grizzly Bears", B, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
        ];
        delirium(&mut objects);
        let mut g = Game::with_turns(&defs, &setup(objects)).unwrap();
        if mode == "summoning" {
            tap(&mut g, A, 3, Mana::Red);
            g.act(
                A,
                &Action::CastCreature {
                    spell: Id(1),
                    payment: [0, 0, 0, 1, 0, 0],
                },
            )
            .unwrap();
            pair(&mut g);
        }
        pair(&mut g);
        pair(&mut g);
        let TurnPrompt::Attackers(prompt) = g.turn_prompt(A).unwrap().unwrap() else {
            panic!()
        };
        if mode == "summoning" || mode == "defender" {
            assert!(prompt.required.is_empty());
            assert!(prompt.candidates.is_empty());
            g.act(A, &Action::DeclareAttackers { attackers: vec![] })
                .unwrap();
            continue;
        }
        assert_eq!(prompt.required, vec![Id(1)]);
        let before = g.snapshot().clone();
        assert!(
            g.act(A, &Action::DeclareAttackers { attackers: vec![] })
                .is_err()
        );
        assert_eq!(g.snapshot(), &before);
        g.act(
            A,
            &Action::DeclareAttackers {
                attackers: vec![Id(1)],
            },
        )
        .unwrap();
        pair(&mut g);
        let TurnPrompt::Blockers(prompt) = g.turn_prompt(B).unwrap().unwrap() else {
            panic!()
        };
        assert_eq!(prompt.legal_pairs.len(), usize::from(mode == "reach"));
    }
}

#[test]
fn resolved_instant_enters_graveyard_before_lethal_damage_sbas() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "two damage fixture".into(),
        Definition::Instant {
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                required: [0, 0, 0, 1, 0, 0],
                generic: 0,
                any_color: false,
            },
            effect: Effect::Damage { amount: 2 },
        },
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(DRC, A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("two damage fixture", A, Zone::Hand),
            object("Island", A, Zone::Graveyard),
            object("Ponder", A, Zone::Graveyard),
            object("Grizzly Bears", A, Zone::Graveyard),
        ]),
    )
    .unwrap();
    tap(&mut g, A, 2, Mana::Red);
    g.act(
        A,
        &Action::Cast {
            spell: Id(3),
            target: Target::Object(Id(1)),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    assert_eq!(power(&g), 1);
    pair(&mut g);
    let creature = g.observe(A).creatures[0].clone();
    assert_eq!(
        (creature.power, creature.toughness, creature.damage),
        (3, 3, 2)
    );
}

#[test]
fn multiple_channelers_queue_one_trigger_each_with_separate_surveil_choices() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(
        &defs,
        &setup(vec![
            object(DRC, A, Zone::Battlefield),
            object(DRC, A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Lightning Bolt", A, Zone::Hand),
            object("Island", A, Zone::Library),
            object("Ponder", A, Zone::Library),
        ]),
    )
    .unwrap();
    tap(&mut g, A, 3, Mana::Red);
    g.act(
        A,
        &Action::Cast {
            spell: Id(4),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    let prompt = g.trigger_prompt(A).unwrap().unwrap();
    assert_eq!(prompt.abilities.len(), 2);
    assert_eq!(g.observe(A).stack.len(), 1);
    let order: Vec<_> = prompt.abilities.iter().rev().map(|t| t.object).collect();
    g.act(A, &Action::OrderTriggers { abilities: order })
        .unwrap();
    pair(&mut g);
    surveil(&mut g, true);
    pair(&mut g);
    let ResolutionPrompt::Surveil { cards, .. } = g.resolution_prompt(A).unwrap().unwrap() else {
        panic!()
    };
    assert_eq!(cards[0].card, "Ponder");
    surveil(&mut g, false);
    assert_eq!(g.observe(A).stack.len(), 1);
    pair(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 17]);
    assert!(g.observe(A).stack.is_empty());
}
