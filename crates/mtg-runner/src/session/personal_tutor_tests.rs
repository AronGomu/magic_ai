//! The printed sorcery uses the private typed search path.
use super::*;

#[test]
fn personal_tutor_reveals_only_the_choice_and_shuffles_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for choose in [false, true] {
            let name = format!("personal-tutor-{caster:?}-{choose}");
            let mut session = Fixture::from_case(
                &defs,
                rules::Case {
                    schema: 5,
                    flow: rules::Flow::Turns,
                    source: rules::Source {
                        engine: "project-original".into(),
                        revision: "C03 Personal Tutor v1".into(),
                        file: file!().into(),
                        method: name.clone(),
                        license: "project".into(),
                    },
                    name,
                    setup: Some(Setup {
                        active: caster,
                        life: [20; 2],
                        objects: vec![
                            object("Personal Tutor", caster, Hand),
                            object("Island", caster, Battlefield),
                            object("Forest", caster, Library),
                            object("Ponder", caster, Library),
                            object("Lightning Bolt", caster, Library),
                            object("Mountain", opponent, Library),
                        ],
                    }),
                    opening: None,
                    random_outcomes: vec![0, 1],
                    decisions: vec![],
                    assertions: vec![],
                },
            );
            session.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 1, 0, 0, 0, 0],
                },
                vec![use_mana(2, Mana::Blue)],
            ));
            session.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::SearchLibrary { cards, seen, .. })) =
                session.0.observe(caster).unwrap().prompt
            else {
                panic!("expected the private sorcery search");
            };
            assert_eq!(
                cards.iter().map(|card| card.id).collect::<Vec<_>>(),
                [Id(4)]
            );
            assert_eq!(
                seen.iter().map(|card| card.id).collect::<Vec<_>>(),
                [Id(3), Id(4), Id(5)]
            );
            assert!(session.0.observe(opponent).unwrap().prompt.is_none());
            let search = |card| Action::Resolve {
                choice: ResolutionChoice::SearchLibrary { card },
            };
            session.reject(caster, session.0.revision, search(Some(Id(3))));
            session.reject(caster, session.0.revision, search(Some(Id(5))));
            session.reject(opponent, session.0.revision, search(Some(Id(4))));
            session.act(search(choose.then_some(Id(4))));
            assert_eq!(
                session.game().recorded_random_outcomes().len(),
                if choose { 1 } else { 2 }
            );
            for viewer in [caster, opponent] {
                let view = session.view(viewer);
                assert_eq!(view.state.library_sizes[caster.index()], 3);
                assert_eq!(
                    view.revealed_cards,
                    if choose { vec!["Ponder"] } else { vec![] }
                );
            }
            // With the fixed shuffle tape, the top draw distinguishes selection
            // from decline without inspecting the hidden library directly.
            let first_draw = if choose { "Ponder" } else { "Lightning Bolt" };
            for _ in 0..45 {
                if session.view(caster).state.library_sizes[caster.index()] == 2 {
                    break;
                }
                let actor = session.game().decision_actor().unwrap();
                let decision = match session.0.observe(actor).unwrap().prompt {
                    Some(Prompt::Priority(_)) => Action::Pass,
                    _ => {
                        crate::choose_decision(
                            session.game(),
                            &mut GeneralistPolicy::new(&defs),
                            &mut WorkBudget { remaining: 10000 },
                        )
                        .unwrap()
                        .action
                    }
                };
                session.act(decision);
            }
            assert_eq!(session.view(caster).state.own_hand[0].card, first_draw);
            session.replay_to("PERSONAL_TUTOR_EVIDENCE_DIR");
        }
    }
}

#[test]
fn enlightened_tutor_casts_off_turn_and_finds_each_printed_type_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for (id, selected) in [(4, "Torpor Orb"), (5, "Blood Moon")] {
            let name = format!("enlightened-tutor-{caster:?}-{id}");
            let mut session = Fixture::from_case(
                &defs,
                rules::Case {
                    schema: 5,
                    flow: rules::Flow::Turns,
                    source: rules::Source {
                        engine: "project-original".into(),
                        revision: "C03 Enlightened Tutor v1".into(),
                        file: file!().into(),
                        method: name.clone(),
                        license: "project".into(),
                    },
                    name,
                    setup: Some(Setup {
                        active: opponent,
                        life: [20; 2],
                        objects: vec![
                            object("Enlightened Tutor", caster, Hand),
                            object("Plains", caster, Battlefield),
                            object("Forest", caster, Library),
                            object("Torpor Orb", caster, Library),
                            object("Blood Moon", caster, Library),
                        ],
                    }),
                    opening: None,
                    random_outcomes: vec![0],
                    decisions: vec![],
                    assertions: vec![],
                },
            );
            session.pass();
            session.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [1, 0, 0, 0, 0, 0],
                },
                vec![use_mana(2, Mana::White)],
            ));
            session.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::SearchLibrary { cards, .. })) =
                session.0.observe(caster).unwrap().prompt
            else {
                panic!("expected the private typed search");
            };
            assert_eq!(
                cards.iter().map(|card| card.id).collect::<Vec<_>>(),
                [Id(4), Id(5)]
            );
            assert!(session.0.observe(opponent).unwrap().prompt.is_none());
            let search = |id| Action::Resolve {
                choice: ResolutionChoice::SearchLibrary { card: Some(Id(id)) },
            };
            session.reject(caster, session.0.revision, search(3));
            session.reject(opponent, session.0.revision, search(id));
            session.act(search(id));
            assert_eq!(session.game().recorded_random_outcomes(), [0]);
            for viewer in [caster, opponent] {
                assert_eq!(session.view(viewer).revealed_cards, [selected]);
            }
            for _ in 0..40 {
                if !session.view(caster).state.own_hand.is_empty() {
                    break;
                }
                let actor = session.game().decision_actor().unwrap();
                let action = match session.0.observe(actor).unwrap().prompt {
                    Some(Prompt::Priority(_)) => Action::Pass,
                    _ => {
                        crate::choose_decision(
                            session.game(),
                            &mut GeneralistPolicy::new(&defs),
                            &mut WorkBudget { remaining: 10000 },
                        )
                        .unwrap()
                        .action
                    }
                };
                session.act(action);
            }
            assert_eq!(session.view(caster).state.own_hand[0].card, selected);
            session.replay_to("ENLIGHTENED_TUTOR_EVIDENCE_DIR");
        }
    }
}
