#[path = "../../mtg-replay/tests/common/m04_attachments.rs"]
mod fixture;

use fixture::{AURA, BLUE, BODY, FORT, LAND};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy, match_play};
use mtg_runner::{
    choose_decision,
    matches::{Config, Match},
    session::{Control, Frame, Prompt, Query, Response, Session},
};

fn config() -> Config {
    let deck = serde_json::json!({
        "main": { (LAND): 48, (AURA): 4, (BODY): 4, (FORT): 4 },
        "sideboard": {}
    });
    serde_json::from_value(serde_json::json!({
        "setup": {"decks": [deck, deck], "first_chooser": "One", "seed": 1},
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 100000
    }))
    .unwrap()
}

fn battlefield(view: &View, actor: Player, card: &str) -> Vec<ObjectId> {
    view.state
        .public_objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == actor && o.card == card)
        .map(|o| o.id)
        .collect()
}

fn attached(view: &View, actor: Player, card: &str) -> bool {
    view.state.public_objects.iter().any(|o| {
        o.zone == Zone::Battlefield
            && o.controller == actor
            && o.card == card
            && o.attached_to.is_some()
    })
}

fn reject(
    session: &mut Session<'_>,
    frame: &Frame,
    actor: Player,
    action: Action,
    illegal: Action,
) {
    let before = session.inspect().unwrap();
    for (revision, seat, decision) in [
        (frame.revision - 1, actor, action.clone()),
        (frame.revision, actor.opponent(), action),
        (frame.revision, actor, illegal),
    ] {
        assert!(
            session
                .submit(revision, seat, Response::Game(decision))
                .is_err()
        );
        assert_eq!(session.inspect().unwrap(), before);
    }
}

#[test]
fn session_routes_aura_cast_and_fortify_for_both_seats() {
    let defs = fixture::definitions();
    for caster in [Player::One, Player::Two] {
        let config = config();
        let mut host = Match::development(config.setup.clone(), &defs).unwrap();
        let start = match_play::Action::ChooseStarter { starter: caster };
        host.act(Player::One, &start).unwrap();
        let request = host.game_request().unwrap().unwrap();
        let mut engine = Game::start_seeded(&defs, &request.opening, request.seed).unwrap();
        let mut session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
        session
            .submit(0, Player::One, Response::Match(start))
            .unwrap();
        session.advance().unwrap();
        let mut policy = GeneralistPolicy::new(&defs);

        for _ in 0..1000 {
            let actor = engine
                .decision_actor()
                .expect("match ended before attachments");
            let frame = session.observe(actor).unwrap();
            let view = frame.game.as_ref().unwrap();
            let action = match frame.prompt.as_ref().unwrap() {
                Prompt::Priority(p)
                    if actor == caster
                        && view.stack.is_empty()
                        && view.turn.as_ref().is_some_and(|t| {
                            t.active == actor
                                && matches!(t.step, Step::PrecombatMain | Step::PostcombatMain)
                        }) =>
                {
                    main_action(&mut session, &engine, &frame, p, &mut policy)
                }
                Prompt::Priority(_) => Action::Pass,
                Prompt::Turn(TurnPrompt::Attackers(_)) => {
                    Action::DeclareAttacks { attacks: vec![] }
                }
                _ => {
                    choose_decision(&engine, &mut policy, &mut WorkBudget { remaining: 100000 })
                        .unwrap()
                        .action
                }
            };
            session
                .submit(frame.revision, actor, Response::Game(action.clone()))
                .unwrap();
            engine.act(actor, &action).unwrap();
            for seat in [actor, actor.opponent()] {
                let after = session.observe(seat).unwrap();
                assert_eq!(after.revision, frame.revision + 1);
                assert_eq!(after.game, Some(engine.observe(seat)));
            }
            let after = engine.observe(caster);
            if attached(&after, caster, AURA) && attached(&after, caster, FORT) {
                break;
            }
        }
        let after = engine.observe(caster);
        assert!(
            attached(&after, caster, AURA),
            "missing Aura for {caster:?}"
        );
        assert!(
            attached(&after, caster, FORT),
            "missing Fortification for {caster:?}"
        );
    }
}

fn main_action(
    session: &mut Session<'_>,
    engine: &Game<'_>,
    frame: &Frame,
    p: &PriorityPrompt,
    policy: &mut GeneralistPolicy,
) -> Action {
    let view = frame.game.as_ref().unwrap();
    let actor = p.actor;
    if let Some(land) = p.lands.first() {
        return Action::PlayLand { land: *land };
    }
    if let Some(spell) = p.creature_spells.first() {
        return Action::CastCreature {
            spell: *spell,
            payment: [0; 6],
        };
    }
    if let Some(spell) = p.untargeted_spells.first() {
        return Action::CastSpell {
            spell: *spell,
            payment: [0; 6],
        };
    }
    let choose = |policy: &mut GeneralistPolicy| {
        choose_decision(engine, policy, &mut WorkBudget { remaining: 100000 })
            .unwrap()
            .action
    };
    if !attached(view, actor, AURA)
        && let Some(spell) = p.spells.first()
    {
        let query = Query::TargetedCast(*spell);
        let Prompt::TargetedCast(prompt) =
            session.query(frame.revision, actor, query.clone()).unwrap()
        else {
            panic!("expected cast query");
        };
        assert_eq!(prompt, engine.cast_prompt(actor, *spell).unwrap());
        assert_eq!(
            prompt.targets,
            battlefield(view, actor, BODY)
                .into_iter()
                .map(Target::Object)
                .collect::<Vec<_>>()
        );
        assert!(
            session
                .query(frame.revision, actor.opponent(), query)
                .is_err()
        );
        let action = choose(policy);
        assert!(
            matches!(action, Action::Cast { spell: id, target, payment: BLUE } if id == *spell && prompt.targets.contains(&target))
        );
        reject(
            session,
            frame,
            actor,
            action.clone(),
            Action::Cast {
                spell: *spell,
                target: Target::Player(actor),
                payment: BLUE,
            },
        );
        return action;
    }
    if !attached(view, actor, FORT)
        && let Some(source) = p.fortify_sources.first()
    {
        let query = Query::Fortify(*source);
        let Prompt::Fortify(prompt) = session.query(frame.revision, actor, query.clone()).unwrap()
        else {
            panic!("expected Fortify query");
        };
        assert_eq!(prompt, engine.fortify_prompt(actor, *source).unwrap());
        assert_eq!(prompt.targets, battlefield(view, actor, LAND));
        assert!(
            session
                .query(frame.revision - 1, actor, query.clone())
                .is_err()
        );
        assert!(
            session
                .query(frame.revision, actor.opponent(), query)
                .is_err()
        );
        let action = choose(policy);
        assert!(
            matches!(action, Action::Fortify { source: id, target, payment: BLUE } if id == *source && prompt.targets.contains(&target))
        );
        reject(
            session,
            frame,
            actor,
            action.clone(),
            Action::Fortify {
                source: *source,
                target: *source,
                payment: BLUE,
            },
        );
        return action;
    }
    // Tap only when a relevant action is waiting for mana, avoiding unbounded pool growth.
    let aura_waiting = !attached(view, actor, AURA)
        && !battlefield(view, actor, BODY).is_empty()
        && view.state.own_hand.iter().any(|o| o.card == AURA);
    let fort_waiting = !attached(view, actor, FORT) && !battlefield(view, actor, FORT).is_empty();
    if (aura_waiting || fort_waiting)
        && view.mana[actor.index()] == [0; 6]
        && let Some(source) = p.mana_sources.first()
    {
        return Action::TapLand {
            source: *source,
            mana: Mana::Blue,
        };
    }
    Action::Pass
}
