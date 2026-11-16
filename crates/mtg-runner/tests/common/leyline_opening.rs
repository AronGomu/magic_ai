//! Opening actions follow real mulligans; seven-card decks remove shuffle-order dependence.
use Player::{One as A, Two as B};
use mtg_core::{Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};
const LEYLINE: &str = "Leyline of the Void";
fn deck(count: usize) -> Vec<String> {
    (0..7)
        .map(|i| if i < count { LEYLINE } else { "Swamp" }.into())
        .collect()
}
pub fn cases(defs: &Definitions) -> Vec<Case> {
    let mut result = vec![];
    for (name, starting, counts, choose, mulligan, bottom) in [
        ("leylineBothStartOne", A, [2, 2], [2, 1], None, LEYLINE),
        ("leylineBothStartTwo", B, [2, 2], [1, 2], None, LEYLINE),
        ("leylineDeclineAll", A, [2, 2], [0, 0], None, LEYLINE),
        ("leylineOpponentOnly", A, [0, 1], [0, 1], None, LEYLINE),
        ("leylineBottomStartOne", A, [1, 2], [0, 1], Some(A), LEYLINE),
        ("leylineBottomStartTwo", B, [2, 1], [1, 0], Some(B), LEYLINE),
        (
            "leylineMulliganRetained",
            A,
            [1, 2],
            [1, 0],
            Some(A),
            "Swamp",
        ),
        ("leylineAbsent", A, [0, 0], [0, 0], None, LEYLINE),
    ] {
        let setup = OpeningSetup {
            starting_player: starting,
            decks: [deck(counts[0]), deck(counts[1])],
            random_outcomes: (0..(2 + usize::from(mulligan.is_some())))
                .flat_map(|_| (1..7).rev())
                .collect(),
        };
        let mut game = Game::start(defs, &setup).unwrap();
        let mut case = Case {
            schema: 5,
            flow: Flow::Opening,
            name: name.into(),
            source: Source {
                engine: "project".into(),
                revision: "leyline-opening-v1".into(),
                file: "crates/mtg-runner/tests/common/leyline_opening.rs".into(),
                method: name.into(),
                license: "project".into(),
            },
            setup: None,
            opening: Some(setup),
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        };
        let mut taken = [false; 2];
        let mut placed = [0; 2];
        for _ in 0..20 {
            let actor = game.decision_actor().unwrap();
            let Some(prompt) = game.opening_prompt(actor).unwrap() else {
                break;
            };
            let view = game.observe(actor);
            let action = match prompt {
                OpeningPrompt::Mulligan { .. } => {
                    let take = mulligan == Some(actor) && !taken[actor.index()];
                    if take {
                        taken[actor.index()] = true;
                    }
                    Action::Mulligan { take }
                }
                OpeningPrompt::Bottom { count, .. } => {
                    assert_eq!(count, 1);
                    let card = view
                        .state
                        .own_hand
                        .iter()
                        .find(|o| o.card == bottom)
                        .unwrap()
                        .id;
                    Action::Bottom { cards: vec![card] }
                }
                OpeningPrompt::BeginOnBattlefield { candidates, .. } => {
                    assert!(view.opening.as_ref().unwrap().kept.iter().all(|k| *k));
                    if placed[actor.index()] < choose[actor.index()] {
                        placed[actor.index()] += 1;
                        Action::BeginOnBattlefield {
                            card: Some(candidates[0]),
                        }
                    } else {
                        Action::BeginOnBattlefield { card: None }
                    }
                }
            };
            game.act(actor, &action).unwrap();
            case.decisions.push(Decision { actor, action });
        }
        let view = game.observe(A);
        assert!(view.opening.is_none());
        assert_eq!(view.turn.as_ref().unwrap().step, Step::Upkeep);
        assert_eq!(view.turn.as_ref().unwrap().active, starting);
        assert_eq!(placed, choose);
        assert_eq!(view.mana, [[0; 6]; 2]);
        assert!(view.stack.is_empty());
        for actor in [A, B] {
            let battlefield: Vec<_> = view
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == actor && o.zone == Zone::Battlefield)
                .collect();
            assert_eq!(battlefield.len(), choose[actor.index()]);
            assert!(battlefield.iter().all(|o| o.card == LEYLINE && !o.tapped));
            assert_eq!(
                view.state.hand_sizes[actor.index()],
                7 - choose[actor.index()] - usize::from(mulligan == Some(actor))
            );
            assert_eq!(
                view.state.library_sizes[actor.index()],
                usize::from(mulligan == Some(actor))
            );
        }
        case.assertions.push(rules::Expected {
            checkpoint: case.decisions.len(),
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::Upkeep),
            creatures: Some(vec![]),
            hand_sizes: Some(view.state.hand_sizes),
            library_sizes: Some(view.state.library_sizes),
        });
        result.push(case);
    }
    result
}
