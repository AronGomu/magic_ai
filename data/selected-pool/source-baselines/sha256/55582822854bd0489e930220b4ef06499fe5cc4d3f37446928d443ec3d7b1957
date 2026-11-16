use mtg_core::Player::{One as A, Two as B};
use mtg_core::game::ResolutionPrompt;
use mtg_desktop::replay::{Content, GamePrompt, Replay};
use mtg_replay::rules::{self, Case};

#[test]
fn private_search_cards_and_choices_are_hidden_from_the_other_replay_perspective() {
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/surgical/surgicalPartial.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    let record = rules::execute(&case, &defs).unwrap();
    let index = record
        .checkpoints
        .iter()
        .position(|c| {
            matches!(
                c.resolution_prompt,
                Some(ResolutionPrompt::SearchNameAndExile { .. })
            )
        })
        .unwrap();
    let mut replay = Replay::game(record, &defs).unwrap();
    replay.seek_game(1, index).unwrap();
    replay.set_perspective(A);
    let Content::Game(frame) = replay.frame().content else {
        panic!()
    };
    assert!(
        matches!(frame.prompt,Some(GamePrompt::Resolution(ResolutionPrompt::SearchNameAndExile{cards,..})) if cards.len()==7)
    );
    assert!(frame.observation.revealed_hand.is_empty());
    assert!(replay.inspection().is_none());
    replay.set_perspective(B);
    let Content::Game(frame) = replay.frame().content else {
        panic!()
    };
    assert!(frame.prompt.is_none());
    assert!(frame.next_decision.unwrap().action.is_none());
    assert!(frame.observation.revealed_hand.is_empty());
    assert!(replay.inspection().is_none());
    replay.seek_game(1, index + 1).unwrap();
    replay.set_perspective(A);
    let Content::Game(frame) = replay.frame().content else {
        panic!()
    };
    assert!(!matches!(frame.prompt, Some(GamePrompt::Resolution(_))));
    assert!(frame.observation.revealed_hand.is_empty());
}
