#[path = "../../mtg-replay/tests/common/m04.rs"]
mod fixture;

use fixture::{COLORLESS, LIFE, Toll};
use mtg_core::{Player, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy, match_play};
use mtg_runner::{
    choose_decision,
    matches::{Config, Match},
    session::{Control, Frame, Prompt, Query, Response, Session},
};

fn config(toll: Toll) -> Config {
    let mut deck = serde_json::json!({
        "main": { (fixture::LAND): 48, (fixture::WARD): 4, (fixture::PROTECTED): 4, (fixture::SPELL): 4 },
        "sideboard": {}
    });
    if toll == Toll::Colorless {
        deck["main"][fixture::LAND] = 44.into();
        deck["main"][fixture::FORK] = 4.into();
    }
    serde_json::from_value(serde_json::json!({
        "setup": {"decks": [deck, deck], "first_chooser": "One", "seed": 1},
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 100000
    }))
    .unwrap()
}

fn cast(ordinary: &PriorityPrompt, view: &View, caster: Player, toll: Toll) -> Option<Action> {
    let target = view
        .state
        .public_objects
        .iter()
        .find(|o| {
            o.zone == Zone::Battlefield
                && o.controller == caster.opponent()
                && o.card == fixture::WARD
        })?
        .id;
    if let Some(spell) = ordinary.spells.first() {
        return Some(Action::Cast {
            spell: *spell,
            target: Target::Object(target),
            payment: [0, 1, 0, 0, 0, 0],
        });
    }
    let have_spell = view.state.own_hand.iter().any(|o| o.card == fixture::SPELL);
    let sources = |card| {
        view.state
            .public_objects
            .iter()
            .filter(move |o| o.card == card && ordinary.mana_sources.contains(&o.id))
    };
    if !have_spell
        || sources(fixture::LAND).count() < 2
        || (toll == Toll::Colorless && sources(fixture::FORK).next().is_none())
    {
        return None;
    }
    Some(Action::TapLand {
        source: sources(fixture::LAND).next()?.id,
        mana: Mana::Blue,
    })
}

fn submit(
    session: &mut Session<'_>,
    engine: &mut Game<'_>,
    frame: &Frame,
    actor: Player,
    action: Action,
) {
    session
        .submit(frame.revision, actor, Response::Game(action.clone()))
        .unwrap();
    engine.act(actor, &action).unwrap();
    for seat in [actor, actor.opponent()] {
        let after = session.observe(seat).unwrap();
        assert_eq!(after.revision, frame.revision + 1);
        assert_eq!(after.game, Some(engine.observe(seat)));
    }
}

fn check_rejected(
    session: &mut Session<'_>,
    frame: &Frame,
    actor: Player,
    decline: ResolutionChoice,
    invalid: ResolutionChoice,
) {
    let before = session.inspect().unwrap();
    assert!(before[actor.opponent().index()].prompt.is_none());
    for (revision, who, choice) in [
        (frame.revision - 1, actor, decline.clone()),
        (frame.revision, actor.opponent(), decline),
        (frame.revision, actor, invalid),
    ] {
        assert!(
            session
                .submit(revision, who, Response::Game(Action::Resolve { choice }))
                .is_err()
        );
        assert_eq!(session.inspect().unwrap(), before);
    }
    session.advance().unwrap();
    assert_eq!(session.inspect().unwrap(), before);
}

#[test]
fn ward_payment_uses_the_same_session_and_policy_contract_for_both_seats() {
    for toll in [Toll::Generic, Toll::Colorless, Toll::Life] {
        verify_toll_sessions(toll);
    }
}

fn verify_toll_sessions(toll: Toll) {
    let defs = fixture::definitions(toll);
    for caster in [Player::One, Player::Two] {
        let config = config(toll);
        let mut host = Match::development(config.setup.clone(), &defs).unwrap();
        let start = match_play::Action::ChooseStarter {
            starter: caster.opponent(),
        };
        host.act(Player::One, &start).unwrap();
        let request = host.game_request().unwrap().unwrap();
        let mut engine = Game::start_seeded(&defs, &request.opening, request.seed).unwrap();
        let mut session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
        let mut policy = GeneralistPolicy::new(&defs);
        session
            .submit(0, Player::One, Response::Match(start))
            .unwrap();
        session.advance().unwrap();

        let mut payments = 0;
        for _ in 0..800 {
            let actor = engine.decision_actor().unwrap_or_else(|| {
                let view = engine.observe(caster);
                panic!(
                    "{toll:?} ward for {caster:?} never presented. Game ended {:?}, life {:?}",
                    view.progress, view.state.life
                )
            });
            let frame = session.observe(actor).unwrap();
            let view = frame.game.as_ref().unwrap();
            let action = match frame.prompt.as_ref().unwrap() {
                Prompt::Resolution(
                    prompt @ ResolutionPrompt::PayMana {
                        target,
                        cost,
                        available,
                        mana_sources,
                        ..
                    },
                ) => {
                    assert_eq!(actor, caster);
                    assert_eq!(
                        *cost,
                        ManaCost {
                            generic: u16::from(toll == Toll::Generic),
                            required: if toll == Toll::Colorless {
                                COLORLESS
                            } else {
                                [0; 6]
                            },
                            ..Default::default()
                        }
                    );
                    assert_eq!(
                        engine.resolution_prompt(actor).unwrap().as_ref(),
                        Some(prompt)
                    );
                    assert!(view.stack.iter().any(|spell| spell.object == *target));
                    assert!(matches!(
                        &view.stack.last().unwrap().kind,
                        SpellKind::TriggeredAbility { instructions, .. }
                            if match instructions.as_slice() {
                                [Instruction::Ward { target: ward_target, .. }]
                                | [Instruction::WardWithCost { target: ward_target, .. }] => ward_target == target,
                                _ => false,
                            }
                    ));
                    assert_eq!(
                        view.resolving.as_ref().unwrap().controller,
                        caster.opponent()
                    );

                    let blue = [0, 1, 0, 0, 0, 0];
                    check_rejected(
                        &mut session,
                        &frame,
                        actor,
                        ResolutionChoice::PayMana { payment: None },
                        ResolutionChoice::PayMana {
                            payment: Some(if toll == Toll::Colorless {
                                blue
                            } else {
                                [u16::MAX; 6]
                            }),
                        },
                    );
                    if toll == Toll::Colorless && available[Mana::Blue.index()] == 0 {
                        // Give the policy enough total mana but none of the required kind.
                        submit(
                            &mut session,
                            &mut engine,
                            &frame,
                            actor,
                            Action::Resolve {
                                choice: ResolutionChoice::TapMana {
                                    source: mana_sources
                                        .iter()
                                        .find(|source| source.choices == [Mana::Blue])
                                        .unwrap()
                                        .source,
                                    mana: Mana::Blue,
                                },
                            },
                        );
                        continue;
                    }

                    let response = choose_decision(
                        &engine,
                        &mut policy,
                        &mut WorkBudget { remaining: 100000 },
                    )
                    .unwrap()
                    .action;
                    if matches!(
                        response,
                        Action::Resolve {
                            choice: ResolutionChoice::PayMana { payment: Some(_) }
                        }
                    ) {
                        submit(&mut session, &mut engine, &frame, actor, response);
                        assert_eq!(engine.observe(actor).stack.last().unwrap().object, *target);
                        assert!(engine.resolution_prompt(actor).unwrap().is_none());
                        if toll == Toll::Colorless {
                            assert_eq!(engine.observe(actor).mana[actor.index()], blue);
                        }
                        payments += 1;
                        break;
                    }
                    assert!(matches!(
                        response,
                        Action::Resolve {
                            choice: ResolutionChoice::TapMana { .. }
                        }
                    ));
                    if toll == Toll::Colorless {
                        assert!(matches!(
                            response,
                            Action::Resolve {
                                choice: ResolutionChoice::TapMana {
                                    mana: Mana::Colorless,
                                    ..
                                }
                            }
                        ));
                    }
                    response
                }
                Prompt::Resolution(
                    prompt @ ResolutionPrompt::PayLife {
                        target,
                        amount,
                        can_pay,
                        ..
                    },
                ) => {
                    assert_eq!(toll, Toll::Life);
                    assert_eq!(actor, caster);
                    assert_eq!(*amount, LIFE);
                    assert!(*can_pay);
                    assert_eq!(
                        engine.resolution_prompt(actor).unwrap().as_ref(),
                        Some(prompt)
                    );
                    check_rejected(
                        &mut session,
                        &frame,
                        actor,
                        ResolutionChoice::PayLife { pay: false },
                        ResolutionChoice::PayMana { payment: None },
                    );
                    let response = choose_decision(
                        &engine,
                        &mut policy,
                        &mut WorkBudget { remaining: 100000 },
                    )
                    .unwrap()
                    .action;
                    assert_eq!(
                        response,
                        Action::Resolve {
                            choice: ResolutionChoice::PayLife { pay: true }
                        }
                    );
                    let life = view.state.life[actor.index()];
                    submit(&mut session, &mut engine, &frame, actor, response);
                    let after = engine.observe(actor);
                    assert_eq!(after.state.life[actor.index()], life - i32::from(LIFE));
                    assert_eq!(after.stack.last().unwrap().object, *target);
                    payments += 1;
                    break;
                }
                Prompt::Priority(prompt) => {
                    if let Some(land) = prompt.lands.first() {
                        Action::PlayLand { land: *land }
                    } else if let Some(spell) = prompt.creature_spells.first() {
                        Action::CastCreature {
                            spell: *spell,
                            payment: [0; 6],
                        }
                    } else if actor == caster && view.stack.is_empty() {
                        cast(prompt, view, caster, toll).unwrap_or(Action::Pass)
                    } else {
                        Action::Pass
                    }
                }
                Prompt::Turn(TurnPrompt::Attackers(_)) => {
                    Action::DeclareAttacks { attacks: vec![] }
                }
                _ => {
                    choose_decision(&engine, &mut policy, &mut WorkBudget { remaining: 100000 })
                        .unwrap()
                        .action
                }
            };
            if let Action::Cast { spell, target, .. } = action {
                let prompt = session
                    .query(frame.revision, actor, Query::TargetedCast(spell))
                    .unwrap();
                let Prompt::TargetedCast(prompt) = prompt else {
                    panic!("wrong cast prompt")
                };
                assert!(prompt.targets.contains(&target));
                for permanent in view
                    .state
                    .public_objects
                    .iter()
                    .filter(|o| o.zone == Zone::Battlefield && o.card == fixture::PROTECTED)
                {
                    assert!(!prompt.targets.contains(&Target::Object(permanent.id)));
                }
            }
            submit(&mut session, &mut engine, &frame, actor, action);
        }
        assert_eq!(payments, 1, "did not pay {toll:?} ward for {caster:?}");
    }
}
