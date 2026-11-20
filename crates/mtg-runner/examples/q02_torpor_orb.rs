//! Drive the featured match through a development Session. The
//! scripted seat uses only its typed announcements and views.
#[path = "q02_torpor_orb/drake.rs"]
mod drake;
use mtg_cards::turn_scenario_definitions;
use mtg_core::{
    Player::{self, One, Two},
    Zone,
    game::{Action, Game, Mana, ManaCost, ManaUse, ResolutionChoice, ResolutionPrompt},
};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Expected, Flow, Source};
use mtg_runner::{
    choose_decision,
    matches::{self, Config, Match},
    session::{Control, Prompt, Query, Response, Session, Status},
};
use std::{fs::OpenOptions, io::Write};

const ORB: &str = "Torpor Orb";

fn orb_cast(session: &mut Session<'_>, actor: Player) -> Option<Action> {
    let frame = session.observe_for_payment(actor, true).unwrap();
    let Some(Prompt::Priority(priority)) = frame.prompt else {
        return None;
    };
    let spell = frame
        .game?
        .state
        .own_hand
        .iter()
        .find(|o| o.card == ORB && priority.untargeted_spells.contains(&o.id))?
        .id;
    let Prompt::SpellCast(cast) = session
        .query(frame.revision, actor, Query::SpellCast(spell))
        .unwrap()
    else {
        unreachable!();
    };
    assert_eq!(
        cast.cost,
        ManaCost {
            generic: 2,
            ..Default::default()
        }
    );
    let announcement = Action::CastSpell {
        spell,
        payment: [0; 6],
    };
    staged_cast(session, actor, frame.revision, announcement, None, None)
}

fn staged_cast(
    session: &mut Session<'_>,
    actor: Player,
    revision: u64,
    announcement: Action,
    preferred: Option<Mana>,
    reserve: Option<Mana>,
) -> Option<Action> {
    let mut abilities = vec![];
    let before = session.inspect().unwrap();
    loop {
        let Prompt::ManaPayment(preview) = session
            .query(
                revision,
                actor,
                Query::ManaPayment {
                    action: Box::new(announcement.clone()),
                    abilities: abilities.clone(),
                },
            )
            .unwrap()
        else {
            unreachable!();
        };
        if let Some(payment) = preview.cost.mana_payment(preview.available) {
            if let Some(mana) = reserve
                && preview.available[mana.index()] == payment[mana.index()]
                && !preview
                    .mana_sources
                    .iter()
                    .any(|source| source.choices.contains(&mana))
            {
                assert_eq!(session.inspect().unwrap(), before);
                return None;
            }
            let staged = |action| Action::PayWithManaAbilities {
                action: Box::new(action),
                abilities: abilities.clone(),
            };
            let legal = staged(announcement.clone().with_mana_allocation(payment).unwrap());
            for (revision, player, action) in [
                (revision, actor, staged(announcement)),
                (revision - 1, actor, legal.clone()),
                (revision, actor.opponent(), legal.clone()),
            ] {
                assert!(
                    session
                        .submit(revision, player, Response::Game(action))
                        .is_err()
                );
                assert_eq!(session.inspect().unwrap(), before);
            }
            return Some(legal);
        }
        let Some(source) = preview.mana_sources.first() else {
            assert_eq!(session.inspect().unwrap(), before);
            return None;
        };
        abilities.push(ManaUse {
            source: source.source,
            mana: preferred
                .filter(|m| source.choices.contains(m))
                .unwrap_or(source.choices[0]),
        });
    }
}

// At an ordinary Brainstorm prompt, keep the designated script pieces in hand.
fn keep_cards(frame: &mtg_runner::session::Frame, fallback: &mut Action, keep: &[&str]) {
    let Some(Prompt::Resolution(ResolutionPrompt::HandToTop { candidates, .. })) = &frame.prompt
    else {
        return;
    };
    let hand = &frame.game.as_ref().unwrap().state.own_hand;
    let Action::Resolve {
        choice: ResolutionChoice::Order { cards },
    } = fallback
    else {
        panic!("expected an ordered Brainstorm choice");
    };
    for piece in hand.iter().filter(|o| keep.contains(&o.card.as_str())) {
        if let Some(index) = cards.iter().position(|&id| id == piece.id)
            && let Some(replacement) = candidates.iter().find(|id| {
                !cards.contains(id)
                    && !hand
                        .iter()
                        .any(|o| o.id == **id && keep.contains(&o.card.as_str()))
            })
        {
            cards[index] = *replacement;
        }
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let output = args.next().expect("recording output path");
    let mode = args.next();
    let mode = mode.as_ref().map(|mode| mode.to_str().unwrap());
    let ponder_shuffle = mode == Some("ponder-shuffle");
    let mut drake = mode.filter(|_| !ponder_shuffle).map(drake::Script::new);
    let fixture = if ponder_shuffle {
        include_str!("../../../fixtures/matches/featured-izzet-mirror.json")
    } else {
        include_str!("../../../fixtures/matches/featured-izzet-alternate-sideboard.json")
    };
    let mut config: Config = serde_json::from_str(fixture).unwrap();
    if let Some(drake) = &drake {
        drake.configure(&mut config);
    }
    if let Some(seed) = args.next() {
        config.setup.seed = seed.to_str().unwrap().parse().unwrap();
    }
    assert!(args.next().is_none());
    let defs = turn_scenario_definitions();
    let budget = || WorkBudget {
        remaining: config.work_per_decision,
    };
    let mut session =
        Session::development(config.clone(), &defs, [Control::Bot, Control::Human]).unwrap();
    // The public model supplies the unscripted decisions for the human seat
    // and checks that the actual bot seat follows the same bounded policy.
    let mut model = Match::development(config.setup.clone(), &defs).unwrap();
    let mut witness = None;
    let mut shuffle_witness = None;
    while model.summary().winner.is_none() {
        if let Status::Decision { actor, control } = session.status() {
            let frame = session.observe(actor).unwrap();
            let Some(Prompt::Match(prompt)) = frame.prompt else {
                panic!("expected between-game prompt");
            };
            assert_eq!(model.observe(actor), frame.match_view);
            let action = config.plans[actor.index()]
                .choose(&frame.match_view, &prompt, &mut budget())
                .unwrap();
            if control == Control::Human {
                session
                    .submit(frame.revision, actor, Response::Match(action.clone()))
                    .unwrap();
            } else {
                session.advance().unwrap();
            }
            model.act(actor, &action).unwrap();
            continue;
        }

        let request = model.game_request().unwrap().unwrap();
        let mut game = Game::start_seeded(&defs, &request.opening, request.seed).unwrap();
        session.advance().unwrap();
        let mut policy = GeneralistPolicy::new(&defs);
        let mut decisions = vec![];
        while let Some(actor) = game.decision_actor() {
            let frame = session.observe(actor).unwrap();
            let other = session.observe(actor.opponent()).unwrap();
            assert_eq!(frame.game, Some(game.observe(actor)));
            assert_eq!(other.game, Some(game.observe(actor.opponent())));
            assert!(frame.prompt.is_some() && other.prompt.is_none());
            let mut decision = choose_decision(&game, &mut policy, &mut budget()).unwrap();
            let accept_shuffle = ponder_shuffle
                && actor == Two
                && shuffle_witness.is_none()
                && matches!(
                    frame.prompt,
                    Some(Prompt::Resolution(ResolutionPrompt::Shuffle { .. }))
                );
            let random_before = game.recorded_random_outcomes().len();
            if accept_shuffle {
                decision.action = Action::Resolve {
                    choice: ResolutionChoice::Shuffle { shuffle: true },
                };
            }
            if !ponder_shuffle && request.number > 1 && actor == Two {
                if let Some(drake) = &mut drake {
                    drake.retain(&frame, &mut decision.action);
                    if let Some(action) =
                        drake.action(&mut session, &frame, request.number, decisions.len())
                    {
                        decision.action = action;
                    }
                } else if witness.is_none() {
                    keep_cards(&frame, &mut decision.action, &[ORB]);
                }
                if witness.is_none()
                    && drake.as_ref().is_none_or(drake::Script::uses_orb)
                    && let Some(action) = orb_cast(&mut session, actor)
                {
                    assert_eq!(frame.match_view.registered_main.get(ORB), None);
                    assert_eq!(frame.match_view.registered_sideboard.get(ORB), Some(&1));
                    assert_eq!(frame.match_view.own_main.get(ORB), Some(&1));
                    witness = Some((request.number, decisions.len()));
                    decision.action = action;
                }
            }
            if actor == Two {
                session
                    .submit(
                        frame.revision,
                        actor,
                        Response::Game(decision.action.clone()),
                    )
                    .unwrap();
            } else {
                session.advance().unwrap();
            }
            game.act(actor, &decision.action).unwrap();
            if accept_shuffle {
                let consumed = game.recorded_random_outcomes().len() - random_before;
                assert!(consumed > 0);
                shuffle_witness = Some((request.number, decisions.len(), consumed));
            }
            decisions.push(decision);
        }
        for actor in [One, Two] {
            assert_eq!(
                session.observe(actor).unwrap().game,
                Some(game.observe(actor))
            );
        }
        let final_view = game.observe(One);
        let end = decisions.len();
        let case = Case {
            schema: 5,
            flow: Flow::Opening,
            name: format!("q02-model-game-{}", request.number),
            source: Source {
                engine: "project-original".into(),
                revision: "Q02".into(),
                file: file!().into(),
                method: "bounded actor-view policy with scripted Orb cast".into(),
                license: "project".into(),
            },
            setup: None,
            opening: Some(mtg_core::game::OpeningSetup {
                random_outcomes: game.recorded_random_outcomes().to_vec(),
                ..request.opening
            }),
            random_outcomes: vec![],
            decisions,
            assertions: vec![Expected {
                checkpoint: end,
                life: final_view.state.life,
                stack_size: final_view.stack.len(),
                progress: final_view.progress,
                step: final_view.turn.map(|t| t.step),
                creatures: Some(final_view.creatures),
                hand_sizes: Some(final_view.state.hand_sizes),
                library_sizes: Some(final_view.state.library_sizes),
            }],
        };
        model
            .accept_game(&rules::execute(&case, &defs).unwrap())
            .unwrap();
        session.advance().unwrap();
    }
    assert!(matches!(session.advance().unwrap(), Status::Finished(_)));
    let recording = session.into_recording().unwrap();
    assert_eq!(recording.result, model.summary());
    if let Some(drake) = &drake {
        drake.verify(&recording);
    }
    if ponder_shuffle {
        let (game, decision, consumed) = shuffle_witness.expect("no accepted Ponder shuffle");
        println!(
            "Ponder: game {game}, seat Two, shuffle decision {decision}, random outcomes {consumed}"
        );
    } else if drake.as_ref().is_none_or(drake::Script::uses_orb) {
        verify_orb(&recording, witness.expect("no post-board Torpor Orb cast"));
    }
    matches::verify(&recording, &defs).unwrap();
    println!("Finished: {:?}", recording.result);
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .unwrap()
        .write_all(&serde_json::to_vec(&recording).unwrap())
        .unwrap();
}

fn verify_orb(recording: &matches::MatchRecording, (number, index): (u32, usize)) {
    let game = recording
        .events
        .iter()
        .filter_map(|event| match event {
            matches::Event::Game(game) => Some(game),
            _ => None,
        })
        .nth(number as usize - 1)
        .unwrap();
    assert!(matches!(
        game.case.decisions[index].action,
        Action::PayWithManaAbilities { .. }
    ));
    let entered = game
        .checkpoints
        .iter()
        .enumerate()
        .skip(index + 1)
        .find_map(|(i, checkpoint)| {
            let find = |p: Player| {
                checkpoint.observations[p.index()]
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == ORB && o.zone == Zone::Battlefield && o.owner == Two)
            };
            assert_eq!(find(One), find(Two));
            find(Two).map(|object| (i, object.id))
        })
        .expect("the scripted Orb did not resolve");
    println!(
        "Torpor Orb: game {number}, seat Two, cast decision {index}, battlefield checkpoint {entered:?}"
    );
}
