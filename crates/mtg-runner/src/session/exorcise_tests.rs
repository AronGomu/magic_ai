use super::*;

#[test]
fn exorcise_checks_each_target_domain_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (target, name) in [
            (Id(4), "Darksteel Gargoyle"),
            (Id(5), "Blood Moon"),
            (Id(6), "Hogaak, Arisen Necropolis"),
        ] {
            let mut game = Fixture::new(
                &defs,
                &format!("exorcise-{actor:?}-{}", target.0),
                actor,
                [20; 2],
                vec![
                    object("Exorcise", actor, Hand),
                    object("Plains", actor, Battlefield),
                    object("Plains", actor, Battlefield),
                    object("Darksteel Gargoyle", opponent, Battlefield),
                    object("Blood Moon", opponent, Battlefield),
                    object("Hogaak, Arisen Necropolis", opponent, Battlefield),
                    object("Grizzly Bears", opponent, Battlefield),
                ],
            );
            assert_eq!(
                game.query_cast(actor, Id(1)).targets,
                [Id(4), Id(5), Id(6)].map(Target::Object),
            );
            let announce = |id| {
                staged(
                    cast(1, Target::Object(id), [2, 0, 0, 0, 0, 0]),
                    vec![use_mana(2, Mana::White), use_mana(3, Mana::White)],
                )
            };
            game.reject(actor, game.0.revision, announce(Id(7)));
            game.act(announce(target));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, name, Exile), 1);
            assert_eq!(public(&view, "Exorcise", Graveyard), 1);
            game.replay_to("EXORCISE_EVIDENCE_DIR");
        }
    }
}

#[test]
fn exorcise_rechecks_power_after_dismember() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("exorcise-power-recheck-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object("Exorcise", actor, Hand),
                object("Plains", actor, Battlefield),
                object("Plains", actor, Battlefield),
                object("Hogaak, Arisen Necropolis", opponent, Battlefield),
                object("Dismember", opponent, Hand),
                object("Swamp", opponent, Battlefield),
                object("Swamp", opponent, Battlefield),
                object("Swamp", opponent, Battlefield),
            ],
        );
        let target = Target::Object(Id(4));
        game.act(staged(
            cast(1, target, [2, 0, 0, 0, 0, 0]),
            vec![use_mana(2, Mana::White), use_mana(3, Mana::White)],
        ));
        game.pass();
        game.act(staged(
            cast(5, target, [0, 0, 3, 0, 0, 0]),
            (6..=8)
                .map(|source| use_mana(source, Mana::Black))
                .collect(),
        ));
        game.pair();
        assert_eq!(game.view(actor).characteristics[&Id(4)].stats, Some((3, 3)));
        game.pair();
        let view = game.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(public(&view, "Exorcise", Graveyard), 1);
        assert_eq!(public(&view, "Hogaak, Arisen Necropolis", Battlefield), 1);
        game.replay_to("EXORCISE_EVIDENCE_DIR");
    }
}

#[test]
fn celestial_purge_exiles_black_or_red_permanents_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for (target, removed) in [(Id(4), "Blood Moon"), (Id(5), "Baleful Strix")] {
            let mut game = Fixture::new(
                &defs,
                &format!("celestial-purge-{caster:?}-{}", target.0),
                opponent,
                [20; 2],
                vec![
                    object("Celestial Purge", caster, Hand),
                    object("Plains", caster, Battlefield),
                    object("Plains", caster, Battlefield),
                    object("Blood Moon", opponent, Battlefield),
                    object("Baleful Strix", opponent, Battlefield),
                    object("Torpor Orb", opponent, Battlefield),
                    object("Grizzly Bears", opponent, Battlefield),
                ],
            );
            game.pass();
            assert_eq!(
                game.query_cast(caster, Id(1)).targets,
                [Id(4), Id(5)].map(Target::Object)
            );
            game.act(staged(
                cast(1, Target::Object(target), [2, 0, 0, 0, 0, 0]),
                vec![use_mana(2, Mana::White), use_mana(3, Mana::White)],
            ));
            game.pair();
            let view = game.view(caster);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, removed, Exile), 1);
            assert_eq!(public(&view, "Celestial Purge", Graveyard), 1);
            game.replay_to("CELESTIAL_PURGE_EVIDENCE_DIR");
        }
    }
}

#[test]
fn path_to_exile_offers_the_creatures_controller_a_tapped_basic_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let controller = caster.opponent();
        for (search, find) in [(false, false), (true, false), (true, true)] {
            let name = format!("path-to-exile-{caster:?}-search-{search}-find-{find}");
            let mut game = Fixture::from_case(
                &defs,
                rules::Case {
                    schema: 5,
                    flow: rules::Flow::Turns,
                    name: name.clone(),
                    source: rules::Source {
                        engine: "project-original".into(),
                        revision: "Path to Exile search choices v1".into(),
                        file: file!().into(),
                        method: name,
                        license: "project".into(),
                    },
                    setup: Some(Setup {
                        active: caster,
                        life: [20; 2],
                        objects: vec![
                            object("Path to Exile", caster, Hand),
                            object("Plains", caster, Battlefield),
                            object("Grizzly Bears", controller, Battlefield),
                            object("Forest", controller, Library),
                            object("Tropical Island", controller, Library),
                        ],
                    }),
                    opening: None,
                    random_outcomes: if search && !find { vec![0] } else { vec![] },
                    decisions: vec![],
                    assertions: vec![],
                },
            );
            game.act(staged(
                cast(1, Target::Object(Id(3)), [1, 0, 0, 0, 0, 0]),
                vec![use_mana(2, Mana::White)],
            ));
            game.pair();
            assert_eq!(public(&game.view(caster), "Grizzly Bears", Exile), 1);
            assert!(matches!(game.0.observe(controller).unwrap().prompt,
                Some(Prompt::Resolution(ResolutionPrompt::MaySearchLand { actor })) if actor == controller));
            assert!(game.0.observe(caster).unwrap().prompt.is_none());
            game.act(Action::Resolve {
                choice: ResolutionChoice::MaySearchLand { search },
            });
            if search {
                let Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, .. })) =
                    game.0.observe(controller).unwrap().prompt
                else {
                    panic!("expected basic-land search");
                };
                assert_eq!(cards.len(), 1);
                assert_eq!(cards[0].card, "Forest");
                game.act(Action::Resolve {
                    choice: ResolutionChoice::SearchLand {
                        card: find.then_some(cards[0].id),
                    },
                });
            }
            let view = game.view(caster);
            assert!(view.stack.is_empty());
            assert_eq!(
                view.state.library_sizes[controller.index()],
                if find { 1 } else { 2 }
            );
            assert_eq!(public(&view, "Forest", Battlefield), usize::from(find));
            let snapshot = serde_json::to_value(game.game().snapshot()).unwrap();
            let library = &snapshot["turn"]["libraries"][controller.index()];
            let expected = match (search, find) {
                (true, true) => serde_json::json!([5]),
                (true, false) => serde_json::json!([5, 4]),
                (false, _) => serde_json::json!([4, 5]),
            };
            assert_eq!(*library, expected);
            if find {
                let forest = view
                    .state
                    .public_objects
                    .iter()
                    .find(|object| object.card == "Forest")
                    .unwrap();
                assert!(forest.tapped);
                assert_eq!(forest.controller, controller);
            }
            game.replay_to("PATH_TO_EXILE_EVIDENCE_DIR");
        }
    }
}

#[test]
fn erode_and_assassins_trophy_offer_the_correct_basic_land_entry() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let controller = caster.opponent();
        for erode in [false, true] {
            let (spell, target_name) = if erode {
                ("Erode", "Ashiok, Dream Render")
            } else {
                ("Assassin's Trophy", "Darksteel Gargoyle")
            };
            let mut game = Fixture::new(
                &defs,
                &format!("basic-search-removal-{caster:?}-erode-{erode}"),
                caster,
                [20; 2],
                vec![
                    object(spell, caster, Hand),
                    object("Plains", caster, Battlefield),
                    object("Swamp", caster, Battlefield),
                    object("Forest", caster, Battlefield),
                    object(target_name, controller, Battlefield),
                    object("Tropical Island", controller, Library),
                    object("Island", controller, Library),
                ],
            );
            assert_eq!(
                game.query_cast(caster, Id(1)).targets,
                [Target::Object(Id(5))]
            );
            let (payment, funding) = if erode {
                ([1, 0, 0, 0, 0, 0], vec![use_mana(2, Mana::White)])
            } else {
                (
                    [0, 0, 1, 0, 1, 0],
                    vec![use_mana(3, Mana::Black), use_mana(4, Mana::Green)],
                )
            };
            game.act(staged(cast(1, Target::Object(Id(5)), payment), funding));
            game.pair();
            assert_eq!(
                public(
                    &game.view(caster),
                    target_name,
                    if erode { Graveyard } else { Battlefield }
                ),
                1
            );
            assert!(matches!(game.0.observe(controller).unwrap().prompt,
                Some(Prompt::Resolution(ResolutionPrompt::MaySearchLand { actor })) if actor == controller));
            game.act(Action::Resolve {
                choice: ResolutionChoice::MaySearchLand { search: true },
            });
            let Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, .. })) =
                game.0.observe(controller).unwrap().prompt
            else {
                panic!("expected basic-land prompt");
            };
            assert_eq!(cards.len(), 1);
            assert_eq!(cards[0].card, "Island");
            game.act(Action::Resolve {
                choice: ResolutionChoice::SearchLand {
                    card: Some(cards[0].id),
                },
            });
            let view = game.view(caster);
            let land = view
                .state
                .public_objects
                .iter()
                .find(|entry| entry.card == "Island")
                .unwrap();
            assert_eq!(land.zone, Battlefield);
            assert_eq!(land.controller, controller);
            assert_eq!(land.tapped, erode);
            assert!(view.stack.is_empty());
            game.replay_to("BASIC_SEARCH_REMOVAL_EVIDENCE_DIR");
        }
    }
}
