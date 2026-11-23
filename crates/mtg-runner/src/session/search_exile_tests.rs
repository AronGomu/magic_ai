//! Printed Opposition Agent through contested searches, payment, and replay.
use super::*;

const EXILER: &str = "Opposition Agent";
const TUTOR: &str = "Search To Top Fixture";

#[test]
fn search_exile_transfers_private_search_and_grants_paid_play_until_the_card_leaves() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        TUTOR.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Sorcery,
            instructions: vec![Instruction::SearchLibraryShuffleTop],
        },
    );
    for searcher in [Player::One, Player::Two] {
        let finder = searcher.opponent();
        for fetch in [false, true] {
            let mut g = Fixture::new(
                &defs,
                &format!("search-exile-{searcher:?}-{fetch}"),
                searcher,
                [20; 2],
                vec![
                    object(EXILER, finder, Hand),
                    object(
                        if fetch { "Flooded Strand" } else { TUTOR },
                        searcher,
                        if fetch { Battlefield } else { Hand },
                    ),
                    object(
                        if fetch { "Island" } else { "Lightning Bolt" },
                        searcher,
                        Library,
                    ),
                    object("Island", finder, Battlefield),
                    object("Forest", finder, Library),
                    object("Mountain", searcher, Battlefield),
                    object("Lightning Bolt", searcher, Hand),
                    object("Swamp", finder, Battlefield),
                    object("Mountain", finder, Battlefield),
                    object("Mountain", finder, Battlefield),
                ],
            );
            if fetch {
                g.act(Action::ActivateFetch { source: Id(2) });
            } else {
                g.act(Action::CastSpell {
                    spell: Id(2),
                    payment: [0; 6],
                });
            }
            let search = g.top(searcher);
            g.pass();
            g.act(staged(
                Action::CastCreature {
                    spell: Id(1),
                    payment: [0, 0, 1, 2, 0, 0],
                },
                vec![
                    use_mana(8, Mana::Black),
                    use_mana(9, Mana::Red),
                    use_mana(10, Mana::Red),
                ],
            ));
            g.pair();
            assert_eq!(g.top(finder), search);
            let agent = g
                .view(finder)
                .state
                .public_objects
                .iter()
                .find(|card| card.card == EXILER && card.zone == Battlefield)
                .unwrap()
                .id;
            g.pair();
            assert_eq!(
                g.view(finder)
                    .revealed_hand
                    .iter()
                    .map(|card| card.id)
                    .collect::<Vec<_>>(),
                [Id(7)]
            );
            assert!(g.view(searcher).revealed_hand.is_empty());
            let prompt = g.0.observe(finder).unwrap().prompt;
            assert!(g.0.observe(searcher).unwrap().prompt.is_none());
            let choice = match prompt {
                Some(Prompt::Resolution(ResolutionPrompt::SearchLand { cards, seen, .. }))
                    if fetch =>
                {
                    assert_eq!((cards[0].id, seen[0].id), (Id(3), Id(3)));
                    ResolutionChoice::SearchLand { card: Some(Id(3)) }
                }
                Some(Prompt::Resolution(ResolutionPrompt::SearchLibrary { cards, .. }))
                    if !fetch =>
                {
                    assert_eq!(cards[0].id, Id(3));
                    ResolutionChoice::SearchLibrary { card: Some(Id(3)) }
                }
                _ => panic!("expected the private search prompt"),
            };
            g.reject(
                searcher,
                g.0.revision,
                Action::Resolve {
                    choice: choice.clone(),
                },
            );
            g.act(Action::Resolve { choice });

            let view = g.view(finder);
            assert!(view.revealed_hand.is_empty());
            let (&exiled, &beneficiary) = view.found_card_play_permissions.iter().next().unwrap();
            assert_eq!(beneficiary, finder);
            assert_ne!(exiled, Id(3));
            assert!(
                view.state.public_objects.iter().any(|card| {
                    card.id == exiled && card.zone == Exile && card.owner == searcher
                })
            );
            g.act(staged(
                cast(7, Target::Object(agent), [0, 0, 0, 1, 0, 0]),
                vec![use_mana(6, Mana::Red)],
            ));
            g.pair();
            assert!(!g.view(finder).characteristics.contains_key(&agent));

            for _ in 0..40 {
                let actor = g.game().decision_actor().unwrap();
                let turn = g.view(actor).turn.unwrap();
                if (turn.active, turn.step) == (finder, Step::PrecombatMain) {
                    break;
                }
                match g.0.observe(actor).unwrap().prompt.unwrap() {
                    Prompt::Priority(_) => g.pass(),
                    Prompt::Turn(TurnPrompt::Attackers(_)) => {
                        g.act(Action::DeclareAttackers { attackers: vec![] });
                    }
                    prompt => panic!("unexpected prompt before finder main phase: {prompt:?}"),
                }
            }
            assert_eq!(g.view(finder).turn.unwrap().number, 2);
            assert_eq!(
                g.view(finder).found_card_play_permissions.get(&exiled),
                Some(&finder)
            );
            if fetch {
                g.act(Action::PlayLand { land: exiled });
                assert!(g.view(finder).state.public_objects.iter().any(|card| {
                    card.card == "Island"
                        && card.zone == Battlefield
                        && card.owner == searcher
                        && card.controller == finder
                }));
            } else {
                let spell = || Action::Cast {
                    spell: exiled,
                    target: Target::Player(searcher),
                    payment: [0, 1, 0, 0, 0, 0],
                };
                let prompt = g.query_cast(finder, exiled);
                assert_eq!(prompt.cost.required, [0, 0, 0, 1, 0, 0]);
                assert!(prompt.cost.any_color);
                g.reject(
                    finder,
                    g.0.revision,
                    Action::Cast {
                        spell: exiled,
                        target: Target::Player(searcher),
                        payment: [0; 6],
                    },
                );
                g.act(staged(spell(), vec![use_mana(4, Mana::Blue)]));
                g.pair();
                assert_eq!(g.view(finder).state.life[searcher.index()], 17);
            }
            assert!(g.view(finder).found_card_play_permissions.is_empty());
            g.replay_to("SEARCH_EXILE_EVIDENCE_DIR");
        }
    }
}

fn original_definitions() -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Mystical Tutor".into(),
        Definition::Spell {
            cost: ManaCost {
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::SearchLibraryForTypesShuffleTop {
                types: [CardType::Instant, CardType::Sorcery].into(),
            }],
        },
    );
    defs.insert(
        "Donate".into(),
        Definition::ModalSpell {
            cost: ManaCost {
                generic: 2,
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            timing: SpellTiming::Sorcery,
            modes: vec![Effect::GiveControlOfPermanent],
        },
    );
    defs
}

#[test]
fn xmage_original_replacement_effect_uses_mystical_tutor_and_off_color_bolt() {
    let defs = original_definitions();
    for agent in [Player::One, Player::Two] {
        let searcher = agent.opponent();
        let mut g = Fixture::from_case(
            &defs,
            rules::Case {
                schema: 5,
                flow: rules::Flow::BeginningTurns,
                name: format!("opposition-agent-xmage-replacement-effect-{agent:?}"),
                source: rules::Source {
                    engine: "XMage".into(),
                    revision: "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
                    file: "Mage.Tests/src/test/java/org/mage/test/cards/single/cmr/OppositionAgentTest.java".into(),
                    method: "test_ReplacementEffect".into(),
                    license: "MIT".into(),
                },
                setup: Some(Setup {
                    active: agent,
                    life: [20; 2],
                    objects: vec![
                        object(EXILER, agent, Battlefield),
                        object("Lightning Bolt", searcher, Library),
                        object("Mystical Tutor", searcher, Hand),
                        object("Island", searcher, Battlefield),
                        object("Island", agent, Battlefield),
                    ],
                }),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
        );
        assert_eq!(g.view(agent).turn.unwrap().step, Step::Upkeep);
        g.pass();
        g.act(staged(
            Action::CastSpell {
                spell: Id(3),
                payment: [0, 1, 0, 0, 0, 0],
            },
            vec![use_mana(4, Mana::Blue)],
        ));
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::SearchLibrary {
            cards,
            seen,
            may_decline,
            ..
        })) = g.0.observe(agent).unwrap().prompt
        else {
            panic!("expected controlled Mystical Tutor search");
        };
        assert!(may_decline);
        assert_eq!((cards[0].id, seen[0].id), (Id(2), Id(2)));
        g.act(Action::Resolve {
            choice: ResolutionChoice::SearchLibrary { card: Some(Id(2)) },
        });
        for _ in 0..4 {
            if g.view(agent).turn.unwrap().step == Step::PrecombatMain {
                break;
            }
            g.pass();
        }
        assert_eq!(g.view(agent).turn.unwrap().step, Step::PrecombatMain);
        let view = g.view(agent);
        let (&bolt, _) = view.found_card_play_permissions.first_key_value().unwrap();
        assert!(view.state.public_objects.iter().any(|card| {
            card.card == "Lightning Bolt" && card.zone == Exile && card.id == bolt
        }));
        g.act(staged(
            cast(bolt.0, Target::Player(searcher), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(5, Mana::Blue)],
        ));
        g.pair();
        g.pair();
        let view = g.view(agent);
        assert_eq!(view.turn.unwrap().step, Step::BeginningCombat);
        assert_eq!(view.state.life[searcher.index()], 17);
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .filter(|card| card.card == "Island" && card.tapped)
                .count(),
            2
        );
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .filter(|card| card.zone == Graveyard && card.owner == searcher)
                .count(),
            2
        );
        let live = g.0.game.as_ref().unwrap();
        let recording = live.log.finish_prepared(&live.game, &defs).unwrap();
        rules::verify(&recording, &defs).unwrap();
        if let Some(dir) = std::env::var_os("SEARCH_EXILE_EVIDENCE_DIR") {
            let path = std::path::PathBuf::from(dir).join(format!("{}.json", recording.case.name));
            std::fs::write(path, serde_json::to_vec(&recording).unwrap()).unwrap();
        }
    }
}

#[test]
fn typed_tutor_exposes_its_private_window_and_rejects_ineligible_cards() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        TUTOR.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Sorcery,
            instructions: vec![Instruction::SearchLibraryForTypesShuffleTop {
                types: [CardType::Instant, CardType::Sorcery].into(),
            }],
        },
    );
    let actor = Player::One;
    let mut g = Fixture::new(
        &defs,
        "typed-tutor-reveal",
        actor,
        [20; 2],
        vec![
            object(TUTOR, actor, Hand),
            object("Island", actor, Library),
            object("Lightning Bolt", actor, Library),
        ],
    );
    g.act(Action::CastSpell {
        spell: Id(1),
        payment: [0; 6],
    });
    g.pair();
    let Some(Prompt::Resolution(ResolutionPrompt::SearchLibrary {
        cards,
        seen,
        may_decline,
        ..
    })) = g.0.observe(actor).unwrap().prompt
    else {
        panic!("expected typed library search");
    };
    assert!(may_decline);
    assert_eq!(
        cards.iter().map(|card| card.id).collect::<Vec<_>>(),
        [Id(3)]
    );
    assert_eq!(
        seen.iter().map(|card| card.id).collect::<Vec<_>>(),
        [Id(2), Id(3)]
    );
    assert!(g.0.observe(actor.opponent()).unwrap().prompt.is_none());
    let choose = |id| Action::Resolve {
        choice: ResolutionChoice::SearchLibrary { card: Some(Id(id)) },
    };
    g.reject(actor, g.0.revision, choose(2));
    g.act(choose(3));
    assert_eq!(g.view(actor.opponent()).revealed_cards, ["Lightning Bolt"]);
    g.replay_to("SEARCH_EXILE_EVIDENCE_DIR");
}

fn original_advance_to(g: &mut Fixture<'_>, step: Step) {
    for _ in 0..40 {
        let actor = g.game().decision_actor().unwrap();
        if g.view(actor).turn.unwrap().step == step {
            return;
        }
        match g.0.observe(actor).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => g.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                g.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected original checkpoint prompt: {prompt:?}"),
        }
    }
    panic!("did not reach {step:?}");
}

#[test]
fn xmage_original_donate_keeps_the_exile_permission_with_the_original_controller() {
    let defs = original_definitions();
    for agent in [Player::One, Player::Two] {
        let searcher = agent.opponent();
        let mut g = Fixture::from_case(
            &defs,
            rules::Case {
                schema: 5,
                flow: rules::Flow::BeginningTurns,
                name: format!("opposition-agent-xmage-donate-{agent:?}"),
                source: rules::Source {
                    engine: "XMage".into(),
                    revision: "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
                    file: "Mage.Tests/src/test/java/org/mage/test/cards/single/cmr/OppositionAgentTest.java".into(),
                    method: "test_DonateAgentAfter".into(),
                    license: "MIT".into(),
                },
                setup: Some(Setup {
                    active: agent,
                    life: [20; 2],
                    objects: [
                        object(EXILER, agent, Battlefield),
                        object("Donate", agent, Hand),
                        object("Lightning Bolt", searcher, Library),
                        object("Mystical Tutor", searcher, Hand),
                        object("Island", searcher, Battlefield),
                        object("Island", searcher, Battlefield),
                    ].into_iter().chain((0..4).map(|_| object("Tropical Island", agent, Battlefield))).collect(),
                }),
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
        );
        assert_eq!(g.view(agent).turn.unwrap().step, Step::Upkeep);
        g.pass();
        g.act(staged(
            Action::CastSpell {
                spell: Id(4),
                payment: [0, 1, 0, 0, 0, 0],
            },
            vec![use_mana(5, Mana::Blue)],
        ));
        g.pair();
        g.act(Action::Resolve {
            choice: ResolutionChoice::SearchLibrary { card: Some(Id(3)) },
        });
        original_advance_to(&mut g, Step::PrecombatMain);
        let view = g.view(agent);
        let (&bolt, &beneficiary) = view.found_card_play_permissions.first_key_value().unwrap();
        assert_eq!(beneficiary, agent);
        let donate = |targets| {
            staged(
                Action::CastModeWithTargets {
                    spell: Id(2),
                    mode: 0,
                    targets,
                    payment: [0, 3, 0, 0, 0, 0],
                },
                (7..=9).map(|land| use_mana(land, Mana::Blue)).collect(),
            )
        };
        g.reject(
            agent,
            g.0.revision,
            donate(vec![Target::Player(agent), Target::Player(searcher)]),
        );
        g.reject(
            agent,
            g.0.revision,
            donate(vec![Target::Player(searcher), Target::Object(Id(6))]),
        );
        g.act(donate(vec![
            Target::Player(searcher),
            Target::Object(Id(1)),
        ]));
        g.pair();
        original_advance_to(&mut g, Step::PostcombatMain);
        let view = g.view(agent);
        assert_eq!(view.characteristics[&Id(1)].controller, searcher);
        assert_eq!(view.found_card_play_permissions.get(&bolt), Some(&agent));
        assert!(
            g.game()
                .priority_prompt_for_payment(agent, true)
                .unwrap()
                .spells
                .contains(&bolt)
        );
        g.pass();
        assert!(
            !g.game()
                .priority_prompt_for_payment(searcher, true)
                .unwrap()
                .spells
                .contains(&bolt)
        );
        original_advance_to(&mut g, Step::End);
        g.act(staged(
            cast(bolt.0, Target::Player(searcher), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(10, Mana::Blue)],
        ));
        g.pair();
        let view = g.view(agent);
        assert_eq!(view.state.life[searcher.index()], 17);
        for (card, count) in [("Island", 1), ("Tropical Island", 4)] {
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.card == card && o.tapped)
                    .count(),
                count
            );
        }
        assert_eq!(
            view.state
                .public_objects
                .iter()
                .filter(|card| card.zone == Graveyard && card.owner == searcher)
                .count(),
            2
        );
        assert!(view.found_card_play_permissions.is_empty());
        let live = g.0.game.as_ref().unwrap();
        let recording = live.log.finish_prepared(&live.game, &defs).unwrap();
        rules::verify(&recording, &defs).unwrap();
        if let Some(dir) = std::env::var_os("SEARCH_EXILE_EVIDENCE_DIR") {
            let path = std::path::PathBuf::from(dir).join(format!("{}.json", recording.case.name));
            std::fs::write(path, serde_json::to_vec(&recording).unwrap()).unwrap();
        }
    }
}

#[test]
fn opposition_agent_controls_only_the_library_stage_of_an_own_library_named_search() {
    let defs = mtg_cards::turn_scenario_definitions();
    for searcher in [Player::One, Player::Two] {
        let agent = searcher.opponent();
        let name = format!("opposition-agent-named-search-{searcher:?}");
        let mut g = Fixture::from_case(
            &defs,
            rules::Case {
                schema: 5,
                flow: rules::Flow::Turns,
                source: rules::Source {
                    engine: "project-original".into(),
                    revision: "C03 Opposition Agent combined search v1".into(),
                    file: file!().into(),
                    method: name.clone(),
                    license: "project".into(),
                },
                name,
                setup: Some(Setup {
                    active: searcher,
                    life: [20; 2],
                    objects: vec![
                        object(EXILER, agent, Battlefield),
                        object("Surgical Extraction", searcher, Hand),
                        object("Lightning Bolt", searcher, Graveyard),
                        object("Lightning Bolt", searcher, Hand),
                        object("Lightning Bolt", searcher, Library),
                        object("Forest", searcher, Library),
                        object("Island", searcher, Library),
                    ],
                }),
                opening: None,
                random_outcomes: vec![0],
                decisions: vec![],
                assertions: vec![],
            },
        );
        g.act(Action::CastPaid {
            spell: Id(2),
            target: Target::Object(Id(3)),
            payment: CastPayment::Phyrexian {
                life_symbols: [0, 0, 1, 0, 0],
                payment: [0; 6],
            },
        });
        g.pair();
        let Some(Prompt::Resolution(ResolutionPrompt::SearchNameAndExile {
            scope,
            cards,
            candidates,
            ..
        })) = g.0.observe(searcher).unwrap().prompt
        else {
            panic!("expected the caster's own hand and graveyard search");
        };
        assert_eq!(scope, NamedSearchScope::HandAndGraveyard);
        assert_eq!(candidates, [Id(3), Id(4)]);
        assert_eq!(
            cards.iter().map(|card| card.id).collect::<Vec<_>>(),
            [Id(3), Id(4)]
        );
        assert!(g.0.observe(agent).unwrap().prompt.is_none());
        assert!(g.view(agent).revealed_hand.is_empty());
        let exile = |cards| Action::Resolve {
            choice: ResolutionChoice::ExileNamed { cards },
        };
        g.reject(searcher, g.0.revision, exile(vec![Id(5)]));
        g.act(exile(vec![Id(3)]));
        assert!(g.game().recorded_random_outcomes().is_empty());

        let Some(Prompt::Resolution(ResolutionPrompt::SearchNameAndExile {
            scope,
            cards,
            candidates,
            ..
        })) = g.0.observe(agent).unwrap().prompt
        else {
            panic!("expected Agent's controlled library search");
        };
        assert_eq!(scope, NamedSearchScope::Library);
        assert_eq!(candidates, [Id(5)]);
        assert_eq!(
            cards.iter().map(|card| card.id).collect::<Vec<_>>(),
            [Id(5), Id(6), Id(7)]
        );
        assert_eq!(
            g.view(agent)
                .revealed_hand
                .iter()
                .map(|card| card.id)
                .collect::<Vec<_>>(),
            [Id(4)]
        );
        assert!(g.0.observe(searcher).unwrap().prompt.is_none());
        g.reject(agent, g.0.revision, exile(vec![Id(4)]));
        g.reject(searcher, g.0.revision, exile(vec![Id(5)]));
        g.act(exile(vec![Id(5)]));
        assert_eq!(g.game().recorded_random_outcomes(), [0]);

        let view = g.view(agent);
        assert!(view.revealed_hand.is_empty());
        assert_eq!(view.found_card_play_permissions.len(), 1);
        let (&permitted, &beneficiary) =
            view.found_card_play_permissions.first_key_value().unwrap();
        assert_eq!(beneficiary, agent);
        let exiled = view
            .state
            .public_objects
            .iter()
            .filter(|card| card.zone == Exile)
            .collect::<Vec<_>>();
        assert_eq!(exiled.len(), 2);
        assert_ne!(exiled[0].id, permitted);
        assert_eq!(exiled[1].id, permitted);
        g.replay_to("SEARCH_EXILE_EVIDENCE_DIR");
    }
}
