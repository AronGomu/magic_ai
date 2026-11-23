use super::*;

#[test]
fn chart_a_course_uses_attack_history_after_combat() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        for attack in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("chart-a-course-{actor:?}-{attack}"),
                actor,
                [20; 2],
                vec![
                    object("Chart a Course", actor, Hand),
                    object("Island", actor, Battlefield),
                    object("Island", actor, Battlefield),
                    object("Grizzly Bears", actor, Battlefield),
                    object("Island", actor, Library),
                    object("Mountain", actor, Library),
                ],
            );
            for _ in 0..32 {
                let turn = game.view(actor).turn.unwrap();
                if turn.step == Step::PostcombatMain {
                    break;
                }
                let chooser = game.game().decision_actor().unwrap();
                match game.0.observe(chooser).unwrap().prompt.unwrap() {
                    Prompt::Priority(_) => game.pass(),
                    Prompt::Turn(TurnPrompt::Attackers(_)) => game.act(Action::DeclareAttackers {
                        attackers: if attack { vec![Id(4)] } else { vec![] },
                    }),
                    Prompt::Turn(TurnPrompt::Blockers(_)) => {
                        game.act(Action::DeclareBlockers { blocks: vec![] })
                    }
                    Prompt::Turn(TurnPrompt::CombatDamage(_)) => {
                        let decision = crate::choose_decision(
                            game.game(),
                            &mut GeneralistPolicy::new(game.0.definitions),
                            &mut WorkBudget { remaining: 10_000 },
                        )
                        .unwrap();
                        game.act(decision.action);
                    }
                    prompt => panic!("unexpected combat prompt {prompt:?}"),
                }
            }
            assert_eq!(game.view(actor).turn.unwrap().step, Step::PostcombatMain);
            game.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 2, 0, 0, 0, 0],
                },
                vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Blue)],
            ));
            game.pair();
            assert_eq!(game.view(actor).state.library_sizes[actor.index()], 0);
            if !attack {
                let Some(Prompt::Resolution(ResolutionPrompt::DiscardHand {
                    cards, count, ..
                })) = game.0.observe(actor).unwrap().prompt
                else {
                    panic!("expected discard");
                };
                assert_eq!(count, 1);
                assert_eq!(cards.len(), 2);
                game.act(Action::Resolve {
                    choice: ResolutionChoice::DiscardCards {
                        cards: vec![cards[0].id],
                    },
                });
            }
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, "Chart a Course", Graveyard), 1);
            game.replay_to("CHART_A_COURSE_EVIDENCE_DIR");
        }
    }
}
