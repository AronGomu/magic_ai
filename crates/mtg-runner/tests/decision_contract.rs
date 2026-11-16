//! P03: the opening choice is the same engine decision at every host boundary.
use mtg_cards::turn_scenario_definitions;
use mtg_core::{
    ObjectId, Player,
    game::{Action, Game},
};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy, match_play};
use mtg_runner::{
    choose_decision, matches,
    session::{Control, Prompt, Query, Response, Session},
};

#[test]
fn opening_choice_and_rejected_inputs_preserve_the_shared_contract() {
    let config: matches::Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let defs = turn_scenario_definitions();
    let mut host = matches::Match::development(config.setup.clone(), &defs).unwrap();
    let starter = match_play::Action::ChooseStarter {
        starter: Player::One,
    };
    host.act(Player::One, &starter).unwrap();
    let request = host.game_request().unwrap().unwrap();
    let mut engine = Game::start_seeded(&defs, &request.opening, request.seed).unwrap();
    let mut human = Session::development(config.clone(), &defs, [Control::Human; 2]).unwrap();
    let mut bot = Session::development(config, &defs, [Control::Bot; 2]).unwrap();
    human
        .submit(0, Player::One, Response::Match(starter))
        .unwrap();
    bot.advance().unwrap();
    human.advance().unwrap();
    bot.advance().unwrap();

    let actor = engine.decision_actor().unwrap();
    let before = human.inspect().unwrap();
    let revision = before[actor.index()].revision;
    assert_eq!(before[actor.index()].game, Some(engine.observe(actor)));
    assert_eq!(
        before[actor.index()].prompt,
        Some(Prompt::Opening(
            engine.opening_prompt(actor).unwrap().unwrap()
        ))
    );
    assert!(before[actor.opponent().index()].prompt.is_none());
    let state = engine.snapshot().clone();
    let tape = engine.recorded_random_outcomes().to_vec();
    let decision = choose_decision(
        &engine,
        &mut ControlledPolicy::new(&defs),
        &mut WorkBudget { remaining: 10000 },
    )
    .unwrap();
    assert!(matches!(decision.action, Action::Mulligan { .. }));
    assert_eq!(engine.snapshot(), &state);
    assert_eq!(engine.recorded_random_outcomes(), tape);

    // Illegal engine input, wrong actor/kind, stale revision and invalid queries.
    for (rev, who, response) in [
        (
            revision,
            actor,
            Response::Game(Action::Bottom { cards: vec![] }),
        ),
        (
            revision,
            actor.opponent(),
            Response::Game(decision.action.clone()),
        ),
        (
            revision,
            actor,
            Response::Match(match_play::Action::ChooseStarter { starter: actor }),
        ),
        (revision - 1, actor, Response::Game(decision.action.clone())),
    ] {
        assert!(human.submit(rev, who, response).is_err());
        assert_eq!(human.inspect().unwrap(), before);
        assert!(human.recording().is_none());
    }
    for rev in [revision, revision - 1] {
        assert!(human.query(rev, actor, Query::Mana(ObjectId(0))).is_err());
        assert_eq!(human.inspect().unwrap(), before);
    }
    assert!(
        engine
            .act(actor, &Action::Bottom { cards: vec![] })
            .is_err()
    );
    assert_eq!(engine.snapshot(), &state);
    assert_eq!(engine.recorded_random_outcomes(), tape);
    human.advance().unwrap(); // Waiting at a human decision is read-only too.
    assert_eq!(human.inspect().unwrap(), before);

    human
        .submit(revision, actor, Response::Game(decision.action.clone()))
        .unwrap();
    engine.act(actor, &decision.action).unwrap();
    bot.advance().unwrap();
    let after = human.inspect().unwrap();
    assert!(
        human
            .submit(revision, actor, Response::Game(decision.action))
            .unwrap_err()
            .contains("stale")
    );
    assert_eq!(human.inspect().unwrap(), after);
    for seat in [Player::One, Player::Two] {
        let human_frame = human.observe(seat).unwrap();
        let bot_frame = bot.observe(seat).unwrap();
        assert_eq!(human_frame.revision, revision + 1);
        assert_eq!(human_frame.revision, bot_frame.revision);
        assert_eq!(human_frame.game, Some(engine.observe(seat)));
        assert_eq!(human_frame.game, bot_frame.game);
        assert_eq!(human_frame.prompt, bot_frame.prompt);
        assert_eq!(human_frame.match_view, bot_frame.match_view);
    }
}
