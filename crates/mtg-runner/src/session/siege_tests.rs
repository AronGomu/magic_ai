use super::*;
#[path = "../../tests/common/m03b.rs"]
mod fixture;
use fixture::{A, B};

fn at_checkpoint<'a>(defs: &'a Definitions, game: Game<'a>, case: &rules::Case) -> Session<'a> {
    let mut session = Session::development(
        serde_json::from_str(include_str!(
            "../../../../fixtures/matches/forest-creatures.json"
        ))
        .unwrap(),
        defs,
        [Control::Human; 2],
    )
    .unwrap();
    let mut replay_game = Game::with_turns(defs, case.setup.as_ref().unwrap()).unwrap();
    let mut log = GameLog::new(case.clone(), &replay_game).unwrap();
    for d in &case.decisions {
        replay_game.act(d.actor, &d.action).unwrap();
        log.push(d.clone(), &replay_game).unwrap();
    }
    session.game = Some(ActiveGame {
        game,
        log,
        policy: GeneralistPolicy::new(defs),
    });
    session
}

#[test]
fn siege_root_query_submit_bot_and_replay_share_the_atomic_boundary() {
    for tax in [false, true] {
        for cast in [false, true] {
            let mut all_defs = mtg_cards::turn_scenario_definitions();
            let mut authored = fixture::definitions();
            authored.remove("Mountain");
            all_defs.extend_disjoint(&authored).unwrap();
            let (game, mut case) = fixture::pending(&all_defs, tax);
            let mut session = at_checkpoint(&all_defs, game, &case);
            session.revision = 7;
            let before = session.inspect().unwrap();
            let Prompt::SiegeCast(p) = before[0].prompt.clone().unwrap() else {
                panic!("Siege root")
            };
            assert!(before[1].prompt.is_none());
            assert_eq!(
                before[0].game.as_ref().unwrap().siege_cast,
                before[1].game.as_ref().unwrap().siege_cast
            );
            assert_eq!(p.cost.generic, u16::from(tax));
            assert_eq!(
                session.query(7, A, Query::SiegeCast).unwrap(),
                Prompt::SiegeCast(p)
            );
            for (revision, actor, action) in [
                (
                    6,
                    A,
                    Action::ResolveSiege {
                        cast,
                        payment: [0; 6],
                    },
                ),
                (
                    7,
                    B,
                    Action::ResolveSiege {
                        cast,
                        payment: [0; 6],
                    },
                ),
                (7, A, Action::Pass),
                (
                    7,
                    A,
                    Action::ResolveSiege {
                        cast: false,
                        payment: [1; 6],
                    },
                ),
                (
                    7,
                    A,
                    Action::ResolveSiege {
                        cast: true,
                        payment: [1; 6],
                    },
                ),
                (
                    7,
                    A,
                    Action::Resolve {
                        choice: ResolutionChoice::TapMana {
                            source: mtg_core::ObjectId(3),
                            mana: Mana::Blue,
                        },
                    },
                ),
            ] {
                assert!(
                    session
                        .submit(revision, actor, Response::Game(action))
                        .is_err()
                );
                assert_eq!(session.inspect().unwrap(), before);
            }
            if tax {
                assert!(
                    session
                        .submit(
                            7,
                            A,
                            Response::Game(Action::ResolveSiege {
                                cast: true,
                                payment: [0; 6],
                            })
                        )
                        .is_err()
                );
                assert_eq!(session.inspect().unwrap(), before);
            }
            let serialized = serde_json::to_vec(&before).unwrap();
            assert_eq!(
                serde_json::from_slice::<[Frame; 2]>(&serialized).unwrap(),
                before
            );
            assert!(session.query(6, A, Query::SiegeCast).is_err());
            assert!(session.query(7, B, Query::SiegeCast).is_err());
            session.advance().unwrap();
            assert_eq!(session.inspect().unwrap(), before);
            let active = session.game.as_ref().unwrap();
            let snapshot = active.game.snapshot().clone();
            let selected = crate::choose_decision(
                &active.game,
                &mut GeneralistPolicy::new(&all_defs),
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap();
            assert_eq!(active.game.snapshot(), &snapshot);
            let payment = Action::ResolveSiege {
                cast: true,
                payment: [0; 6],
            };
            if tax {
                let Action::PayWithManaAbilities { action, abilities } = &selected.action else {
                    panic!("expected the bot to stage Siege funding");
                };
                let query = Query::ManaPayment {
                    action: Box::new(payment),
                    abilities: abilities.clone(),
                };
                assert!(session.query(6, A, query.clone()).is_err());
                assert!(session.query(7, B, query.clone()).is_err());
                let Prompt::ManaPayment(projected) = session.query(7, A, query).unwrap() else {
                    panic!("expected Siege payment projection");
                };
                assert_eq!(
                    **action,
                    Action::ResolveSiege {
                        cast: true,
                        payment: projected.available
                    }
                );
                assert_eq!(session.inspect().unwrap(), before);
            } else {
                assert_eq!(selected.action, payment);
            }
            let action = if cast {
                selected.action
            } else {
                Action::ResolveSiege {
                    cast: false,
                    payment: [0; 6],
                }
            };
            let revision = session.revision;
            session
                .submit(revision, A, Response::Game(action.clone()))
                .unwrap();
            case.decisions.push(Decision { actor: A, action });
            assert_eq!(session.revision, revision + 1);
            let record = rules::execute(&case, &all_defs).unwrap();
            rules::verify(&record, &all_defs).unwrap();
            assert_eq!(
                record.checkpoints.last().unwrap().observations,
                [
                    session.game.as_ref().unwrap().game.observe(A),
                    session.game.as_ref().unwrap().game.observe(B)
                ]
            );
            assert!(
                session
                    .game
                    .as_ref()
                    .unwrap()
                    .game
                    .siege_cast_prompt(A)
                    .unwrap()
                    .is_none()
            );
            assert!(
                session
                    .query(session.revision, A, Query::SiegeCast)
                    .is_err()
            );
        }
    }
}

#[test]
fn siege_bot_declines_unfundable_tax_and_budget_failure_does_not_apply() {
    let defs = fixture::definitions();
    let (mut game, mut case) = fixture::pending_with_land(&defs, true, false);
    let before = game.snapshot().clone();
    assert!(
        crate::policy_step(
            &mut game,
            &mut GeneralistPolicy::new(&defs),
            &mut WorkBudget { remaining: 0 }
        )
        .is_err()
    );
    assert_eq!(game.snapshot(), &before);
    let d = crate::policy_step(
        &mut game,
        &mut GeneralistPolicy::new(&defs),
        &mut WorkBudget { remaining: 10000 },
    )
    .unwrap();
    assert_eq!(
        d.action,
        Action::ResolveSiege {
            cast: false,
            payment: [0; 6]
        }
    );
    case.decisions.push(d);
    let record = rules::execute(&case, &defs).unwrap();
    rules::verify(&record, &defs).unwrap();
    assert!(
        game.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "siege" && o.zone == mtg_core::Zone::Exile)
    );
}

#[test]
fn siege_bot_advance_matches_engine_selection_at_each_mana_boundary() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut authored = fixture::definitions();
    authored.remove("Mountain");
    defs.extend_disjoint(&authored).unwrap();
    for (tax, land) in [(false, true), (true, true), (true, false)] {
        let (game, mut case) = fixture::pending_with_land(&defs, tax, land);
        let mut session = at_checkpoint(&defs, game, &case);
        session.controls = [Control::Bot; 2];
        for _ in 0..2 {
            let active = session.game.as_ref().unwrap();
            if active.game.siege_cast_prompt(A).unwrap().is_none() {
                break;
            }
            let before = session.inspect().unwrap();
            let decision = crate::choose_decision(
                &active.game,
                &mut GeneralistPolicy::new(&defs),
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap();
            assert_eq!(session.inspect().unwrap(), before);
            case.decisions.push(decision);
            session.advance().unwrap();
            let record = rules::execute(&case, &defs).unwrap();
            rules::verify(&record, &defs).unwrap();
            assert_eq!(
                record.checkpoints.last().unwrap().observations,
                [
                    session.game.as_ref().unwrap().game.observe(A),
                    session.game.as_ref().unwrap().game.observe(B)
                ]
            );
        }
        assert!(
            session
                .game
                .as_ref()
                .unwrap()
                .game
                .siege_cast_prompt(A)
                .unwrap()
                .is_none()
        );
    }
}
