use mtg_core::{ObjectId, Player, game::*};
use mtg_replay::rules::{self, Case};

fn case(keep: bool) -> Case {
    serde_json::from_str(if keep {
        include_str!("../../../fixtures/r02/mireFallsKeep.json")
    } else {
        include_str!("../../../fixtures/r02/mireFallsMill.json")
    })
    .unwrap()
}

#[test]
fn mire_falls_real_choices_reject_illegal_inputs_atomically_and_replay_both_branches() {
    let defs = mtg_cards::turn_scenario_definitions();
    for keep in [true, false] {
        let case = case(keep);
        let mut game =
            Game::with_turns_and_random(&defs, case.setup.as_ref().unwrap(), &case.random_outcomes)
                .unwrap();
        for (index, decision) in case.decisions.iter().enumerate() {
            if index == 3 || index == 6 {
                let before = game.snapshot().clone();
                let observations = [game.observe(Player::One), game.observe(Player::Two)];
                let choices = if index == 3 {
                    vec![ResolutionChoice::SearchLand {
                        card: Some(ObjectId(4)),
                    }]
                } else {
                    vec![
                        ResolutionChoice::Surveil {
                            graveyard: vec![ObjectId(3)],
                            top: vec![],
                        },
                        ResolutionChoice::Surveil {
                            graveyard: vec![ObjectId(4)],
                            top: vec![ObjectId(4)],
                        },
                    ]
                };
                for choice in choices {
                    assert!(game.act(Player::One, &Action::Resolve { choice }).is_err());
                    assert_eq!(game.snapshot(), &before);
                    assert_eq!(
                        [game.observe(Player::One), game.observe(Player::Two)],
                        observations
                    );
                }
                assert!(game.act(Player::Two, &decision.action).is_err());
                assert_eq!(game.snapshot(), &before);
            }
            game.act(decision.actor, &decision.action).unwrap();
            if index == 3 {
                let snapshot = serde_json::to_value(game.snapshot()).unwrap();
                assert_eq!(
                    snapshot["turn"]["libraries"][0],
                    serde_json::json!([4, 5, 3])
                );
            }
        }
        let recording = rules::execute(&case, &defs).unwrap();
        assert_eq!(recording.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&recording, &defs).unwrap();
        let mut old = recording.clone();
        old.schema = 41;
        assert!(rules::verify(&old, &defs).unwrap_err().contains("schema"));
        let mut changed = recording.clone();
        changed.case.random_outcomes = vec![1, 0];
        assert!(rules::verify(&changed, &defs).is_err());
        assert_eq!(recording, rules::execute(&case, &defs).unwrap());
    }
}
