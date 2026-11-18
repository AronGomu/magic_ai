use mtg_core::{Player, Zone, game::*};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy};
use mtg_replay::rules::{Case, Flow, Source};
use mtg_runner::{policy_step, self_play};

fn case(objects: Vec<SetupObject>) -> Case {
    Case {
        schema: 5,
        flow: Flow::Turns,
        name: "policy-regression".into(),
        source: Source {
            engine: "project".into(),
            revision: "test".into(),
            file: "self_play.rs".into(),
            method: "test".into(),
            license: "project".into(),
        },
        setup: Some(Setup {
            active: Player::One,
            life: [20, 20],
            objects,
        }),
        opening: None,
        random_outcomes: vec![],
        decisions: vec![],
        assertions: vec![],
    }
}
fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn creature(power: i16, keywords: Vec<Keyword>) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        abilities: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power,
            toughness: 3,
        },
        keywords: keywords.into_iter().collect(),
    }
}
#[test]
fn generated_combats_make_legal_choices_and_verify_replay() {
    for keywords in [
        vec![],
        vec![Keyword::Menace],
        vec![Keyword::Trample],
        vec![Keyword::Trample, Keyword::Deathtouch],
        vec![Keyword::FirstStrike],
        vec![Keyword::DoubleStrike],
        vec![Keyword::Flying],
    ] {
        for blockers in 0..=3 {
            let mut defs = mtg_cards::turn_scenario_definitions();
            defs.insert("attacker".into(), creature(7, keywords.clone()));
            defs.insert("blocker".into(), creature(1, vec![]));
            let mut objects = vec![object("attacker", Player::One, Zone::Battlefield)];
            for _ in 0..blockers {
                objects.push(object("blocker", Player::Two, Zone::Battlefield));
            }
            // Enough draws for combat to finish the game, including blocked attacks.
            for owner in [Player::One, Player::Two] {
                for _ in 0..10 {
                    objects.push(object("Island", owner, Zone::Library));
                }
            }
            let input = case(objects);
            let first = self_play(input.clone(), &defs, 2000, 1000).unwrap();
            assert_eq!(first, self_play(input, &defs, 2000, 1000).unwrap());
            assert!(
                first
                    .case
                    .decisions
                    .iter()
                    .any(|d| matches!(d.action, Action::AssignCombatDamage { .. }))
            );
        }
    }
}
#[test]
fn cantrips_cast_and_resolve_under_policy_control() {
    let defs = mtg_cards::turn_scenario_definitions();
    for spell in ["Brainstorm", "Ponder", "Stock Up"] {
        let mut objects = vec![object(spell, Player::One, Zone::Hand)];
        for _ in 0..3 {
            objects.push(object("Island", Player::One, Zone::Battlefield));
        }
        for _ in 0..8 {
            objects.push(object("Island", Player::One, Zone::Library));
        }
        let recording = self_play(case(objects), &defs, 500, 1000).unwrap();
        assert!(
            recording
                .case
                .decisions
                .iter()
                .any(|d| matches!(&d.action, Action::PayWithManaAbilities { action, .. } if matches!(**action, Action::CastSpell { .. })))
        );
        assert!(
            recording
                .case
                .decisions
                .iter()
                .any(|d| matches!(d.action, Action::Resolve { .. }))
        );
    }
}
#[test]
fn opening_through_game_end_is_repeatable_and_bounded() {
    let mut input: Case = serde_json::from_str(include_str!(
        "../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
    ))
    .unwrap();
    input.opening.as_mut().unwrap().random_outcomes = vec![0; 1000];
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(
        self_play(input.clone(), &defs, 1, 1000)
            .unwrap_err()
            .contains("decision limit")
    );
    let first = self_play(input.clone(), &defs, 10000, 1000).unwrap();
    assert_eq!(first, self_play(input, &defs, 10000, 1000).unwrap());
}
#[test]
fn budget_failure_cannot_commit_half_a_cast() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Ponder", Player::One, Zone::Hand),
        object("Island", Player::One, Zone::Battlefield),
    ]);
    let mut game = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    policy_step(&mut game, &mut policy, &mut WorkBudget { remaining: 100 }).unwrap();
    let before = game.snapshot().clone();
    assert!(policy_step(&mut game, &mut policy, &mut WorkBudget { remaining: 1 }).is_err());
    assert_eq!(game.snapshot(), &before);
}

#[test]
fn hidden_opponent_cards_and_privileged_reads_do_not_change_decisions() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Ponder", Player::One, Zone::Hand),
        object("Island", Player::One, Zone::Battlefield),
        object("Island", Player::Two, Zone::Hand),
    ]);
    let mut changed = input.setup.clone().unwrap();
    changed.objects[2].card = "Counterspell".into();
    let mut a = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    let mut b = Game::with_turns(&defs, &changed).unwrap();
    let mut pa = ControlledPolicy::new(&defs);
    let mut pb = ControlledPolicy::new(&defs);
    for _ in 0..2 {
        assert_ne!(a.snapshot(), b.snapshot());
        let mut ba = WorkBudget { remaining: 100 };
        let mut bb = ba;
        assert_eq!(
            policy_step(&mut a, &mut pa, &mut ba).unwrap(),
            policy_step(&mut b, &mut pb, &mut bb).unwrap()
        );
        assert_eq!(ba.remaining, bb.remaining);
    }
}

#[test]
fn autonomous_dual_mana_choice_pays_blue_cost_and_replays() {
    let defs = mtg_cards::turn_scenario_definitions();
    for land in [
        "Volcanic Island",
        "Tundra",
        "Underground Sea",
        "Tropical Island",
    ] {
        let input = case(vec![
            object("Brainstorm", Player::One, Zone::Hand),
            object(land, Player::One, Zone::Battlefield),
            object("Forest", Player::One, Zone::Library),
            object("Mountain", Player::One, Zone::Library),
            object("Island", Player::One, Zone::Library),
        ]);
        let recording = self_play(input.clone(), &defs, 500, 1000).unwrap();
        assert_eq!(recording, self_play(input, &defs, 500, 1000).unwrap());
        assert!(recording.case.decisions.iter().any(|d| matches!(
            &d.action,
            Action::PayWithManaAbilities { action, abilities }
                if matches!(**action, Action::CastSpell { .. })
                    && matches!(abilities.as_slice(), [ManaUse { mana: Mana::Blue, .. }])
        )));
        assert!(
            recording
                .case
                .decisions
                .iter()
                .any(|d| matches!(d.action, Action::Resolve { .. }))
        );
        mtg_replay::rules::verify(&recording, &defs).unwrap();
    }
}
#[test]
fn mana_stage_budget_failure_leaves_game_unchanged() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Brainstorm", Player::One, Zone::Hand),
        object("Volcanic Island", Player::One, Zone::Battlefield),
    ]);
    let mut g = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    let before = g.snapshot().clone();
    let mut policy = ControlledPolicy::new(&defs);
    assert!(policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 1 }).is_err());
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn fetch_policy_finishes_with_reproducible_search_and_shuffle() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut input = case(vec![
        object("Flooded Strand", Player::One, Zone::Hand),
        object("Ponder", Player::One, Zone::Hand),
        object("Tundra", Player::One, Zone::Library),
        object("Island", Player::One, Zone::Library),
        object("Island", Player::One, Zone::Library),
    ]);
    input.random_outcomes = vec![0; 10];
    let first = self_play(input.clone(), &defs, 500, 1000).unwrap();
    assert_eq!(first, self_play(input, &defs, 500, 1000).unwrap());
    assert!(
        first
            .case
            .decisions
            .iter()
            .any(|d| matches!(d.action, Action::ActivateFetch { .. }))
    );
    assert!(first.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::Resolve {
            choice: ResolutionChoice::SearchLand { .. }
        }
    )));
    assert!(
        first
            .case
            .decisions
            .iter()
            .any(|d| matches!(&d.action, Action::PayWithManaAbilities { action, .. } if matches!(**action, Action::CastSpell { .. })))
    );
}

#[test]
fn autonomous_wasteland_uses_opposing_nonbasic_and_replays() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Wasteland", Player::One, Zone::Hand),
        object("Tundra", Player::Two, Zone::Battlefield),
    ]);
    let first = self_play(input.clone(), &defs, 500, 1000).unwrap();
    assert_eq!(first, self_play(input, &defs, 500, 1000).unwrap());
    assert!(first.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::ActivateLand {
            target: Target::Object(mtg_core::ObjectId(2)),
            ..
        }
    )));
    mtg_replay::rules::verify(&first, &defs).unwrap();
}
#[test]
fn ability_target_selection_budget_failure_is_atomic_and_policy_preserves_own_lands() {
    let defs = mtg_cards::turn_scenario_definitions();
    for owner in [Player::One, Player::Two] {
        let input = case(vec![
            object("Wasteland", Player::One, Zone::Battlefield),
            object("Tundra", owner, Zone::Battlefield),
        ]);
        let mut g = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        let before = g.snapshot().clone();
        assert!(
            policy_step(
                &mut g,
                &mut policy,
                &mut WorkBudget {
                    remaining: if owner == Player::Two { 3 } else { 2 }
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
        let decision =
            policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 100 }).unwrap();
        assert_eq!(
            matches!(decision.action, Action::ActivateLand { .. }),
            owner == Player::Two
        );
    }
}

#[test]
fn removal_policy_prefers_enemy_creature_and_preserves_own_only_target() {
    let defs = mtg_cards::turn_scenario_definitions();
    for enemy in [false, true] {
        let mut objects = vec![
            object("Plains", Player::One, Zone::Battlefield),
            object("Swords to Plowshares", Player::One, Zone::Hand),
            object("Craw Wurm", Player::One, Zone::Battlefield),
        ];
        if enemy {
            objects.push(object("Grizzly Bears", Player::Two, Zone::Battlefield));
        }
        let input = case(objects);
        let mut g = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        if !enemy {
            let before = g.snapshot().clone();
            assert!(policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 2 }).is_err());
            assert_eq!(g.snapshot(), &before);
            assert_eq!(
                policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 1000 })
                    .unwrap()
                    .action,
                Action::Pass
            );
            assert!(
                !g.observe(Player::One)
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == "Plains")
                    .unwrap()
                    .tapped
            );
            continue;
        }
        policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 1000 }).unwrap();
        let before = g.snapshot().clone();
        assert!(policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 2 }).is_err());
        assert_eq!(g.snapshot(), &before);
        let choice = policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 1000 }).unwrap();
        if enemy {
            assert!(matches!(
                choice.action,
                Action::Cast {
                    target: Target::Object(mtg_core::ObjectId(4)),
                    ..
                }
            ));
            let record = self_play(input.clone(), &defs, 500, 1000).unwrap();
            assert_eq!(record, self_play(input, &defs, 500, 1000).unwrap());
            assert!(record.checkpoints.iter().any(|c| {
                c.observations[0]
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Grizzly Bears" && o.zone == Zone::Exile)
            }));
        } else {
            assert_eq!(choice.action, Action::Pass);
        }
    }
}

#[test]
fn declining_friendly_removal_does_not_prevent_another_cast() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Plains", Player::One, Zone::Battlefield),
        object("Forest", Player::One, Zone::Battlefield),
        object("Swords to Plowshares", Player::One, Zone::Hand),
        object("Grizzly Bears", Player::One, Zone::Hand),
        object("Craw Wurm", Player::One, Zone::Battlefield),
    ]);
    let mut g = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    for _ in 0..2 {
        policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 1000 }).unwrap();
    }
    let decision = policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 1000 }).unwrap();
    assert!(matches!(
        decision.action,
        Action::CastCreature {
            spell: mtg_core::ObjectId(4),
            ..
        }
    ));
    assert!(
        g.observe(Player::One)
            .state
            .own_hand
            .iter()
            .any(|o| o.card == "Swords to Plowshares")
    );
}

#[test]
fn policy_uses_daze_alternative_and_pays_tax_through_resolution_mana_prompt() {
    let defs = mtg_cards::turn_scenario_definitions();
    for spare_land in [false, true] {
        let mut objects = vec![
            object("Mountain", Player::One, Zone::Battlefield),
            object("Lightning Bolt", Player::One, Zone::Hand),
            object("Island", Player::Two, Zone::Battlefield),
            object("Daze", Player::Two, Zone::Hand),
        ];
        if spare_land {
            objects.push(object("Forest", Player::One, Zone::Battlefield));
        }
        let input = case(objects);
        let record = self_play(input.clone(), &defs, 500, 1000).unwrap();
        assert_eq!(record, self_play(input, &defs, 500, 1000).unwrap());
        assert!(
            record
                .case
                .decisions
                .iter()
                .any(|d| matches!(d.action, Action::CastAlternative { .. }))
        );
        assert!(record.case.decisions.iter().any(|d| match &d.action {
            Action::Resolve {
                choice: ResolutionChoice::PayMana { payment: None },
            } => !spare_land,
            Action::PayWithManaAbilities { action, abilities } =>
                spare_land
                    && matches!(
                        **action,
                        Action::Resolve {
                            choice: ResolutionChoice::PayMana { payment: Some(_) }
                        }
                    )
                    && abilities.len() == 1,
            _ => false,
        }));
        assert!(!record.case.decisions.iter().any(|d| matches!(
            d.action,
            Action::Resolve {
                choice: ResolutionChoice::TapMana { .. }
            }
        )));
    }
}

#[test]
fn force_policy_pays_both_costs_atomically_and_replays() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Mountain", Player::One, Zone::Battlefield),
        object("Lightning Bolt", Player::One, Zone::Hand),
        object("Force of Will", Player::Two, Zone::Hand),
        object("Brainstorm", Player::Two, Zone::Hand),
    ]);
    let record = self_play(input.clone(), &defs, 500, 1000).unwrap();
    assert_eq!(record, self_play(input.clone(), &defs, 500, 1000).unwrap());
    let index = record
        .case
        .decisions
        .iter()
        .position(|d| {
            matches!(
                d.action,
                Action::CastAlternative {
                    alternative: AlternativePayment::ExileCard { .. },
                    ..
                }
            )
        })
        .unwrap();
    assert_eq!(
        record.checkpoints[index + 1].observations[0].state.life,
        [20, 19]
    );
    assert!(
        record.checkpoints[index + 1].observations[0]
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Brainstorm" && o.zone == Zone::Exile)
    );
    let mut g = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    for d in &record.case.decisions[..index] {
        g.act(d.actor, &d.action).unwrap();
    }
    let before = g.snapshot().clone();
    let mut policy = ControlledPolicy::new(&defs);
    assert!(policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10 }).is_err());
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn policy_orders_entry_triggers_and_resolves_surveil_with_bounded_work() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    if let Definition::TriggeredLand { enter_triggers, .. } =
        defs.get_mut("Thundering Falls").unwrap()
    {
        enter_triggers.push(TriggeredAbility {
            instructions: vec![Instruction::Draw { count: 1 }],
        });
    }
    let input = case(vec![
        object("Thundering Falls", Player::One, Zone::Hand),
        object("Island", Player::One, Zone::Library),
        object("Mountain", Player::One, Zone::Library),
    ]);
    let first = self_play(input.clone(), &defs, 200, 1000).unwrap();
    assert_eq!(first, self_play(input.clone(), &defs, 200, 1000).unwrap());
    assert!(
        first
            .case
            .decisions
            .iter()
            .any(|d| matches!(d.action, Action::OrderTriggers { .. }))
    );
    assert!(first.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::Resolve {
            choice: ResolutionChoice::Surveil { .. }
        }
    )));
    let mut game = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    game.act(
        Player::One,
        &Action::PlayLand {
            land: mtg_core::ObjectId(1),
        },
    )
    .unwrap();
    let before = game.snapshot().clone();
    assert!(
        policy_step(
            &mut game,
            &mut ControlledPolicy::new(&defs),
            &mut WorkBudget { remaining: 1 }
        )
        .is_err()
    );
    assert_eq!(game.snapshot(), &before);
}

#[test]
fn channeler_policy_orders_cast_triggers_and_obeys_delirium_attack_requirement() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object("Dragon's Rage Channeler", Player::One, Zone::Battlefield),
        object("Dragon's Rage Channeler", Player::One, Zone::Battlefield),
        object("Mountain", Player::One, Zone::Battlefield),
        object("Lightning Bolt", Player::One, Zone::Hand),
        object("Grizzly Bears", Player::Two, Zone::Battlefield),
    ];
    for card in ["Island", "Ponder", "Grizzly Bears"] {
        objects.push(object(card, Player::One, Zone::Graveyard));
    }
    for _ in 0..12 {
        objects.push(object("Island", Player::One, Zone::Library));
        objects.push(object("Forest", Player::Two, Zone::Library));
    }
    let input = case(objects);
    let first = self_play(input.clone(), &defs, 1000, 2000).unwrap();
    assert_eq!(first, self_play(input, &defs, 1000, 2000).unwrap());
    assert_eq!(
        first.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(Player::One)
    );
    assert!(
        first
            .case
            .decisions
            .iter()
            .any(|d| matches!(d.action, Action::OrderTriggers { .. }))
    );
    assert!(first.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::Resolve {
            choice: ResolutionChoice::Surveil { .. }
        }
    )));
    assert!(
        first.checkpoints.iter().any(
            |c| matches!(&c.turn_prompt,Some(TurnPrompt::Attackers(p)) if p.required.len()==2)
        )
    );
}

#[test]
fn heat_policy_casts_against_opposing_creatures_and_keeps_it_with_only_friendly_targets() {
    let defs = mtg_cards::turn_scenario_definitions();
    for opponent in [false, true] {
        let mut objects = vec![
            object("Craw Wurm", Player::One, Zone::Battlefield),
            object("Mountain", Player::One, Zone::Battlefield),
            object("Unholy Heat", Player::One, Zone::Hand),
        ];
        if opponent {
            objects.push(object("Grizzly Bears", Player::Two, Zone::Battlefield));
        }
        for _ in 0..12 {
            objects.push(object("Island", Player::One, Zone::Library));
            objects.push(object("Forest", Player::Two, Zone::Library));
        }
        let input = case(objects);
        let record = self_play(input.clone(), &defs, 1000, 2000).unwrap();
        assert_eq!(record, self_play(input, &defs, 1000, 2000).unwrap());
        assert_eq!(
            record.checkpoints.last().unwrap().observations[0].progress,
            Progress::Winner(Player::One)
        );
        let heat_targets: Vec<_> = record
            .case
            .decisions
            .iter()
            .filter_map(|decision| {
                let action = match &decision.action {
                    Action::PayWithManaAbilities { action, .. } => action.as_ref(),
                    action => action,
                };
                match action {
                    Action::Cast {
                        spell: mtg_core::ObjectId(3),
                        target,
                        ..
                    } => Some(target.clone()),
                    _ => None,
                }
            })
            .collect();
        let expected = if opponent {
            vec![Target::Object(mtg_core::ObjectId(4))]
        } else {
            vec![]
        };
        assert_eq!(heat_targets, expected);
    }
}

#[test]
fn bauble_policy_casts_activates_looks_and_resolves_delayed_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object("Mishra's Bauble", Player::One, Zone::Hand),
        object("Craw Wurm", Player::One, Zone::Battlefield),
    ];
    for _ in 0..12 {
        objects.push(object("Island", Player::One, Zone::Library));
        objects.push(object("Forest", Player::Two, Zone::Library));
    }
    let input = case(objects);
    let record = self_play(input.clone(), &defs, 1000, 2000).unwrap();
    assert_eq!(record, self_play(input, &defs, 1000, 2000).unwrap());
    assert_eq!(
        record.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(Player::One)
    );
    assert!(record.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::CastSpell {
            spell: mtg_core::ObjectId(1),
            ..
        }
    )));
    assert!(record.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::ActivateArtifact {
            target: Player::Two,
            ..
        }
    )));
    assert!(record.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::Resolve {
            choice: ResolutionChoice::AcknowledgeLook
        }
    )));
    assert!(
        record
            .checkpoints
            .iter()
            .any(|c| c.observations[0].delayed_triggers.len() == 1)
    );
    assert!(record.checkpoints.iter().any(|c| {
        c.observations[0]
            .turn
            .as_ref()
            .is_some_and(|t| t.active == Player::Two && t.step == Step::Upkeep)
            && c.observations[0].state.own_hand.len() == 1
    }));
}

#[test]
fn bounce_policy_prefers_enemy_permanents_and_can_bounce_own_when_none_exist() {
    let defs = mtg_cards::turn_scenario_definitions();
    for opponent in [false, true] {
        let mut objects = vec![
            object("Island", Player::One, Zone::Battlefield),
            object("Boomerang Basics", Player::One, Zone::Hand),
            object("Grizzly Bears", Player::One, Zone::Battlefield),
        ];
        if opponent {
            objects.push(object("Craw Wurm", Player::Two, Zone::Battlefield));
        }
        let input = case(objects);
        let mut game = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        let mut budget = WorkBudget { remaining: 2000 };
        policy_step(&mut game, &mut policy, &mut budget).unwrap();
        let decision = policy_step(&mut game, &mut policy, &mut budget).unwrap();
        assert!(
            matches!(decision.action, Action::Cast { target: Target::Object(id), .. } if id == mtg_core::ObjectId(if opponent {4} else {3}))
        );
    }
}

#[test]
fn flow_state_policy_finishes_private_selection_and_a_reproducible_game() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object("Island", Player::One, Zone::Battlefield),
        object("Island", Player::One, Zone::Battlefield),
        object("Flow State", Player::One, Zone::Hand),
        object("Craw Wurm", Player::One, Zone::Battlefield),
        object("Lightning Bolt", Player::One, Zone::Graveyard),
        object("Ponder", Player::One, Zone::Graveyard),
    ];
    for _ in 0..12 {
        objects.push(object("Island", Player::One, Zone::Library));
        objects.push(object("Forest", Player::Two, Zone::Library));
    }
    let input = case(objects);
    let record = self_play(input.clone(), &defs, 1000, 2000).unwrap();
    assert_eq!(record, self_play(input, &defs, 1000, 2000).unwrap());
    assert_eq!(
        record.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(Player::One)
    );
    assert!(record.case.decisions.iter().any(|d| matches!(&d.action, Action::Resolve { choice: ResolutionChoice::Keep {hand, bottom} } if hand.len() == 2 && bottom.len() == 1)));
}

#[test]
fn cutter_policy_creates_attaches_and_attacks_with_prowess_token() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object("Cori-Steel Cutter", Player::One, Zone::Battlefield),
        object("Grizzly Bears", Player::Two, Zone::Battlefield),
    ];
    for _ in 0..3 {
        objects.push(object("Mountain", Player::One, Zone::Battlefield));
        objects.push(object("Lightning Bolt", Player::One, Zone::Hand));
    }
    for _ in 0..16 {
        objects.push(object("Mountain", Player::One, Zone::Library));
        objects.push(object("Forest", Player::Two, Zone::Library));
    }
    let input = case(objects);
    let record = self_play(input.clone(), &defs, 1500, 4000).unwrap();
    assert_eq!(record, self_play(input, &defs, 1500, 4000).unwrap());
    assert_eq!(
        record.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(Player::One)
    );
    assert!(record.case.decisions.iter().any(|d| matches!(
        d.action,
        Action::Resolve {
            choice: ResolutionChoice::Attach { attach: true }
        }
    )));
    assert!(
        record
            .checkpoints
            .iter()
            .any(|c| c.observations[0].creatures.iter().any(|t| t.power == 3))
    );
    assert!(record.case.decisions.iter().any(
        |d| matches!(&d.action,Action::DeclareAttackers {attackers} if !attackers.is_empty())
    ));
    assert!(record.case.decisions.iter().any(|d| matches!(&d.action, Action::AssignCombatDamage {assignments} if assignments.iter().any(|a| a.damage.iter().any(|d| matches!(d.recipient,Target::Object(_)) && d.amount>0) && a.damage.iter().any(|d|d.recipient==Target::Player(Player::Two) && d.amount>0)))));
}

#[test]
fn equipment_policy_can_pay_equip_cost_with_empty_hand_and_finish_game() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object("Cori-Steel Cutter", Player::One, Zone::Battlefield),
        object("Craw Wurm", Player::One, Zone::Battlefield),
        object("Mountain", Player::One, Zone::Battlefield),
        object("Mountain", Player::One, Zone::Battlefield),
    ];
    for _ in 0..12 {
        objects.push(object("Mountain", Player::One, Zone::Library));
        objects.push(object("Forest", Player::Two, Zone::Library));
    }
    let input = case(objects);
    let record = self_play(input.clone(), &defs, 1500, 4000).unwrap();
    assert_eq!(record, self_play(input, &defs, 1500, 4000).unwrap());
    assert_eq!(
        record.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(Player::One)
    );
    assert!(record.case.decisions.iter().any(|d| matches!(
        &d.action,
        Action::PayWithManaAbilities { action, abilities } if !abilities.is_empty()
            && matches!(**action, Action::Equip {
                source: mtg_core::ObjectId(1),
                target: mtg_core::ObjectId(2),
                ..
            })
    )));
}

#[test]
fn policy_funds_class_levels_and_chooses_graveyard_target_with_initially_empty_hand() {
    use mtg_core::Player::{One as A, Two as B};
    let defs = mtg_cards::turn_scenario_definitions();
    let mut objects = vec![
        object("Stormchaser's Talent", A, Zone::Battlefield),
        object("Lightning Bolt", A, Zone::Graveyard),
        object("Ponder", B, Zone::Graveyard),
    ];
    objects.extend((0..10).map(|_| object("Island", A, Zone::Battlefield)));
    let mut input = case(objects);
    let mut game = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 100_000 };
    for _ in 0..40 {
        input
            .decisions
            .push(policy_step(&mut game, &mut policy, &mut budget).unwrap());
        if game
            .observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Stormchaser's Talent" && o.class_level == 3)
        {
            break;
        }
    }
    assert!(
        game.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Stormchaser's Talent" && o.class_level == 3)
    );
    assert_eq!(game.observe(A).state.own_hand[0].card, "Lightning Bolt");
    assert_eq!(
        input
            .decisions
            .iter()
            .filter(|d| matches!(d.action, Action::GainClassLevel { .. }))
            .count(),
        2
    );
    assert_eq!(
        input
            .decisions
            .iter()
            .filter(|d| matches!(d.action, Action::ChooseTriggerTarget { .. }))
            .count(),
        1
    );
    input.assertions.push(mtg_replay::rules::Expected {
        checkpoint: input.decisions.len(),
        life: [20, 20],
        stack_size: 0,
        progress: Progress::Active,
        step: Some(Step::PrecombatMain),
        creatures: Some(vec![]),
        hand_sizes: Some([1, 0]),
        library_sizes: Some([0, 0]),
    });
    let recording = mtg_replay::rules::execute(&input, &defs).unwrap();
    mtg_replay::rules::verify(&recording, &defs).unwrap();
    assert_eq!(
        recording.checkpoints.last().unwrap().observations[0],
        game.observe(A)
    );
}

#[test]
fn exact_featured_izzet_main_decks_finish_and_seeded_trials_reproduce_explicit_tapes() {
    use std::collections::BTreeMap;
    let definitions = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/self-play/featured-izzet-mirror.json"
    ))
    .unwrap();
    let deck=mtg_cards::Deck::parse(include_str!("../../../docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks/legacy-izzet-delver.txt")).unwrap();
    for cards in &case.opening.as_ref().unwrap().decks {
        let mut counts = BTreeMap::new();
        for card in cards {
            *counts.entry(card.clone()).or_insert(0u32) += 1;
        }
        assert_eq!(counts, deck.main);
        assert_eq!(cards.len(), 60);
    }
    let first = mtg_runner::self_play_seeded(case.clone(), &definitions, 1, 10000, 10000).unwrap();
    let again = mtg_runner::self_play_seeded(case.clone(), &definitions, 1, 10000, 10000).unwrap();
    assert_eq!(first, again);
    assert!(matches!(
        first.checkpoints.last().unwrap().observations[0].progress,
        Progress::Winner(_) | Progress::Draw
    ));
    assert!(first.case.opening.as_ref().unwrap().random_outcomes.len() > 118); // Includes in-game shuffles.
    let mut explicit = case;
    explicit.opening.as_mut().unwrap().random_outcomes =
        first.case.opening.as_ref().unwrap().random_outcomes.clone();
    assert_eq!(
        first,
        mtg_runner::self_play(explicit, &definitions, 10000, 10000).unwrap()
    );
    let serialized = serde_json::to_string(&first.checkpoints[0].observations).unwrap();
    assert!(!serialized.contains("generator"));
    assert!(!serialized.contains("random_outcomes"));
}

#[test]
fn seeded_trial_rejects_ambiguous_randomness_and_counts_limits_as_technical_failures() {
    let definitions = mtg_cards::turn_scenario_definitions();
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/self-play/featured-izzet-mirror.json"
    ))
    .unwrap();
    let mut ambiguous = case.clone();
    ambiguous.opening.as_mut().unwrap().random_outcomes.push(0);
    assert!(
        mtg_runner::self_play_seeded(ambiguous, &definitions, 1, 100, 10000)
            .unwrap_err()
            .contains("cannot also supply")
    );
    assert!(
        mtg_runner::self_play_seeded(case.clone(), &definitions, 1, 0, 10000)
            .unwrap_err()
            .contains("no game result")
    );
    assert!(
        mtg_runner::self_play_seeded(case, &definitions, 1, 100, 0)
            .unwrap_err()
            .contains("decision 0, actor Some(One): policy work budget exhausted")
    );
}

#[test]
fn policy_preserves_sorcery_mana_through_opponents_turn_upkeep_and_draw() {
    use mtg_core::Player::{One as A, Two as B};
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Island", B, Zone::Battlefield),
        object("Island", B, Zone::Battlefield),
        object("Flow State", B, Zone::Hand),
        object("Mountain", B, Zone::Library),
        object("Mountain", A, Zone::Library),
    ]);
    let mut game = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
    let mut policy = ControlledPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 100_000 };
    let mut cast = false;
    for _ in 0..100 {
        let before = game.observe(B);
        let decision = policy_step(&mut game, &mut policy, &mut budget).unwrap();
        if decision.actor == B
            && matches!(
                decision.action,
                Action::TapLand { .. } | Action::TapForMana { .. }
            )
        {
            let turn = before.turn.unwrap();
            assert_eq!(turn.active, B);
            assert!(
                matches!(turn.step, Step::PrecombatMain | Step::PostcombatMain),
                "wasted sorcery mana in {:?}",
                turn.step
            );
        }
        if decision.actor == B
            && matches!(
                decision.action,
                Action::CastSpell {
                    spell: mtg_core::ObjectId(3),
                    ..
                }
            )
        {
            cast = true;
            break;
        }
    }
    assert!(
        cast,
        "the two Islands must remain usable for Flow State in main phase"
    );
}

#[test]
fn policy_funds_counterspells_only_with_an_opposing_stack_target() {
    use mtg_core::{
        ObjectId as Id,
        Player::{One as A, Two as B},
    };
    let defs = mtg_cards::turn_scenario_definitions();
    let input = case(vec![
        object("Lightning Bolt", A, Zone::Hand),
        object("Mountain", A, Zone::Battlefield),
        object("Counterspell", B, Zone::Hand),
        object("Island", B, Zone::Battlefield),
        object("Island", B, Zone::Battlefield),
    ]);
    for respond in [false, true] {
        let mut game = Game::with_turns(&defs, input.setup.as_ref().unwrap()).unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        let mut budget = WorkBudget { remaining: 10000 };
        if respond {
            game.act(A, &Action::TapForMana { source: Id(2) }).unwrap();
            game.act(
                A,
                &Action::Cast {
                    spell: Id(1),
                    target: Target::Player(B),
                    payment: [0, 0, 0, 1, 0, 0],
                },
            )
            .unwrap();
        }
        game.act(A, &Action::Pass).unwrap();
        if respond {
            for _ in 0..2 {
                assert!(matches!(
                    policy_step(&mut game, &mut policy, &mut budget)
                        .unwrap()
                        .action,
                    Action::TapLand { .. }
                ));
            }
            assert!(matches!(
                policy_step(&mut game, &mut policy, &mut budget)
                    .unwrap()
                    .action,
                Action::Cast { spell: Id(3), .. }
            ));
        } else {
            assert_eq!(
                policy_step(&mut game, &mut policy, &mut budget)
                    .unwrap()
                    .action,
                Action::Pass
            );
            assert!(
                game.observe(B)
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.card == "Island")
                    .all(|o| !o.tapped)
            );
        }
    }
}
