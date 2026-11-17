//! Seeded, admitted, authored Siege decks. No card/original qualification.
//! The human script deliberately aims legal damage at its own actual Siege;
//! opponent decisions remain the ordinary bounded bot. No checkpoint injection.
#![allow(dead_code)]
#[path = "m03b.rs"]
mod mechanics;
use mtg_core::{Player, game::*};
use mtg_policy::{
    WorkBudget,
    controlled::{Choice, ControlledPolicy, Prompt as BotPrompt},
};
use mtg_runner::{
    matches::{self, Config, MatchRecording},
    session::{Control, Frame, Prompt, Query, Response, Session, Status},
};
use std::sync::OnceLock;

pub fn definitions() -> Definitions {
    let mut defs = mechanics::definitions();
    // The included U02 FIFO recovery test opens an ordinary Island replay after
    // reaping its blocked child. Keep that genuine baseline definition available
    // in this test catalogue; it is not added to the authored Siege deck.
    defs.insert("Island".into(), Definition::BasicLand { mana: Mana::Blue });
    for i in 0..6 {
        defs.insert(format!("M03B Siege {i}"), defs["siege"].clone());
        defs.insert(format!("M03B Bolt {i}"), defs["bolt"].clone());
    }
    defs
}
fn config(human: Player, seed: u64) -> Config {
    let mut main = serde_json::json!({"Mountain":8, "tax":4});
    for i in 0..6 {
        main[format!("M03B Siege {i}")] = serde_json::json!(4);
        main[format!("M03B Bolt {i}")] = serde_json::json!(4);
    }
    let mut decks = vec![serde_json::json!({"main":{"Mountain":60},"sideboard":{}}); 2];
    decks[human.index()] = serde_json::json!({"main":main,"sideboard":{}});
    serde_json::from_value(
        serde_json::json!({"setup":{"decks":decks,"first_chooser":"One","seed":seed},
        "plans":[{"play_first":true,"rules":[]},{"play_first":true,"rules":[]}],
        "max_games":4,"max_decisions":20000,"work_per_decision":100000}),
    )
    .unwrap()
}
fn payment(cost: &ManaCost, available: [u16; 6]) -> [u16; 6] {
    cost.mana_payment(available)
        .expect("engine advertised payable cast")
}
fn human_action(
    session: &Session<'_>,
    frame: &Frame,
    policy: &mut ControlledPolicy,
    resolved: &mut usize,
) -> Response {
    let actor = frame.match_view.actor;
    let prompt = frame.prompt.as_ref().unwrap();
    let Some(view) = frame.game.as_ref() else {
        return Response::Match(match prompt {
            Prompt::Match(mtg_policy::match_play::Prompt::ChooseStarter { .. }) => {
                mtg_policy::match_play::Action::ChooseStarter { starter: actor }
            }
            Prompt::Match(mtg_policy::match_play::Prompt::Sideboard { .. }) => {
                mtg_policy::match_play::Action::Sideboard {
                    main: frame.match_view.own_main.clone(),
                }
            }
            _ => panic!("unexpected between-game prompt"),
        });
    };
    let query = |q| session.query(frame.revision, actor, q).unwrap();
    if let Prompt::Priority(p) = prompt {
        // Resolve stack items before more setup. Real ETB/name/defeat choices
        // always return to the Session root instead of being simulated here.
        if !view.stack.is_empty() {
            return Response::Game(Action::Pass);
        }
        if let Some(land) = p.lands.first() {
            return Response::Game(Action::PlayLand { land: *land });
        }
        let name = |id| {
            view.state
                .own_hand
                .iter()
                .find(|o| o.id == id)
                .unwrap()
                .card
                .as_str()
        };
        for spell in &p.untargeted_spells {
            if name(*spell) == "tax"
                && !view
                    .named_card_restrictions
                    .iter()
                    .any(|r| r.name == "back")
            {
                let Prompt::SpellCast(c) = query(Query::SpellCast(*spell)) else {
                    panic!("spell prompt")
                };
                return Response::Game(Action::CastSpell {
                    spell: *spell,
                    payment: payment(&c.cost, c.available),
                });
            }
        }
        for spell in &p.untargeted_spells {
            if name(*spell).starts_with("M03B Siege ") {
                let Prompt::SpellCast(c) = query(Query::SpellCast(*spell)) else {
                    panic!("Siege spell prompt")
                };
                return Response::Game(Action::CastSpell {
                    spell: *spell,
                    payment: payment(&c.cost, c.available),
                });
            }
        }
        for spell in &p.spells {
            if !name(*spell).starts_with("M03B Bolt ") {
                continue;
            }
            let Prompt::TargetedCast(c) = query(Query::TargetedCast(*spell)) else {
                panic!("damage prompt")
            };
            let target = view
                .battles
                .iter()
                .find(|battle| {
                    battle.siege
                        && battle.defense > 0
                        && view
                            .state
                            .public_objects
                            .iter()
                            .any(|o| o.id == battle.object && o.controller == actor)
                })
                .map(|battle| Target::Object(battle.object));
            if let Some(target) =
                target.or_else(|| (*resolved >= 2).then_some(Target::Player(actor.opponent())))
            {
                assert!(
                    c.targets.contains(&target),
                    "use only real engine cast candidates"
                );
                return Response::Game(Action::Cast {
                    spell: *spell,
                    target,
                    payment: payment(&c.cost, c.available),
                });
            }
        }
        return Response::Game(Action::Pass);
    }
    if matches!(
        prompt,
        Prompt::Resolution(ResolutionPrompt::NameCard { .. })
    ) {
        return Response::Game(Action::Resolve {
            choice: ResolutionChoice::NameCard {
                name: "back".into(),
            },
        });
    }
    if let Prompt::SiegeCast(_) = prompt
        && *resolved == 0
    {
        *resolved += 1;
        return Response::Game(Action::ResolveSiege {
            cast: false,
            payment: [0; 6],
        });
    }
    let borrowed = match prompt {
        Prompt::Opening(p) => BotPrompt::Opening(p),
        Prompt::SiegeCast(p) => BotPrompt::SiegeCast(p),
        Prompt::Resolution(p) => BotPrompt::Resolution(p),
        Prompt::Triggers(p) => BotPrompt::Triggers(p),
        Prompt::TriggerTarget(p) => BotPrompt::TriggerTarget(p),
        Prompt::Turn(p) => BotPrompt::Turn(p),
        Prompt::Legend(p) => BotPrompt::Legend(p),
        Prompt::Replacement(p) => BotPrompt::Replacement(p),
        _ => panic!("unsupported authored root {prompt:?}"),
    };
    let Choice::Action(action) = policy
        .choose(view, borrowed, &mut WorkBudget { remaining: 100000 })
        .unwrap()
    else {
        panic!("root must choose an action")
    };
    if matches!(action, Action::ResolveSiege { .. }) {
        *resolved += 1;
    }
    Response::Game(action)
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    pub cast: usize,
    pub paid_cast: usize,
    pub decline: usize,
    pub mana: usize,
    pub taxed: usize,
}
pub fn coverage(record: &MatchRecording, human: Player) -> Coverage {
    let mut count = Coverage::default();
    for event in &record.events {
        let matches::Event::Game(game) = event else {
            continue;
        };
        for (i, d) in game.case.decisions.iter().enumerate() {
            if d.actor != human {
                continue;
            }
            if let Some(p) = &game.checkpoints[i].siege_cast_prompt {
                assert_eq!(p.actor, human);
                assert!(game.checkpoints[i].priority_prompt.is_none());
                assert_eq!(
                    game.checkpoints[i].observations[0].siege_cast,
                    game.checkpoints[i].observations[1].siege_cast
                );
                count.taxed += usize::from(p.cost.generic > 0);
                match d.action {
                    Action::ResolveSiege { cast: true, .. } => {
                        count.cast += 1;
                        count.paid_cast += usize::from(!p.cost.is_zero());
                    }
                    Action::ResolveSiege { cast: false, .. } => count.decline += 1,
                    Action::Resolve {
                        choice: ResolutionChoice::TapMana { .. },
                    } => count.mana += 1,
                    _ => panic!("unrelated action inside Siege choice"),
                }
            }
        }
    }
    count
}
pub fn reference(human: Player) -> &'static MatchRecording {
    static ONE: OnceLock<MatchRecording> = OnceLock::new();
    static TWO: OnceLock<MatchRecording> = OnceLock::new();
    let slot = if human == Player::One { &ONE } else { &TWO };
    slot.get_or_init(|| {
        let defs = definitions();
        // Bounded deterministic search; failure is a failed assertion, never
        // vacuous success or invented native provenance. Actual seed is exported.
        for seed in 1..=32 {
            let mut controls = [Control::Bot; 2];
            controls[human.index()] = Control::Human;
            let mut session = Session::development(config(human, seed), &defs, controls).unwrap();
            let mut policy = ControlledPolicy::new(&defs);
            let mut resolved = 0;
            for _ in 0..100000 {
                match session.status() {
                    Status::Finished(_) => break,
                    Status::Decision {
                        actor,
                        control: Control::Human,
                    } => {
                        let frame = session.observe(actor).unwrap();
                        let response = human_action(&session, &frame, &mut policy, &mut resolved);
                        session.submit(frame.revision, actor, response).unwrap();
                    }
                    _ => {
                        session.advance().unwrap();
                    }
                }
            }
            let record = session
                .into_recording()
                .expect("bounded authored match must finish");
            matches::verify(&record, &defs).unwrap();
            let count = coverage(&record, human);
            eprintln!("M03B human {human:?} seed {seed}: {count:?}");
            if count.cast > 0
                && count.paid_cast > 0
                && count.decline > 0
                && count.mana > 0
                && count.taxed > 0
            {
                return record;
            }
        }
        panic!("32 seeds did not exercise taxed Siege cast/decline/mana for {human:?}");
    })
}
pub fn responses(record: &MatchRecording, human: Player) -> Vec<Response> {
    let mut result = vec![];
    for event in &record.events {
        match event {
            matches::Event::Decision { actor, action } if *actor == human => {
                result.push(Response::Match(action.clone()))
            }
            matches::Event::Game(game) => result.extend(
                game.case
                    .decisions
                    .iter()
                    .filter(|d| d.actor == human)
                    .map(|d| Response::Game(d.action.clone())),
            ),
            _ => (),
        }
    }
    result
}
pub fn invalid_responses(prompt: &SiegeCastPrompt) -> Vec<Response> {
    let mut invalid = vec![
        Response::Game(Action::Pass),
        Response::Game(Action::ResolveSiege {
            cast: false,
            payment: [1; 6],
        }),
        Response::Game(Action::ResolveSiege {
            cast: true,
            payment: [u16::MAX; 6],
        }),
        Response::Game(Action::Resolve {
            choice: ResolutionChoice::TapMana {
                source: prompt.card,
                mana: Mana::Red,
            },
        }),
        Response::Match(mtg_policy::match_play::Action::ChooseStarter {
            starter: prompt.actor,
        }),
    ];
    if !prompt.cost.is_zero() {
        invalid.push(Response::Game(Action::ResolveSiege {
            cast: true,
            payment: [0; 6],
        }));
    }
    invalid
}
pub fn session_record(human: Player, perturb: bool) -> MatchRecording {
    let defs = definitions();
    let reference = reference(human);
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut session = Session::development(reference.config.clone(), &defs, controls).unwrap();
    let mut seen = 0;
    for response in responses(reference, human) {
        for _ in 0..20000 {
            if matches!(session.status(), Status::Decision { actor, control: Control::Human } if actor == human)
            {
                break;
            }
            session.advance().unwrap();
        }
        let frame = session.observe(human).unwrap();
        if let Some(Prompt::SiegeCast(p)) = &frame.prompt {
            seen += 1;
            let before = session.inspect().unwrap();
            assert!(before[human.opponent().index()].prompt.is_none());
            for view in &before {
                assert!(view.game.as_ref().unwrap().siege_cast.is_some());
            }
            assert_eq!(
                session
                    .query(frame.revision, human, Query::SiegeCast)
                    .unwrap(),
                Prompt::SiegeCast(p.clone())
            );
            if perturb {
                for invalid in invalid_responses(p) {
                    assert!(session.submit(frame.revision, human, invalid).is_err());
                    assert_eq!(session.inspect().unwrap(), before);
                }
                assert!(
                    session
                        .submit(frame.revision - 1, human, response.clone())
                        .is_err()
                );
                assert!(
                    session
                        .submit(frame.revision, human.opponent(), response.clone())
                        .is_err()
                );
                assert!(
                    session
                        .query(frame.revision - 1, human, Query::SiegeCast)
                        .is_err()
                );
                assert!(
                    session
                        .query(frame.revision, human.opponent(), Query::SiegeCast)
                        .is_err()
                );
                session.advance().unwrap();
                assert_eq!(session.inspect().unwrap(), before);
            }
        }
        session.submit(frame.revision, human, response).unwrap();
    }
    for _ in 0..20000 {
        if matches!(session.status(), Status::Finished(_)) {
            break;
        }
        session.advance().unwrap();
    }
    assert!(seen > 0);
    let record = session.into_recording().expect("complete replayed Session");
    matches::verify(&record, &defs).unwrap();
    record
}
