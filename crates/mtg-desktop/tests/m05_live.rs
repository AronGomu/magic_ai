//! Run the production desktop command loop and transport with an authored catalogue.
extern crate mtg_cards as production_cards;
extern crate self as mtg_cards;
pub use production_cards::*;

#[allow(dead_code)]
#[path = "../src/live.rs"]
mod live;
#[allow(dead_code)]
#[path = "../src/replay.rs"]
mod replay;
#[allow(dead_code)]
#[path = "../src/selection.rs"]
mod selection;
#[allow(dead_code)]
#[path = "../src/worker_process.rs"]
mod worker_process;

use live::{Command, State, Update, Worker};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_runner::{
    matches,
    session::{Control, Frame, Prompt, Query, Response, Status},
};
use std::{
    thread,
    time::{Duration, Instant},
};

pub fn turn_scenario_definitions() -> Definitions {
    let mut defs = Definitions::from([
        // The included worker supervisor checks also replay an Island-only game.
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        ("Meadow".into(), Definition::BasicLand { mana: Mana::Green }),
        (
            "Survey Sprout".into(),
            Definition::Creature {
                cost: ManaCost {
                    required: [0, 0, 0, 0, 1, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 20,
                    toughness: 20,
                },
                additional_types: Default::default(),
                abilities: Default::default(),
                keywords: [Keyword::Trample].into(),
            },
        ),
        (
            "Chart Lens".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::MayReplaceDraw {
                    player: DrawPlayer::You,
                    replacement: DrawReplacement::ExileTop,
                }]
                .into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        (
            "Survey Shell".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::MayEnterAsCopy {
                    template_type: CardType::Enchantment,
                }]
                .into(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
            },
        ),
        (
            "Iron Ram".into(),
            Definition::Creature {
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 20,
                    toughness: 20,
                },
                additional_types: Default::default(),
                abilities: Default::default(),
                keywords: [Keyword::Trample].into(),
            },
        ),
    ]);
    defs.mark_opening_battlefield("Chart Lens").unwrap();
    defs
}

fn wait(worker: &Worker, predicate: impl Fn(&Update) -> bool) -> Update {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let update = worker.snapshot();
        assert_ne!(update.state, State::Failed, "{update:?}");
        if predicate(&update) {
            return update;
        }
        assert!(Instant::now() < deadline, "{update:?}");
        thread::sleep(Duration::from_millis(2));
    }
}

fn command(worker: &Worker, command: Command) -> Update {
    let id = worker.send(command).unwrap();
    wait(worker, |u| u.acknowledged >= id)
}

fn play_to(
    reference: &matches::MatchRecording,
    human: Player,
    stop_at: impl Fn(&Action) -> bool,
) -> (Worker, Frame) {
    let mut prefix = vec![];
    for event in &reference.events {
        match event {
            matches::Event::Decision { actor, action } if *actor == human => {
                prefix.push(Response::Match(action.clone()))
            }
            matches::Event::Game(game) => prefix.extend(
                game.case
                    .decisions
                    .iter()
                    .filter(|d| d.actor == human)
                    .map(|d| Response::Game(d.action.clone())),
            ),
            _ => (),
        }
    }
    let stop = prefix
        .iter()
        .position(|response| matches!(response, Response::Game(action) if stop_at(action)))
        .expect("fixture reaches the requested human choice");
    let worker = Worker::development(reference.config.clone(), human, || {});
    let mut previous = None;
    for response in &prefix[..stop] {
        let frame = wait(&worker, |u| {
            u.frame.as_ref().is_some_and(|f| {
                Some(f.revision) != previous
                    && f.status
                        == (Status::Decision {
                            actor: human,
                            control: Control::Human,
                        })
            })
        })
        .frame
        .unwrap();
        previous = Some(frame.revision);
        let update = command(
            &worker,
            Command::Submit {
                revision: frame.revision,
                response: response.clone(),
            },
        );
        assert!(update.error.is_none(), "{update:?}");
    }
    let frame = wait(&worker, |u| {
        u.frame.as_ref().is_some_and(|f| {
            Some(f.revision) != previous
                && f.status
                    == (Status::Decision {
                        actor: human,
                        control: Control::Human,
                    })
        })
    })
    .frame
    .unwrap();
    (worker, frame)
}

#[test]
fn desktop_worker_accepts_and_declines_real_optional_draws_with_private_frames() {
    let human = Player::One;
    let config = serde_json::from_value(serde_json::json!({
        "setup": {
            "decks": [
                {"main": {"Meadow": 52, "Chart Lens":4, "Iron Ram": 4}, "sideboard": {}},
                {"main": {"Meadow": 56, "Iron Ram": 4}, "sideboard": {}}
            ],
            "first_chooser": human, "seed": 1
        },
        "plans": [{"play_first": true,"rules":[]},{"play_first":true,"rules":[]}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 100000
    }))
    .unwrap();
    let defs = turn_scenario_definitions();
    let reference = matches::play_development(config, &defs).unwrap();
    for accept in [true, false] {
        let (worker, frame) = play_to(&reference, human, |action| {
            matches!(action, Action::ConfirmReplacement { accept: false, .. })
        });
        let Some(Prompt::Replacement(prompt)) = &frame.prompt else {
            unreachable!()
        };
        assert_eq!(prompt.event, ReplacementEvent::Draw { draw: human });
        let effect = prompt.effects[0].id;
        let revision = frame.revision;
        let inspection = command(&worker, Command::Inspect(true)).inspection.unwrap();
        assert!(inspection.prompt.is_none());
        assert_eq!(inspection.game.unwrap().state.actor, human.opponent());
        for (revision, effect) in [
            (revision - 1, effect),
            (
                revision,
                ReplacementId {
                    source: ObjectId(u64::MAX),
                    ..effect
                },
            ),
        ] {
            let rejected = command(
                &worker,
                Command::Submit {
                    revision,
                    response: Response::Game(Action::ConfirmReplacement { effect, accept }),
                },
            );
            assert!(rejected.error.is_some());
            assert_eq!(rejected.frame.as_ref(), Some(&frame));
        }
        let update = command(
            &worker,
            Command::Submit {
                revision,
                response: Response::Game(Action::ConfirmReplacement { effect, accept }),
            },
        );
        assert!(update.error.is_none(), "{update:?}");
        let next = update.frame.unwrap();
        let before = frame.game.unwrap();
        let after = next.game.unwrap();
        assert_eq!(next.revision, revision + 1);
        assert_eq!(
            after.state.library_sizes[0] + 1,
            before.state.library_sizes[0]
        );
        assert_eq!(
            after.state.hand_sizes[0],
            before.state.hand_sizes[0] + usize::from(!accept)
        );
        assert_eq!(
            after
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Exile)
                .count(),
            usize::from(accept)
        );
        worker.cancel();
        worker.join().unwrap();
    }
}

#[test]
fn desktop_worker_accepts_a_public_entry_copy_template() {
    let human = Player::One;
    let config = serde_json::from_value(serde_json::json!({
        "setup": {
            "decks": [
                {"main": {"Meadow": 48, "Chart Lens":4, "Survey Shell": 4, "Iron Ram": 4}, "sideboard": {}},
                {"main": {"Meadow": 56, "Iron Ram": 4}, "sideboard": {}}
            ],
            "first_chooser": human, "seed": 1
        },
        "plans": [{"play_first": true,"rules":[]},{"play_first":true,"rules":[]}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 100000
    }))
    .unwrap();
    let reference = matches::play_development(config, &turn_scenario_definitions()).unwrap();
    let (worker, frame) = play_to(&reference, human, |action| {
        matches!(action, Action::ChooseEntryCopy { template: None })
    });
    let Some(Prompt::Replacement(prompt)) = &frame.prompt else {
        panic!("expected a replacement prompt")
    };
    let ReplacementEvent::EntryCopy {
        entry_copy,
        entry_object,
        ..
    } = &prompt.event
    else {
        panic!("expected an entry-copy prompt")
    };
    let original = entry_object.unwrap();
    let template = entry_copy[0];
    let inspection = command(&worker, Command::Inspect(true)).inspection.unwrap();
    assert!(inspection.prompt.is_none());
    assert_eq!(inspection.game.unwrap().state.actor, human.opponent());

    for (revision, template) in [(frame.revision - 1, template), (frame.revision, original)] {
        let rejected = command(
            &worker,
            Command::Submit {
                revision,
                response: Response::Game(Action::ChooseEntryCopy {
                    template: Some(template),
                }),
            },
        );
        assert!(rejected.error.is_some());
        assert_eq!(rejected.frame.as_ref(), Some(&frame));
    }

    let accepted = command(
        &worker,
        Command::Submit {
            revision: frame.revision,
            response: Response::Game(Action::ChooseEntryCopy {
                template: Some(template),
            }),
        },
    );
    assert!(accepted.error.is_none(), "{accepted:?}");
    let state = accepted.frame.unwrap().game.unwrap().state;
    assert!(state.public_objects.iter().any(|o| {
        o.card == "Chart Lens"
            && o.uncopied_face.as_deref() == Some("Survey Shell")
            && o.id != original
            && o.zone == Zone::Battlefield
            && o.owner == human
    }));
    worker.cancel();
    worker.join().unwrap();
}

#[test]
fn staged_cast_commands_keep_drafts_private_and_commit_once() {
    let human = Player::One;
    let deck = serde_json::json!({"main": {"Meadow": 56, "Survey Sprout": 4}, "sideboard": {}});
    let config = serde_json::from_value(serde_json::json!({
        "setup": {"decks": [deck, deck], "first_chooser": human, "seed": 1},
        "plans": [{"play_first": true, "rules": []}, {"play_first": true, "rules": []}],
        "max_games": 4, "max_decisions": 2000, "work_per_decision": 10000
    }))
    .unwrap();
    let reference = matches::play_development(config, &turn_scenario_definitions()).unwrap();
    let (worker, before) = play_to(
        &reference,
        human,
        |action| matches!(action, Action::PayWithManaAbilities { action, .. } if matches!(**action, Action::CastCreature { .. })),
    );
    let Some(Prompt::Priority(priority)) = &before.prompt else {
        panic!("priority")
    };
    let spell = priority.creature_spells[0];
    let announce = Action::CastCreature {
        spell,
        payment: [0; 6],
    };
    let revision = before.revision;
    let opponent = command(&worker, Command::Inspect(true)).inspection.unwrap();
    assert!(opponent.prompt.is_none());
    assert!(
        !opponent
            .game
            .as_ref()
            .unwrap()
            .state
            .own_hand
            .iter()
            .any(|o| o.id == spell)
    );
    let typed = command(
        &worker,
        Command::Query {
            revision,
            query: Query::CreatureCast(spell),
        },
    );
    let Some(Prompt::CreatureCast(typed)) = typed.query else {
        panic!("cast announcement")
    };
    assert_eq!(typed.available, [0; 6]);

    let query = |revision, abilities| Command::Query {
        revision,
        query: Query::ManaPayment {
            action: Box::new(announce.clone()),
            abilities,
        },
    };
    let empty = command(&worker, query(revision, vec![]));
    let Some(Prompt::ManaPayment(prompt)) = empty.query else {
        panic!("payment projection")
    };
    let source = prompt.mana_sources[0].source;
    let ability = ManaUse {
        source,
        mana: Mana::Green,
    };
    let drafted = command(&worker, query(revision, vec![ability]));
    let Some(Prompt::ManaPayment(prompt)) = &drafted.query else {
        panic!("funded projection")
    };
    assert_eq!(prompt.available, [0, 0, 0, 0, 1, 0]);
    assert_eq!(drafted.payment_draft.as_ref().unwrap().abilities, [ability]);
    for rejected in [
        command(&worker, query(revision - 1, vec![])),
        command(&worker, query(revision, vec![ability, ability])),
    ] {
        assert!(rejected.error.is_some());
        assert_eq!(rejected.frame.as_ref(), Some(&before));
        assert_eq!(rejected.query, drafted.query);
        assert_eq!(rejected.payment_draft, drafted.payment_draft);
        assert_eq!(rejected.inspection.as_ref(), Some(&opponent));
    }
    let abandoned = command(&worker, Command::Back);
    assert_eq!(abandoned.frame.as_ref(), Some(&before));
    assert_eq!(abandoned.inspection.as_ref(), Some(&opponent));
    assert!(abandoned.query.is_none() && abandoned.payment_draft.is_none());

    let submit = |revision, payment| Command::Submit {
        revision,
        response: Response::Game(Action::PayWithManaAbilities {
            action: Box::new(announce.clone().with_mana_allocation(payment).unwrap()),
            abilities: vec![ability],
        }),
    };
    let redraft = command(&worker, query(revision, vec![ability]));
    assert_eq!(redraft.query, drafted.query);
    for bad in [
        submit(revision - 1, prompt.available),
        submit(revision, [0, 1, 0, 0, 0, 0]),
    ] {
        let rejected = command(&worker, bad);
        assert!(rejected.error.is_some());
        assert_eq!(rejected.frame.as_ref(), Some(&before));
        assert_eq!(rejected.payment_draft, drafted.payment_draft);
        assert_eq!(rejected.inspection.as_ref(), Some(&opponent));
    }
    let accepted = command(&worker, submit(revision, prompt.available));
    assert!(accepted.error.is_none(), "{accepted:?}");
    assert!(accepted.query.is_none() && accepted.payment_draft.is_none());
    let after = accepted.frame.unwrap();
    assert_eq!(after.revision, revision + 1);
    let view = after.game.unwrap();
    assert_eq!(view.mana[human.index()], [0; 6]);
    assert_eq!(view.stack.len(), 1);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == source && o.tapped)
    );
    worker.cancel();
    worker.join().unwrap();
}
