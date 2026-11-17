//! Original Java adapters assert these same exact hidden library orders.
//! Inspector serialization is used only in tests, never fed to a policy.
use mtg_core::{
    ObjectId, Player,
    game::{Action, Game, Progress, ResolutionChoice},
};
use mtg_replay::rules::{self, Case};
use std::path::Path;

fn cases() -> Vec<Case> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/cantrips");
    let mut paths: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap())
        .collect()
}

#[test]
fn cantrip_scenarios_reexecute_and_preserve_exact_library_order() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = cases();
    assert_eq!(cases.len(), 8);
    for case in cases {
        let recording = rules::execute(&case, &defs).unwrap();
        rules::verify(&recording, &defs).unwrap();
        assert_eq!(recording, rules::execute(&case, &defs).unwrap());
        let mut game =
            Game::with_turns_and_random(&defs, case.setup.as_ref().unwrap(), &case.random_outcomes)
                .unwrap();
        for decision in &case.decisions {
            game.act(decision.actor, &decision.action).unwrap();
        }
        let inspector = serde_json::to_value(game.snapshot()).unwrap();
        let actual: Vec<_> = inspector["turn"]["libraries"][0]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| {
                inspector["state"]["objects"][id.to_string()]["card"]
                    .as_str()
                    .unwrap()
            })
            .collect();
        let expected = match case.name.as_str() {
            "ponderEmpty" | "ponderShort" => vec![],
            "ponderReorder" => vec!["Forest", "Mountain", "Craw Wurm"],
            "ponderShuffle" => vec!["Craw Wurm", "Forest", "Grizzly Bears"],
            "ponderExplicitShuffle" => vec!["Grizzly Bears", "Forest"],
            "brainstormReturn" => vec!["Craw Wurm", "Mountain", "Child of Night"],
            "brainstormShort" => vec!["Craw Wurm", "Forest"],
            "brainstormOne" => vec!["Forest"],
            other => panic!("Unreviewed scenario: {other}"),
        };
        assert_eq!(actual, expected, "{}", case.name);
        assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
    }
}

#[test]
fn cantrip_private_decisions_block_priority_and_reject_invalid_choices_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for case in cases() {
        let mut game =
            Game::with_turns_and_random(&defs, case.setup.as_ref().unwrap(), &case.random_outcomes)
                .unwrap();
        for decision in &case.decisions {
            if matches!(decision.action, Action::Resolve { .. }) {
                assert_eq!(game.observe(Player::One).progress, Progress::Active);
                assert!(game.resolution_prompt(Player::Two).is_err());
                let before = game.snapshot().clone();
                for (actor, action) in [
                    (Player::One, Action::Pass),
                    (Player::Two, decision.action.clone()),
                    (
                        Player::One,
                        Action::Resolve {
                            choice: ResolutionChoice::Order {
                                cards: vec![ObjectId(u64::MAX)],
                            },
                        },
                    ),
                ] {
                    assert!(game.act(actor, &action).is_err(), "{}", case.name);
                    assert_eq!(game.snapshot(), &before);
                }
                let observation = game.observe(Player::Two);
                let _inspector = serde_json::to_value(game.snapshot()).unwrap();
                let _private = game.resolution_prompt(Player::One).unwrap();
                assert_eq!(game.observe(Player::Two), observation);
            }
            game.act(decision.actor, &decision.action).unwrap();
        }
    }
}
