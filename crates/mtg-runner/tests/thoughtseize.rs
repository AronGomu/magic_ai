use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};

fn setup(target: mtg_core::Player, cards: &[&str], life: i32) -> Setup {
    Setup {
        active: A,
        life: [life, 20],
        objects: [
            ("Thoughtseize", A, Zone::Hand),
            ("Swamp", A, Zone::Battlefield),
        ]
        .into_iter()
        .chain(cards.iter().map(|card| (*card, target, Zone::Hand)))
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}

fn cast(g: &mut Game<'_>, target: mtg_core::Player) {
    g.act(
        A,
        &Action::TapLand {
            source: Id(2),
            mana: Mana::Black,
        },
    )
    .unwrap();
    assert_eq!(
        g.cast_prompt(A, Id(1)).unwrap().targets,
        vec![Target::Player(A), Target::Player(B)]
    );
    g.act(
        A,
        &Action::Cast {
            spell: Id(1),
            target: Target::Player(target),
            payment: [0, 0, 1, 0, 0, 0],
        },
    )
    .unwrap();
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::Pass).unwrap();
}

#[test]
fn thoughtseize_definition_is_available() {
    assert!(mtg_cards::turn_scenario_definitions().contains_key("Thoughtseize"));
}

#[test]
fn sorcery_timing_and_player_only_targeting_are_authoritative() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = setup(B, &["Lightning Bolt"], 20);
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(
        A,
        &Action::TapLand {
            source: Id(2),
            mana: Mana::Black,
        },
    )
    .unwrap();
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::Cast {
                spell: Id(1),
                target: Target::Object(Id(2)),
                payment: [0, 0, 1, 0, 0, 0]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    let mut input = input;
    input.active = B;
    let mut g = Game::with_turns(&defs, &input).unwrap();
    g.act(B, &Action::Pass).unwrap();
    g.act(
        A,
        &Action::TapLand {
            source: Id(2),
            mana: Mana::Black,
        },
    )
    .unwrap();
    let before = g.snapshot().clone();
    assert_eq!(
        g.act(
            A,
            &Action::Cast {
                spell: Id(1),
                target: Target::Player(B),
                payment: [0, 0, 1, 0, 0, 0]
            }
        ),
        Err(Error::Timing)
    );
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn reveal_is_public_choice_is_private_and_illegal_discards_are_atomic() {
    let defs = mtg_cards::turn_scenario_definitions();
    for target in [A, B] {
        let mut g = Game::with_turns(
            &defs,
            &setup(target, &["Island", "Lightning Bolt", "Ponder"], 20),
        )
        .unwrap();
        assert!(g.observe(A).revealed_hand.is_empty());
        assert!(g.observe(B).revealed_hand.is_empty());
        cast(&mut g, target);
        let Some(ResolutionPrompt::RevealHandDiscardNonland {
            actor,
            player,
            cards,
            candidates,
            exclude_creatures: false,
        }) = g.resolution_prompt(A).unwrap()
        else {
            panic!("missing discard choice")
        };
        assert_eq!((actor, player), (A, target));
        assert_eq!(candidates, vec![Id(4), Id(5)]);
        assert_eq!(
            cards.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
            ["Island", "Lightning Bolt", "Ponder"]
        );
        for viewer in [A, B] {
            assert_eq!(g.observe(viewer).revealed_hand, cards);
            assert_eq!(g.observe(viewer).state.life, [20, 20]);
        }
        assert_eq!(g.observe(A).stack.len(), 1);
        assert!(g.resolution_prompt(B).is_err());
        let before = g.snapshot().clone();
        for (actor, action) in [
            (
                B,
                Action::Resolve {
                    choice: ResolutionChoice::Discard { card: Some(Id(4)) },
                },
            ),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::Discard { card: None },
                },
            ),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::Discard { card: Some(Id(3)) },
                },
            ),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::Discard { card: Some(Id(2)) },
                },
            ),
            (
                A,
                Action::Resolve {
                    choice: ResolutionChoice::Discard {
                        card: Some(Id(999)),
                    },
                },
            ),
            (A, Action::Pass),
        ] {
            assert!(g.act(actor, &action).is_err());
            assert_eq!(g.snapshot(), &before);
        }
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::Discard { card: Some(Id(4)) },
            },
        )
        .unwrap();
        for viewer in [A, B] {
            let view = g.observe(viewer);
            assert!(view.revealed_hand.is_empty());
            assert_eq!(view.state.life, [18, 20]);
            assert!(view.stack.is_empty());
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Lightning Bolt"
                        && o.zone == Zone::Graveyard
                        && o.owner == target
                        && o.id != Id(4))
            );
            assert!(!view.state.public_objects.iter().any(|o| o.card == "Ponder"));
            assert_eq!(
                view.state.own_hand.iter().any(|o| o.card == "Ponder"),
                viewer == target
            );
        }
    }
}

#[test]
fn empty_and_lands_only_hands_still_cost_life_and_lethal_loss_finishes_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    for cards in [
        vec![],
        vec!["Island", "Volcanic Island"],
        vec!["Lightning Bolt"],
    ] {
        for life in [20, 2, 1] {
            let mut g = Game::with_turns(&defs, &setup(B, &cards, life)).unwrap();
            cast(&mut g, B);
            if !cards.is_empty() {
                assert_eq!(g.observe(A).state.life[0], life);
                assert_eq!(g.observe(A).progress, Progress::Active);
                let Some(ResolutionPrompt::RevealHandDiscardNonland { candidates, .. }) =
                    g.resolution_prompt(A).unwrap()
                else {
                    panic!()
                };
                g.act(
                    A,
                    &Action::Resolve {
                        choice: ResolutionChoice::Discard {
                            card: candidates.first().copied(),
                        },
                    },
                )
                .unwrap();
            }
            let view = g.observe(A);
            assert_eq!(view.state.life, [life - 2, 20]);
            assert_eq!(
                view.progress,
                if life <= 2 {
                    Progress::Winner(B)
                } else {
                    Progress::Active
                }
            );
            assert!(view.stack.is_empty());
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Thoughtseize" && o.zone == Zone::Graveyard)
            );
        }
    }
}

#[test]
fn shared_policy_funds_targets_and_chooses_the_revealed_card() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(B, &["Island", "Lightning Bolt"], 20)).unwrap();
    let mut policy = mtg_policy::controlled::ControlledPolicy::new(&defs);
    for _ in 0..5 {
        mtg_runner::policy_step(
            &mut g,
            &mut policy,
            &mut mtg_policy::WorkBudget { remaining: 10000 },
        )
        .unwrap();
    }
    assert_eq!(g.observe(A).state.life, [18, 20]);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Lightning Bolt" && o.zone == Zone::Graveyard)
    );
}

#[test]
fn shared_cases_reexecute_and_reject_changed_reveal_or_choice_metadata() {
    use mtg_replay::rules::{self, Case};
    let defs = mtg_cards::turn_scenario_definitions();
    for name in [
        "seizeOpponent",
        "seizeSelf",
        "seizeLands",
        "seizeEmpty",
        "seizeChoosePonder",
        "seizeCreature",
        "seizeArtifact",
        "seizeCountered",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/thoughtseize")
            .join(format!("{name}.json"));
        let case: Case = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        if name == "seizeSelf" {
            let mut raw = serde_json::to_value(&record).unwrap();
            let pending = raw["checkpoints"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|c| {
                    c["resolution_prompt"]
                        .get("RevealHandDiscardNonland")
                        .is_some()
                })
                .unwrap();
            pending["observations"][1]["revealed_hand"][0]["card"] = serde_json::json!("Ponder");
            let tampered = serde_json::from_value(raw).unwrap();
            assert!(rules::verify(&tampered, &defs).is_err());
        }
    }
}
