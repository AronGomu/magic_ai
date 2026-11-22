use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};
use mtg_runner::{choose_decision, policy_step};

fn red_cost() -> ManaCost {
    ManaCost {
        required: [0, 0, 0, 1, 0, 0],
        ..Default::default()
    }
}

fn object(card: &str, owner: mtg_core::Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}

#[test]
fn bot_announces_cast_and_activation_before_any_mana_is_spent() {
    let defs = Definitions::from([
        (
            "Fire Channel".into(),
            Definition::BasicLand { mana: Mana::Red },
        ),
        (
            "Signal Kite".into(),
            Definition::Creature {
                cost: red_cost(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                additional_types: Default::default(),
                abilities: Default::default(),
                keywords: Default::default(),
            },
        ),
        (
            "Glass Kite".into(),
            Definition::Creature {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                additional_types: Default::default(),
                abilities: Default::default(),
                keywords: Default::default(),
            },
        ),
        (
            "Survey Guild".into(),
            Definition::Class {
                cost: ManaCost::default(),
                enter_triggers: vec![],
                levels: vec![ClassLevel {
                    cost: red_cost(),
                    on_gain: None,
                    cast_triggers: vec![],
                }],
            },
        ),
    ]);
    for cast in [true, false] {
        let mut objects = vec![object("Fire Channel", A, Zone::Battlefield)];
        if cast {
            // The first creature cannot be funded. Try the next announcement.
            objects.extend([
                object("Glass Kite", A, Zone::Hand),
                object("Signal Kite", A, Zone::Hand),
            ]);
        } else {
            objects.push(object("Survey Guild", A, Zone::Battlefield));
        }
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects,
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut bot = GeneralistPolicy::new(&defs);
        let before = game.snapshot().clone();
        let selected =
            choose_decision(&game, &mut bot, &mut WorkBudget { remaining: 10000 }).unwrap();
        assert_eq!(game.snapshot(), &before);
        let Action::PayWithManaAbilities { action, abilities } = &selected.action else {
            panic!("bot must return one funded action: {selected:?}");
        };
        assert_eq!(
            abilities,
            &[ManaUse {
                source: Id(1),
                mana: Mana::Red
            }]
        );
        assert_eq!(
            **action,
            if cast {
                Action::CastCreature {
                    spell: Id(3),
                    payment: red_cost().required,
                }
            } else {
                Action::GainClassLevel {
                    source: Id(2),
                    payment: red_cost().required,
                }
            }
        );
        assert_eq!(
            policy_step(&mut game, &mut bot, &mut WorkBudget { remaining: 10000 }).unwrap(),
            selected
        );
        let after = game.observe(A);
        assert_eq!(after.mana[A.index()], [0; 6]);
        assert_eq!(after.stack.len(), 1);
        assert!(
            after
                .state
                .public_objects
                .iter()
                .any(|o| o.id == Id(1) && o.tapped)
        );
        assert!(game.priority_prompt(B).is_err());
    }
}

#[test]
fn bot_resolution_commits_the_whole_payment_or_declines_without_a_partial_tap() {
    let defs = Definitions::from([
        (
            "Tidal Dial".into(),
            Definition::TypedLand {
                types: [BasicLandType::Island, BasicLandType::Forest].into(),
                life_for_untapped: None,
            },
        ),
        (
            "Echo Weight".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::CounterUnlessPay { amount: 2 },
            },
        ),
        (
            "Lamp Signal".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 1 },
            },
        ),
    ]);
    for count in [1, 2] {
        let mut objects = vec![
            object("Lamp Signal", A, Zone::Hand),
            object("Echo Weight", B, Zone::Hand),
        ];
        objects.extend(std::iter::repeat_n(
            object("Tidal Dial", A, Zone::Battlefield),
            count,
        ));
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects,
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut decisions = vec![];
        for (actor, action) in [
            (
                A,
                Action::Cast {
                    spell: Id(1),
                    target: Target::Player(B),
                    payment: [0; 6],
                },
            ),
            (A, Action::Pass),
            (
                B,
                Action::Cast {
                    spell: Id(2),
                    target: Target::Object(Id((count + 3) as u64)),
                    payment: [0; 6],
                },
            ),
            (B, Action::Pass),
            (A, Action::Pass),
        ] {
            game.act(actor, &action).unwrap();
            decisions.push(Decision { actor, action });
        }
        let before = game.snapshot().clone();
        let mut bot = GeneralistPolicy::new(&defs);
        assert!(policy_step(&mut game, &mut bot, &mut WorkBudget { remaining: 1 }).is_err());
        assert_eq!(game.snapshot(), &before);
        let decision =
            choose_decision(&game, &mut bot, &mut WorkBudget { remaining: 10000 }).unwrap();
        assert_eq!(game.snapshot(), &before);
        assert_eq!(decision.actor, A);
        if count == 1 {
            assert_eq!(
                decision.action,
                Action::Resolve {
                    choice: ResolutionChoice::PayMana { payment: None }
                }
            );
        } else {
            assert!(
                matches!(&decision.action, Action::PayWithManaAbilities { action, abilities }
                if matches!(**action, Action::Resolve { choice: ResolutionChoice::PayMana { payment: Some(_) } })
                    && abilities.len() == 2)
            );
        }
        game.act(A, &decision.action).unwrap();
        decisions.push(decision);
        let result = game.observe(A);
        assert_eq!(result.mana[A.index()], [0; 6]);
        assert_eq!(result.stack.len(), usize::from(count == 2));
        assert_eq!(
            result
                .state
                .public_objects
                .iter()
                .filter(|o| o.tapped)
                .count(),
            if count == 2 { 2 } else { 0 }
        );
        let case = Case {
            schema: 5,
            name: format!("original-bot-payment-{count}"),
            source: Source {
                engine: "project-original".into(),
                revision: "M07 staged workflows".into(),
                file: "crates/mtg-runner/tests/m07_workflows.rs".into(),
                method:
                    "bot_resolution_commits_the_whole_payment_or_declines_without_a_partial_tap"
                        .into(),
                license: "project".into(),
            },
            flow: Flow::Turns,
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: decisions.len(),
                life: [20; 2],
                stack_size: result.stack.len(),
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: None,
                hand_sizes: None,
                library_sizes: None,
            }],
            decisions,
        };
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        if let Some(root) = std::env::var_os("M07_WORKFLOW_EVIDENCE_DIR") {
            let root = std::path::PathBuf::from(root);
            std::fs::write(
                root.join(format!("{}.json", case.name)),
                serde_json::to_vec(&record).unwrap(),
            )
            .unwrap();
            std::fs::write(
                root.join("original-bot-payment-definitions.json"),
                serde_json::to_vec(&defs).unwrap(),
            )
            .unwrap();
        }
        assert_eq!(
            record.checkpoints.last().unwrap().observations,
            [game.observe(A), game.observe(B)]
        );
    }
}
