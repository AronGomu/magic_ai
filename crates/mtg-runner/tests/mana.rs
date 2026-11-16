use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};

#[test]
fn petal_sacrifices_for_each_color_and_tomb_makes_two_colorless_with_damage() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(defs.contains_key("Lotus Petal"));
    assert!(defs.contains_key("Ancient Tomb"));
    for (card, colors, amount, life) in [
        (
            "Lotus Petal",
            vec![Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green],
            1,
            20,
        ),
        ("Ancient Tomb", vec![Mana::Colorless], 2, 18),
    ] {
        for color in &colors {
            let mut g = Game::with_turns(
                &defs,
                &Setup {
                    active: A,
                    life: [20, 20],
                    objects: vec![SetupObject {
                        card: card.into(),
                        owner: A,
                        zone: Zone::Battlefield,
                    }],
                },
            )
            .unwrap();
            assert_eq!(g.mana_prompt(A, Id(1)).unwrap().choices, colors);
            let before = g.snapshot().clone();
            assert!(
                g.act(
                    B,
                    &Action::TapLand {
                        source: Id(1),
                        mana: *color
                    }
                )
                .is_err()
            );
            assert_eq!(g.snapshot(), &before);
            g.act(
                A,
                &Action::TapLand {
                    source: Id(1),
                    mana: *color,
                },
            )
            .unwrap();
            let view = g.observe(A);
            assert_eq!(view.mana[0].iter().sum::<u16>(), amount);
            assert_eq!(view.state.life, [life, 20]);
            assert!(view.stack.is_empty());
            assert_eq!(
                view.state.public_objects[0].zone,
                if card == "Lotus Petal" {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert!(g.mana_prompt(A, Id(1)).is_err());
        }
    }
}

#[test]
fn mana_sources_work_inside_resolution_and_lethal_damage_waits_for_resolution_end() {
    use mtg_replay::rules::Case;
    let defs = mtg_cards::turn_scenario_definitions();
    for (card, color, life) in [
        ("Lotus Petal", Mana::Blue, 20),
        ("Ancient Tomb", Mana::Colorless, 20),
        ("Ancient Tomb", Mana::Colorless, 2),
    ] {
        let mut case: Case = serde_json::from_str(include_str!(
            "../../../fixtures/daze/dazePaidWithLandMana.json"
        ))
        .unwrap();
        let setup = case.setup.as_mut().unwrap();
        setup.objects[4].card = card.into();
        setup.life[0] = life;
        let mut g = Game::with_turns(&defs, setup).unwrap();
        for d in &case.decisions[..6] {
            g.act(d.actor, &d.action).unwrap();
        }
        let Some(ResolutionPrompt::PayMana { mana_sources, .. }) = g.resolution_prompt(A).unwrap()
        else {
            panic!()
        };
        assert!(mana_sources.iter().any(|p| p.source == Id(5) && p.amount == if card=="Lotus Petal" {1} else {2}));
        let before = g.snapshot().clone();
        assert!(
            g.act(
                A,
                &Action::TapLand {
                    source: Id(5),
                    mana: color
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::TapMana {
                    source: Id(5),
                    mana: color,
                },
            },
        )
        .unwrap();
        assert_eq!(g.observe(A).progress, Progress::Active);
        assert!(g.resolution_prompt(A).unwrap().is_some());
        let mut payment = [0; 6];
        payment[if color == Mana::Blue { 1 } else { 5 }] = 1;
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: Some(payment),
                },
            },
        )
        .unwrap();
        assert_eq!(
            g.observe(A).progress,
            if life == 2 {
                Progress::Winner(B)
            } else {
                Progress::Active
            }
        );
        assert_eq!(
            g.observe(A).state.life[0],
            life - if card == "Ancient Tomb" { 2 } else { 0 }
        );
    }
}

#[test]
fn shared_policy_spends_new_sources_and_avoids_lethal_tomb() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (source, spell, life) in [
        ("Lotus Petal", "Ponder", 20),
        ("Ancient Tomb", "Torpor Orb", 20),
        ("Ancient Tomb", "Torpor Orb", 2),
    ] {
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [life, 20],
                objects: vec![
                    SetupObject {
                        card: source.into(),
                        owner: A,
                        zone: Zone::Battlefield,
                    },
                    SetupObject {
                        card: spell.into(),
                        owner: A,
                        zone: Zone::Hand,
                    },
                ],
            },
        )
        .unwrap();
        let mut policy = mtg_policy::controlled::ControlledPolicy::new(&defs);
        let action = mtg_runner::policy_step(
            &mut g,
            &mut policy,
            &mut mtg_policy::WorkBudget { remaining: 10000 },
        )
        .unwrap();
        if life == 2 {
            assert_eq!(action.action, Action::Pass);
            assert_eq!(g.observe(A).state.life[0], 2);
        } else {
            assert!(matches!(action.action, Action::TapLand { .. }));
            let action = mtg_runner::policy_step(
                &mut g,
                &mut policy,
                &mut mtg_policy::WorkBudget { remaining: 10000 },
            )
            .unwrap();
            assert!(matches!(action.action, Action::CastSpell { .. }));
            assert_eq!(g.observe(A).stack.len(), 1);
        }
    }
}

#[test]
fn native_mana_fixtures_replay_and_record_exact_production() {
    use mtg_replay::rules::{self, Case};
    let defs = mtg_cards::turn_scenario_definitions();
    for source in [
        include_str!("../../../fixtures/mana/petalWhite.json"),
        include_str!("../../../fixtures/mana/petalBlue.json"),
        include_str!("../../../fixtures/mana/petalBlack.json"),
        include_str!("../../../fixtures/mana/petalRed.json"),
        include_str!("../../../fixtures/mana/petalGreen.json"),
        include_str!("../../../fixtures/mana/tombTwoColorless.json"),
        include_str!("../../../fixtures/mana/tombCastsOrb.json"),
        include_str!("../../../fixtures/mana/petalCastsBolt.json"),
    ] {
        let case: Case = serde_json::from_str(source).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        let index = case.assertions[0].checkpoint;
        let view = &record.checkpoints[index].observations[0];
        assert_eq!(
            view.mana[0].iter().sum::<u16>(),
            if case.name.starts_with("tomb") { 2 } else { 1 }
        );
        let mut changed = record.clone();
        changed.checkpoints[index].observations[0].mana[0][5] += 1;
        assert!(rules::verify(&changed, &defs).is_err());
        changed = record;
        changed.schema = 25;
        assert!(rules::verify(&changed, &defs).is_err());
    }
}

#[test]
fn payment_prompt_records_bind_amount_sacrifice_and_damage_metadata() {
    use mtg_replay::rules::{self, Case};
    let defs = mtg_cards::turn_scenario_definitions();
    for (card, color, payment) in [
        ("Lotus Petal", Mana::Blue, [0, 1, 0, 0, 0, 0]),
        ("Ancient Tomb", Mana::Colorless, [0, 0, 0, 0, 0, 1]),
    ] {
        let mut case: Case = serde_json::from_str(include_str!(
            "../../../fixtures/daze/dazePaidWithLandMana.json"
        ))
        .unwrap();
        case.setup.as_mut().unwrap().objects[4].card = card.into();
        case.decisions[6].action = Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: Id(5),
                mana: color,
            },
        };
        case.decisions[7].action = Action::Resolve {
            choice: ResolutionChoice::PayMana {
                payment: Some(payment),
            },
        };
        case.assertions.last_mut().unwrap().life[0] = if card == "Ancient Tomb" { 18 } else { 20 };
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        for field in 0..3 {
            let mut changed = record.clone();
            let Some(ResolutionPrompt::PayMana { mana_sources, .. }) =
                &mut changed.checkpoints[6].resolution_prompt
            else {
                panic!()
            };
            let source = mana_sources.iter_mut().find(|p| p.source == Id(5)).unwrap();
            match field {
                0 => source.amount += 1,
                1 => source.damage_controller += 1,
                _ => {
                    source.cost = if source.cost == ManaActivationCost::Tap {
                        ManaActivationCost::TapSacrifice
                    } else {
                        ManaActivationCost::Tap
                    }
                }
            }
            assert!(rules::verify(&changed, &defs).is_err());
        }
    }
}
