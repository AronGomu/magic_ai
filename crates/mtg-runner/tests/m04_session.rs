#[path = "../../mtg-replay/tests/common/m04.rs"]
mod fixture;

use mtg_core::{Player, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy, match_play};
use mtg_runner::{
    choose_decision,
    matches::{Config, Match},
    session::{Control, Frame, Prompt, Query, Response, Session},
};

fn config() -> Config {
    let deck = serde_json::json!({
        "main": { (fixture::LAND): 48, (fixture::WARD): 4, (fixture::PROTECTED): 4, (fixture::SPELL): 4 },
        "sideboard": {}
    });
    serde_json::from_value(serde_json::json!({
        "setup": {"decks": [deck, deck], "first_chooser": "One", "seed": 1},
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 100000
    }))
    .unwrap()
}

fn cast(ordinary: &PriorityPrompt, view: &View, caster: Player) -> Option<Action> {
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
    (have_spell && ordinary.mana_sources.len() >= 2).then(|| Action::TapForMana {
        source: ordinary.mana_sources[0],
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

#[test]
fn ward_payment_uses_the_same_session_and_policy_contract_for_both_seats() {
    let defs = fixture::definitions();
    for caster in [Player::One, Player::Two] {
        let config = config();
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
            let actor = engine
                .decision_actor()
                .expect("game finished before the ward decision");
            let frame = session.observe(actor).unwrap();
            let view = frame.game.as_ref().unwrap();
            let action = match frame.prompt.as_ref().unwrap() {
                Prompt::Resolution(prompt @ ResolutionPrompt::PayMana { target, cost, .. }) => {
                    assert_eq!(actor, caster);
                    assert_eq!(
                        *cost,
                        ManaCost {
                            generic: 1,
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
                            if matches!(instructions.as_slice(), [Instruction::Ward { target: ward_target, .. }] if ward_target == target)
                    ));
                    assert_eq!(
                        view.resolving.as_ref().unwrap().controller,
                        caster.opponent()
                    );

                    let before = session.inspect().unwrap();
                    assert!(before[actor.opponent().index()].prompt.is_none());
                    let decline = Response::Game(Action::Resolve {
                        choice: ResolutionChoice::PayMana { payment: None },
                    });
                    for (rev, who, reply) in [
                        (frame.revision - 1, actor, decline.clone()),
                        (frame.revision, actor.opponent(), decline),
                        (
                            frame.revision,
                            actor,
                            Response::Game(Action::Resolve {
                                choice: ResolutionChoice::PayMana {
                                    payment: Some([u16::MAX; 6]),
                                },
                            }),
                        ),
                    ] {
                        assert!(session.submit(rev, who, reply).is_err());
                        assert_eq!(session.inspect().unwrap(), before);
                    }
                    session.advance().unwrap();
                    assert_eq!(session.inspect().unwrap(), before);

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
                        payments += 1;
                        break;
                    }
                    assert!(matches!(
                        response,
                        Action::Resolve {
                            choice: ResolutionChoice::TapMana { .. }
                        }
                    ));
                    response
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
                        cast(prompt, view, caster).unwrap_or(Action::Pass)
                    } else {
                        Action::Pass
                    }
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
        assert_eq!(payments, 1, "did not pay ward for {caster:?}");
    }
}
