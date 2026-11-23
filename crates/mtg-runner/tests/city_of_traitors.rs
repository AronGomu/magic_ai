use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{Action, Game, Mana, Setup, SetupObject, SpellKind},
};

use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const CITY: &str = "City of Traitors";

fn write_projection(actor: Player, case: &str, row: serde_json::Value) {
    if let Some(dir) = std::env::var_os("MAGIC_CITY_PROJECTIONS") {
        let path = std::path::PathBuf::from(dir).join(format!("{case}-{actor:?}.json"));
        std::fs::write(path, serde_json::to_vec(&row).unwrap()).unwrap();
    }
}

#[test]
fn city_taps_for_two_before_its_land_play_trigger_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [20, 20],
            objects: [(CITY, Zone::Battlefield), ("Island", Zone::Hand)]
                .into_iter()
                .map(|(card, zone)| SetupObject {
                    card: card.into(),
                    owner: actor,
                    zone,
                })
                .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let decisions = [
            (actor, Action::PlayLand { land: Id(2) }),
            (
                actor,
                Action::TapLand {
                    source: Id(1),
                    mana: Mana::Colorless,
                },
            ),
            (actor, Action::Pass),
            (actor.opponent(), Action::Pass),
        ]
        .map(|(actor, action)| Decision { actor, action });
        for (index, decision) in decisions.iter().enumerate() {
            game.act(decision.actor, &decision.action).unwrap();
            if index == 0 {
                let view = game.observe(actor);
                assert_eq!(view.stack.len(), 1);
                assert!(matches!(
                    view.stack[0].kind,
                    SpellKind::TriggeredAbility { source: Id(1), .. }
                ));
            }
            if index == 1 {
                assert_eq!(
                    game.observe(actor).mana[actor.index()][Mana::Colorless.index()],
                    2
                );
            }
        }
        let view = game.observe(actor);
        assert!(view.stack.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == CITY && o.zone == Zone::Graveyard && o.id != Id(1))
        );
        assert_eq!(view.mana[actor.index()][Mana::Colorless.index()], 2);
        write_projection(
            actor,
            "response",
            serde_json::json!({
                "triggers": 1,
                "red": view.mana[actor.index()][Mana::Red.index()],
                "colorless": view.mana[actor.index()][Mana::Colorless.index()],
                "sacrificed": view.state.public_objects.iter().any(|o| o.card == CITY && o.zone == Zone::Graveyard),
            }),
        );
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: format!("city-response-{actor:?}"),
            source: Source {
                engine: "official-rules".into(),
                revision: "2026-11-06".into(),
                file: "data/rules/MagicCompRules-20261106.txt".into(),
                method: "305.1, 603.2, 605.3, 701.23".into(),
                license: "Rules referenced; project-owned scenario".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: decisions.len(),
                life: [20, 20],
                stack_size: 0,
                progress: mtg_core::game::Progress::Active,
                step: None,
                creatures: None,
                hand_sizes: None,
                library_sizes: None,
            }],
            decisions: decisions.into(),
        };
        let recording = rules::execute(&case, &defs).unwrap();
        rules::verify(&recording, &defs).unwrap();
        assert_eq!(recording, rules::execute(&case, &defs).unwrap());
        assert_eq!(
            recording.checkpoints.last().unwrap().observations,
            [game.observe(Player::One), game.observe(Player::Two)]
        );
    }
}

#[test]
fn only_another_land_play_by_the_controller_triggers_city() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (played, with_city) in [(CITY, false), ("Island", true)] {
        let actor = Player::One;
        let mut objects = vec![SetupObject {
            card: played.into(),
            owner: actor,
            zone: Zone::Hand,
        }];
        if with_city {
            objects.push(SetupObject {
                card: CITY.into(),
                owner: actor.opponent(),
                zone: Zone::Battlefield,
            });
        }
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: actor,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        game.act(actor, &Action::PlayLand { land: Id(1) }).unwrap();
        assert!(game.observe(actor).stack.is_empty());
    }
}

#[test]
fn putting_a_land_onto_the_battlefield_does_not_trigger_city() {
    let defs = mtg_cards::turn_scenario_definitions();
    let actor = Player::One;
    let setup = Setup {
        active: actor,
        life: [20, 20],
        objects: [
            (CITY, Zone::Battlefield),
            ("Flooded Strand", Zone::Battlefield),
            ("Island", Zone::Library),
        ]
        .into_iter()
        .map(|(card, zone)| SetupObject {
            card: card.into(),
            owner: actor,
            zone,
        })
        .collect(),
    };
    let mut game = Game::with_turns_and_random(&defs, &setup, &[0]).unwrap();
    game.act(actor, &Action::ActivateFetch { source: Id(2) })
        .unwrap();
    game.act(actor, &Action::Pass).unwrap();
    game.act(actor.opponent(), &Action::Pass).unwrap();
    game.act(
        actor,
        &Action::Resolve {
            choice: mtg_core::game::ResolutionChoice::SearchLand { card: Some(Id(3)) },
        },
    )
    .unwrap();
    let view = game.observe(actor);
    assert!(view.stack.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == Id(1) && o.zone == Zone::Battlefield)
    );
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Island" && o.zone == Zone::Battlefield)
    );
}

#[test]
fn blood_moon_suppresses_citys_land_play_trigger_and_changes_its_mana() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [20, 20],
            objects: [
                (CITY, actor, Zone::Battlefield),
                ("Blood Moon", actor.opponent(), Zone::Battlefield),
                ("Island", actor, Zone::Hand),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        game.act(actor, &Action::PlayLand { land: Id(3) }).unwrap();
        assert!(game.observe(actor).stack.is_empty());
        let mana = game.mana_prompt(actor, Id(1)).unwrap();
        assert_eq!(mana.choices, [Mana::Red]);
        game.act(
            actor,
            &Action::TapLand {
                source: Id(1),
                mana: Mana::Red,
            },
        )
        .unwrap();
        assert_eq!(
            game.observe(actor).mana[actor.index()][Mana::Red.index()],
            1
        );
        let view = game.observe(actor);
        write_projection(
            actor,
            "moon",
            serde_json::json!({
                "triggers": view.stack.len(),
                "red": view.mana[actor.index()][Mana::Red.index()],
                "colorless": view.mana[actor.index()][Mana::Colorless.index()],
                "sacrificed": view.state.public_objects.iter().any(|o| o.card == CITY && o.zone == Zone::Graveyard),
            }),
        );
    }
}
