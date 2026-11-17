//! Ordinary host fixture with real bounded Liliana/Veil; never native AI credit.
use mtg_core::{Player, game::*};
use mtg_runner::{
    matches::{self, Config, MatchRecording},
    session::Response,
};
use std::sync::OnceLock;
pub fn definitions() -> Definitions {
    let mut d = mtg_cards::veil_original_definitions();
    // Authored mana fixture, not an original-card substitute: pays Liliana's
    // real printed five-mana cost early enough to exercise ordinary host choices.
    for n in 0..4 {
        d.insert(
            format!("VEIL dark spring {n}"),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Black],
                    amount: 3,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 0,
                },
            },
        );
    }
    for i in 0..6 {
        d.insert(
            format!("VEIL apprentice {i}"),
            Definition::Creature {
                cost: ManaCost {
                    required: [0, 0, 1, 0, 0, 0],
                    ..Default::default()
                },
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 1,
                },
                additional_types: Default::default(),
                keywords: [Keyword::Flying].into(),
                abilities: Default::default(),
            },
        );
    }
    d
}
pub fn reference() -> &'static MatchRecording {
    static R: OnceLock<MatchRecording> = OnceLock::new();
    R.get_or_init(|| {
        let mut main = serde_json::json!({"Forest":8,"Liliana Vess":4,"Veil of Summer":4,"Memnite":4});
        for n in 0..4 { main[format!("VEIL dark spring {n}")] = serde_json::json!(4); }
        for n in 0..6 { main[format!("VEIL apprentice {n}")] = serde_json::json!(4); }
        let config: Config = serde_json::from_value(serde_json::json!({
            "setup":{"decks":[{"main":main,"sideboard":{}},{"main":main,"sideboard":{}}],"first_chooser":"One","seed":1},
            "plans":[{"play_first":true,"rules":[]},{"play_first":true,"rules":[]}],
            "max_games":4,"max_decisions":20000,"work_per_decision":100000
        })).unwrap();
        let record = matches::play_development(config, &definitions()).unwrap();
        let mut discard = false;
        let mut search = false;
        for event in &record.events {
            if let matches::Event::Game(game) = event {
                for checkpoint in &game.checkpoints {
                    discard |= matches!(checkpoint.resolution_prompt, Some(ResolutionPrompt::DiscardHand { .. }));
                    search |= matches!(checkpoint.resolution_prompt, Some(ResolutionPrompt::SearchLibrary { .. }));
                }
            }
        }
        assert!(discard && search, "real loyalty private choices missing from pinned seed");
        matches::verify(&record, &definitions()).unwrap();
        record
    })
}

pub fn responses(human: Player) -> Vec<Response> {
    let mut replies = vec![];
    for e in &reference().events {
        match e {
            matches::Event::Decision { actor, action } if *actor == human => {
                replies.push(Response::Match(action.clone()))
            }
            matches::Event::Game(g) => replies.extend(
                g.case
                    .decisions
                    .iter()
                    .filter(|d| d.actor == human)
                    .map(|d| Response::Game(d.action.clone())),
            ),
            _ => {}
        }
    }
    replies
}

#[allow(dead_code)]
pub fn config() -> Config {
    reference().config.clone()
}
