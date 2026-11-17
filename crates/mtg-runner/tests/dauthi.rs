use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};

#[test]
fn opponent_creature_is_exiled_with_a_public_void_counter() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects: [
                ("Dauthi Voidwalker", A, Zone::Battlefield),
                ("Balduvian Bears", B, Zone::Battlefield),
                ("Lightning Bolt", A, Zone::Hand),
                ("Mountain", A, Zone::Battlefield),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        },
    )
    .unwrap();
    game.act(
        A,
        &Action::TapLand {
            source: ObjectId(4),
            mana: Mana::Red,
        },
    )
    .unwrap();
    game.act(
        A,
        &Action::Cast {
            spell: ObjectId(3),
            target: Target::Object(ObjectId(2)),
            payment: [0, 0, 0, 1, 0, 0],
        },
    )
    .unwrap();
    game.act(A, &Action::Pass).unwrap();
    game.act(B, &Action::Pass).unwrap();
    for actor in [A, B] {
        let view = game.observe(actor);
        let bear = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Balduvian Bears")
            .unwrap();
        assert_eq!(bear.zone, Zone::Exile);
        assert_ne!(bear.id, ObjectId(2));
        assert_eq!(
            serde_json::to_value(&bear.counters).unwrap(),
            serde_json::json!({"Void": 1})
        );
    }
}

#[path = "common/dauthi.rs"]
mod scenarios;

#[test]
fn three_original_dauthi_scenarios_reexecute_and_reject_tampered_permissions() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 3);
    for case in cases {
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        if let Some(i) = record
            .checkpoints
            .iter()
            .position(|c| !c.observations[0].exile_play_permissions.is_empty())
        {
            let mut bad = record.clone();
            bad.checkpoints[i].observations[0].exile_play_permissions[0].player = B;
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
            let mut bad = record.clone();
            bad.checkpoints[i].observations[1]
                .exile_play_permissions
                .clear();
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        let mut old = record.clone();
        old.schema = 37;
        assert!(mtg_replay::rules::verify(&old, &defs).is_err());
    }
}

#[test]
fn dauthi_catalogue_delta_is_three_and_old_definitions_are_byte_equivalent() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    // Exclude the later Veil registration from this frozen historical projection.
    defs.remove("Veil of Summer").unwrap();
    // Remove the later devour catalogue additions before the historical hash.
    defs.remove("Zulaport Cutthroat").unwrap();
    defs.remove("Gluttonous Slime").unwrap();
    assert_eq!(defs["Dauthi Voidwalker"].mana_value(), 2);
    assert_eq!(defs["Dauthi Voidwalker"].colors(), [Color::Black].into());
    assert_eq!(defs["Cancel"].mana_value(), 3);
    for name in [
        "Glowing One",
        "Infesting Radroach",
        "Goblin Piker",
        "Dauthi Voidwalker",
        "Balduvian Bears",
        "Cancel",
    ] {
        defs.remove(name).unwrap();
    }
    assert_eq!(
        mtg_replay::hash(&defs).unwrap(),
        "64a1bcf902fea448cbbd01b5f33acbcd4b3912d3fe07a6376eead432c6387c36"
    );
}

#[test]
fn observation_only_policy_chooses_then_casts_the_opponent_owned_card() {
    use mtg_policy::{
        WorkBudget,
        controlled::{Choice, ControlledPolicy, Prompt},
    };
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs)
        .into_iter()
        .filter(|c| c.name != "dauthiWrongZone")
    {
        let mut g = Game::with_turns(&defs, case.setup.as_ref().unwrap()).unwrap();
        let mut policy = ControlledPolicy::new(&defs);
        let mut reached = false;
        for decision in &case.decisions {
            if let Action::Resolve {
                choice: ResolutionChoice::ExilePlayPermission { card },
            } = &decision.action
            {
                let p = g.resolution_prompt(A).unwrap().unwrap();
                let before = g.snapshot().clone();
                assert!(
                    policy
                        .choose(
                            &g.observe(A),
                            Prompt::Resolution(&p),
                            &mut WorkBudget { remaining: 0 }
                        )
                        .is_err()
                );
                assert_eq!(g.snapshot(), &before);
                assert!(
                    policy
                        .choose(
                            &g.observe(B),
                            Prompt::Resolution(&p),
                            &mut WorkBudget { remaining: 100_000 }
                        )
                        .is_err()
                );
                let Choice::Action(action) = policy
                    .choose(
                        &g.observe(A),
                        Prompt::Resolution(&p),
                        &mut WorkBudget { remaining: 100_000 },
                    )
                    .unwrap()
                else {
                    panic!()
                };
                assert_eq!(action, decision.action);
                g.act(A, &action).unwrap();
                let p = g.priority_prompt(A).unwrap();
                let choice = policy
                    .choose(
                        &g.observe(A),
                        Prompt::Priority(&p),
                        &mut WorkBudget { remaining: 100_000 },
                    )
                    .unwrap();
                let prompt = match choice {
                    Choice::CreatureCast(id) => {
                        assert_eq!(id, *card);
                        g.creature_cast_prompt(A, id).unwrap()
                    }
                    Choice::TargetedCast(id) => {
                        assert_eq!(id, *card);
                        let p = g.cast_prompt(A, id).unwrap();
                        let Choice::Action(action) = policy
                            .choose(
                                &g.observe(A),
                                Prompt::TargetedCast(&p),
                                &mut WorkBudget { remaining: 100_000 },
                            )
                            .unwrap()
                        else {
                            panic!()
                        };
                        g.act(A, &action).unwrap();
                        reached = true;
                        break;
                    }
                    _ => panic!("unexpected {choice:?}"),
                };
                let Choice::Action(action) = policy
                    .choose(
                        &g.observe(A),
                        Prompt::CreatureCast(&prompt),
                        &mut WorkBudget { remaining: 100_000 },
                    )
                    .unwrap()
                else {
                    panic!()
                };
                g.act(A, &action).unwrap();
                reached = true;
                break;
            }
            g.act(decision.actor, &decision.action).unwrap();
        }
        assert!(reached);
    }
    let g = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects: vec![SetupObject {
                card: "Dauthi Voidwalker".into(),
                owner: A,
                zone: Zone::Battlefield,
            }],
        },
    )
    .unwrap();
    assert_eq!(
        ControlledPolicy::new(&defs)
            .choose(
                &g.observe(A),
                Prompt::Priority(&g.priority_prompt(A).unwrap()),
                &mut WorkBudget { remaining: 100_000 }
            )
            .unwrap(),
        Choice::Action(Action::Pass)
    );
}
