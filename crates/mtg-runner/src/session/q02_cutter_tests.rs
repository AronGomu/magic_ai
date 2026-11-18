//! Prepared headless Session exercising the public attachment and funding decisions.
use super::*;
use mtg_core::Zone;

const CUTTER: ObjectId = ObjectId(1);
const ZERO: [u16; 6] = [0; 6];
const MIXED: [u16; 6] = [0, 1, 0, 1, 0, 0];

fn submit(session: &mut Session<'_>, action: Action) {
    let actor = session
        .game
        .as_ref()
        .unwrap()
        .game
        .decision_actor()
        .unwrap();
    let revision = session.revision;
    assert!(session.observe(actor.opponent()).unwrap().prompt.is_none());
    session
        .submit(revision, actor, Response::Game(action))
        .unwrap();
    assert_eq!(session.revision, revision + 1);
}

fn reject(session: &mut Session<'_>, actor: Player, revision: u64, action: Action) {
    let frames = session.inspect().unwrap();
    let before = session.game.as_ref().unwrap().game.snapshot().clone();
    assert!(
        session
            .submit(revision, actor, Response::Game(action))
            .is_err()
    );
    assert_eq!(session.inspect().unwrap(), frames);
    assert_eq!(session.game.as_ref().unwrap().game.snapshot(), &before);
}

fn pair(session: &mut Session<'_>) {
    submit(session, Action::Pass);
    submit(session, Action::Pass);
}

#[test]
fn cutter_host_attachment_and_equip_replay_for_both_players() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        for use_bot in [false, true] {
            let config = serde_json::from_str(include_str!(
                "../../../../fixtures/matches/featured-izzet-mirror.json"
            ))
            .unwrap();
            let mut session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
            let setup = Setup {
                active: actor,
                life: [20, 20],
                objects: [
                    ("Cori-Steel Cutter", Zone::Battlefield),
                    ("Mountain", Zone::Battlefield),
                    ("Mountain", Zone::Battlefield),
                    ("Mountain", Zone::Battlefield),
                    ("Island", Zone::Battlefield),
                    ("Lightning Bolt", Zone::Hand),
                    ("Lightning Bolt", Zone::Hand),
                ]
                .map(|(card, zone)| SetupObject {
                    card: card.into(),
                    owner: actor,
                    zone,
                })
                .into(),
            };
            let game = Game::with_turns_and_random(&defs, &setup, &[]).unwrap();
            let name = format!(
                "cutter-session-{actor:?}-{}",
                if use_bot {
                    "bot-accept"
                } else {
                    "human-decline-equip"
                }
            );
            let log = GameLog::new(
                rules::Case {
                    schema: 5,
                    flow: rules::Flow::Turns,
                    name: name.clone(),
                    source: rules::Source {
                        engine: "project-original".into(),
                        revision: "Q02 CARD06".into(),
                        file: file!().into(),
                        method: "cutter_host_attachment_and_equip_replay_for_both_players".into(),
                        license: "project".into(),
                    },
                    setup: Some(setup),
                    opening: None,
                    random_outcomes: vec![],
                    decisions: vec![],
                    assertions: vec![],
                },
                &game,
            )
            .unwrap();
            session.game = Some(ActiveGame {
                game,
                log,
                policy: GeneralistPolicy::new(&defs),
            });
            for (spell, source) in [(6, 2), (7, 3)] {
                submit(
                    &mut session,
                    Action::PayWithManaAbilities {
                        action: Box::new(Action::Cast {
                            spell: ObjectId(spell),
                            target: Target::Player(actor.opponent()),
                            payment: [0, 0, 0, 1, 0, 0],
                        }),
                        abilities: vec![ManaUse {
                            source: ObjectId(source),
                            mana: Mana::Red,
                        }],
                    },
                );
                pair(&mut session);
            }
            let frame = session.observe(actor).unwrap();
            let Some(Prompt::Resolution(ResolutionPrompt::Attach {
                actor: decider,
                equipment,
                creature,
            })) = frame.prompt
            else {
                panic!("expected Session attachment prompt")
            };
            assert_eq!((decider, equipment), (actor, CUTTER));
            let attach = Action::Resolve {
                choice: ResolutionChoice::Attach { attach: use_bot },
            };
            let revision = frame.revision;
            reject(&mut session, actor.opponent(), revision, attach.clone());
            reject(&mut session, actor, revision - 1, attach.clone());
            reject(&mut session, actor, revision, Action::Pass);
            assert!(
                session
                    .query(revision, actor, Query::Equip(CUTTER))
                    .is_err()
            );
            let decision_index = session.game.as_ref().unwrap().log.len();
            if use_bot {
                session.controls[actor.index()] = Control::Bot;
                session.advance().unwrap();
                session.controls[actor.index()] = Control::Human;
                assert_eq!(session.revision, revision + 1);
            } else {
                submit(&mut session, attach.clone());
            }
            pair(&mut session);
            if !use_bot {
                let revision = session.revision;
                let before = session.inspect().unwrap();
                let query = Query::Equip(CUTTER);
                assert!(
                    session
                        .query(revision, actor.opponent(), query.clone())
                        .is_err()
                );
                assert!(session.query(revision - 1, actor, query.clone()).is_err());
                let Prompt::Equip(options) = session.query(revision, actor, query).unwrap() else {
                    panic!("expected Session equip query")
                };
                assert_eq!(options.targets, [creature]);
                let equip = |payment| Action::Equip {
                    source: CUTTER,
                    target: creature,
                    payment,
                };
                let abilities = vec![
                    ManaUse {
                        source: ObjectId(4),
                        mana: Mana::Red,
                    },
                    ManaUse {
                        source: ObjectId(5),
                        mana: Mana::Blue,
                    },
                ];
                let Prompt::ManaPayment(preview) = session
                    .query(
                        revision,
                        actor,
                        Query::ManaPayment {
                            action: Box::new(equip(ZERO)),
                            abilities: abilities.clone(),
                        },
                    )
                    .unwrap()
                else {
                    panic!("expected Session funding prompt")
                };
                assert_eq!(preview.cost, options.cost);
                assert_eq!(preview.cost.mana_payment(preview.available), Some(MIXED));
                assert_eq!(session.inspect().unwrap(), before);
                reject(&mut session, actor, revision, equip(ZERO));
                submit(
                    &mut session,
                    Action::PayWithManaAbilities {
                        action: Box::new(equip(MIXED)),
                        abilities,
                    },
                );
                pair(&mut session);
            }
            for perspective in [Player::One, Player::Two] {
                let view = session.observe(perspective).unwrap().game.unwrap();
                let cutter = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == CUTTER)
                    .unwrap();
                assert_eq!(cutter.attached_to, Some(creature));
                assert_eq!(view.characteristics[&creature].stats, Some((2, 2)));
            }

            // Resolve the remaining turn choices normally. The opponent's
            // empty library ends the game during their draw step.
            for _ in 0..48 {
                let active = session.game.as_ref().unwrap();
                let Some(actor) = active.game.decision_actor() else {
                    break;
                };
                let action = match session.observe(actor).unwrap().prompt.unwrap() {
                    Prompt::Priority(_) => Action::Pass,
                    Prompt::Turn(TurnPrompt::Attackers(_)) => {
                        Action::DeclareAttackers { attackers: vec![] }
                    }
                    other => panic!("unexpected continuation {other:?}"),
                };
                submit(&mut session, action);
            }
            let active = session.game.as_ref().unwrap();
            let recording = active.log.finish(&active.game, &defs, false, true).unwrap();
            assert_eq!(
                recording.case.decisions[decision_index],
                Decision {
                    actor,
                    action: attach
                }
            );
            let bytes = serde_json::to_vec(&recording).unwrap();
            rules::verify(&serde_json::from_slice(&bytes).unwrap(), &defs).unwrap();
            if let Some(dir) = std::env::var_os("MTG_CARD06_RECORDINGS") {
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("{name}.json")),
                    bytes,
                )
                .unwrap();
            }
        }
    }
}
