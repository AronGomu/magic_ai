use mtg_core::{
    ObjectId,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::match_play;
use mtg_runner::{
    matches::{Config, Match},
    session::{Control, Prompt, Query, Response, Session},
};
use serde_json::json;

#[test]
fn staged_cast_query_is_private_and_revision_bound_on_the_shared_host() {
    staged_cast_query(false);
}

#[test]
fn modified_cast_query_is_private_and_revision_bound_on_the_shared_host() {
    staged_cast_query(true);
}

fn staged_cast_query(modified: bool) {
    let flash = Definition::Instant {
        cost: ManaCost {
            generic: if modified { 2 } else { 1 },
            ..Default::default()
        },
        effect: Effect::Damage { amount: 1 },
    };
    let mut defs = Definitions::from([
        (
            "Signal Shoal".into(),
            Definition::BasicLand { mana: Mana::Red },
        ),
        ("Beacon Flash".into(), flash.clone()),
        ("Beacon Flare".into(), flash.clone()),
        ("Beacon Spark".into(), flash.clone()),
        ("Beacon Ray".into(), flash),
    ]);
    let mut deck = json!({"main": {
        "Signal Shoal": 44, "Beacon Flash": 4, "Beacon Flare": 4,
        "Beacon Spark": 4, "Beacon Ray": 4
    }, "sideboard": {}});
    if modified {
        defs.insert(
            "Signal Calibrator".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
                static_abilities: [StaticAbility::ModifySpellCost {
                    player: SpellCostPlayer::Controller,
                    change: GenericCostChange::Reduce(1),
                }]
                .into(),
            },
        );
        defs.mark_opening_battlefield("Signal Calibrator").unwrap();
        deck["main"]["Signal Shoal"] = json!(40);
        deck["main"]["Signal Calibrator"] = json!(4);
    }
    let config: Config = serde_json::from_value(json!({
        "setup": {"decks": [deck, deck], "first_chooser": "One", "seed": if modified { 7 } else { 1 }},
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 3, "max_decisions": 200, "work_per_decision": 10000
    }))
    .unwrap();
    let start = match_play::Action::ChooseStarter { starter: A };
    let mut host = Match::development(config.setup.clone(), &defs).unwrap();
    host.act(A, &start).unwrap();
    let request = host.game_request().unwrap().unwrap();
    let mut direct = Game::start_seeded(&defs, &request.opening, request.seed).unwrap();
    let mut session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
    session.submit(0, A, Response::Match(start)).unwrap();
    session.advance().unwrap();

    for _ in 0..120 {
        let actor = direct.decision_actor().unwrap();
        let frame = session.observe(actor).unwrap();
        let view = frame.game.as_ref().unwrap();
        let has_calibrator = view.state.public_objects.iter().any(|o| {
            o.card == "Signal Calibrator" && o.zone == Zone::Battlefield && o.controller == actor
        });
        let action = match frame.prompt.as_ref().unwrap() {
            Prompt::Opening(OpeningPrompt::Mulligan { .. }) => Action::Mulligan { take: false },
            Prompt::Opening(OpeningPrompt::BeginOnBattlefield { candidates, .. }) => {
                Action::BeginOnBattlefield {
                    card: candidates.first().copied().filter(|_| !has_calibrator),
                }
            }
            Prompt::Priority(p) => {
                if let Some((spell, source)) = view
                    .state
                    .own_hand
                    .iter()
                    .find(|o| o.card.starts_with("Beacon "))
                    .zip(p.mana_sources.first())
                    .filter(|_| !modified || has_calibrator)
                {
                    let announce = |payment| Action::Cast {
                        spell: spell.id,
                        target: Target::Player(actor.opponent()),
                        payment,
                    };
                    let query = |abilities| Query::ManaPayment {
                        action: Box::new(announce([0; 6])),
                        abilities,
                    };
                    let before = session.inspect().unwrap();
                    assert!(before[actor.opponent().index()].prompt.is_none());
                    assert!(
                        session
                            .query(frame.revision, actor.opponent(), query(vec![]))
                            .is_err()
                    );
                    assert!(
                        session
                            .query(frame.revision - 1, actor, query(vec![]))
                            .is_err()
                    );
                    let Prompt::ManaPayment(empty) =
                        session.query(frame.revision, actor, query(vec![])).unwrap()
                    else {
                        panic!("missing staged payment prompt")
                    };
                    assert_eq!(empty.actor, actor);
                    assert_eq!(
                        empty.cost,
                        ManaCost {
                            generic: 1,
                            ..Default::default()
                        }
                    );
                    assert_eq!(empty.available, [0; 6]);
                    assert_eq!(empty.mana_sources[0].choices, [Mana::Red]);
                    let ability = ManaUse {
                        source: *source,
                        mana: Mana::Red,
                    };
                    let Prompt::ManaPayment(draft) = session
                        .query(frame.revision, actor, query(vec![ability]))
                        .unwrap()
                    else {
                        panic!("missing funded preview")
                    };
                    assert_eq!(
                        draft,
                        direct
                            .mana_payment_prompt(actor, &announce([0; 6]), &[ability])
                            .unwrap()
                    );
                    assert_eq!(draft.available, [0, 0, 0, 1, 0, 0]);
                    assert_eq!(session.inspect().unwrap(), before);
                    let staged = |payment| Action::PayWithManaAbilities {
                        action: Box::new(announce(payment)),
                        abilities: vec![ability],
                    };
                    let hidden = before[actor.opponent().index()]
                        .game
                        .as_ref()
                        .unwrap()
                        .state
                        .own_hand[0]
                        .id;
                    let bad_source = |id| {
                        vec![ManaUse {
                            source: id,
                            mana: Mana::Red,
                        }]
                    };
                    let absent = ObjectId(u64::MAX);
                    let wrong_source = |source| {
                        session
                            .query(frame.revision, actor, query(bad_source(source)))
                            .unwrap_err()
                    };
                    assert_eq!(wrong_source(hidden), wrong_source(absent));
                    let mut rejected = |source| {
                        session
                            .submit(
                                frame.revision,
                                actor,
                                Response::Game(Action::PayWithManaAbilities {
                                    action: Box::new(announce(draft.available)),
                                    abilities: bad_source(source),
                                }),
                            )
                            .unwrap_err()
                    };
                    assert_eq!(rejected(hidden), rejected(absent));
                    assert_eq!(session.inspect().unwrap(), before);
                    let invalid = Response::Game(staged([0, 1, 0, 0, 0, 0]));
                    assert!(session.submit(frame.revision, actor, invalid).is_err());
                    assert_eq!(session.inspect().unwrap(), before);
                    let success = staged(draft.available);
                    assert!(
                        session
                            .submit(
                                frame.revision,
                                actor.opponent(),
                                Response::Game(success.clone())
                            )
                            .is_err()
                    );
                    assert_eq!(session.inspect().unwrap(), before);
                    session
                        .submit(frame.revision, actor, Response::Game(success.clone()))
                        .unwrap();
                    direct.act(actor, &success).unwrap();
                    for seat in [A, B] {
                        let after = session.observe(seat).unwrap();
                        assert_eq!(after.revision, frame.revision + 1);
                        assert_eq!(after.game, Some(direct.observe(seat)));
                        assert!(
                            after
                                .game
                                .unwrap()
                                .state
                                .public_objects
                                .iter()
                                .any(|o| o.id == *source
                                    && o.zone == Zone::Battlefield
                                    && o.tapped)
                        );
                    }
                    let committed = session.inspect().unwrap();
                    assert!(session.query(frame.revision, actor, query(vec![])).is_err());
                    assert!(
                        session
                            .submit(frame.revision, actor, Response::Game(success))
                            .is_err()
                    );
                    assert_eq!(session.inspect().unwrap(), committed);
                    return;
                }
                if let Some(land) = p.lands.first() {
                    Action::PlayLand { land: *land }
                } else {
                    Action::Pass
                }
            }
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                Action::DeclareAttackers { attackers: vec![] }
            }
            Prompt::Turn(TurnPrompt::Discard(p)) => Action::Discard {
                cards: p.candidates[..p.count].to_vec(),
            },
            other => panic!("unexpected fixture prompt: {other:?}"),
        };
        session
            .submit(frame.revision, actor, Response::Game(action.clone()))
            .unwrap();
        direct.act(actor, &action).unwrap();
    }
    panic!("fixture did not reach staged casting");
}
