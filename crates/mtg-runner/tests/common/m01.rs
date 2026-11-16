//! Authored catalogue used only by the M01 session/worker contract tests.
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_runner::{
    matches::{self, Config, MatchRecording},
    session::{Frame, Response},
};
use std::{collections::BTreeSet, sync::OnceLock};

pub fn definitions() -> Definitions {
    let mut defs = Definitions::from([
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            "M01 ward".into(),
            Definition::Creature {
                additional_types: BTreeSet::new(),
                abilities: CreatureAbilities {
                    static_abilities: BTreeSet::from([StaticAbility::CantBlock]),
                    ..Default::default()
                },
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 4,
                    toughness: 6,
                },
                keywords: BTreeSet::new(),
            },
        ),
        (
            "M01 dart".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 1 },
            },
        ),
    ]);
    defs.set_targeting_restrictions(
        "M01 ward",
        vec![TargetingRestriction::HexproofFromColors(BTreeSet::from([
            Color::Blue,
        ]))],
    )
    .unwrap();
    defs
}
fn seeded_config(seed: u64) -> Config {
    serde_json::from_value(serde_json::json!({
        "setup":{"decks":[
            {"main":{"Island":52,"M01 ward":4,"M01 dart":4},"sideboard":{}},
            {"main":{"Island":52,"M01 ward":4,"M01 dart":4},"sideboard":{}}
        ],"first_chooser":"One","seed":seed},
        "plans":[{"play_first":true,"rules":[]},{"play_first":true,"rules":[]}],
        "max_games":4,"max_decisions":20000,"work_per_decision":100000
    }))
    .unwrap()
}
pub fn reference() -> &'static MatchRecording {
    static RECORD: OnceLock<MatchRecording> = OnceLock::new();
    RECORD.get_or_init(|| {
        for seed in 1..=32 {
            let record = matches::play_development(seeded_config(seed), &definitions()).unwrap();
            let mut covered = [false; 2];
            for event in &record.events {
                if let matches::Event::Game(game) = event {
                    for (i, decision) in game.case.decisions.iter().enumerate() {
                        if matches!(decision.action, Action::Cast { .. })
                            && game.checkpoints[i].observations[decision.actor.index()]
                                .state
                                .public_objects
                                .iter()
                                .any(|o| {
                                    o.card == "M01 ward"
                                        && o.controller == decision.actor.opponent()
                                        && o.zone == Zone::Battlefield
                                })
                        {
                            covered[decision.actor.index()] = true;
                        }
                    }
                }
            }
            if covered == [true; 2] {
                return record;
            }
        }
        panic!("no bounded seed exercised both restricted target opportunities");
    })
}
pub fn config() -> Config {
    reference().config.clone()
}
pub fn responses(human: Player) -> Vec<Response> {
    let mut result = vec![];
    for event in &reference().events {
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
/// Only count cases in which the target-shape check by itself would allow the
/// opposing creature. The submitted action is the baseline's legal player target.
pub fn restricted_cast(
    frame: &Frame,
    response: &Response,
    human: Player,
) -> Option<(ObjectId, ObjectId)> {
    let Response::Game(Action::Cast { spell, .. }) = response else {
        return None;
    };
    let view = frame.game.as_ref()?;
    let protected = view.state.public_objects.iter().find(|o| {
        o.card == "M01 ward" && o.controller == human.opponent() && o.zone == Zone::Battlefield
    })?;
    Some((*spell, protected.id))
}
pub fn invalid_target(response: &Response, protected: ObjectId) -> Response {
    let Response::Game(Action::Cast { spell, payment, .. }) = response else {
        panic!()
    };
    Response::Game(Action::Cast {
        spell: *spell,
        target: Target::Object(protected),
        payment: *payment,
    })
}
pub fn assert_filtered(
    prompt: &mtg_runner::session::Prompt,
    frame: &Frame,
    protected: ObjectId,
    human: Player,
) {
    let mtg_runner::session::Prompt::TargetedCast(cast) = prompt else {
        panic!("wrong staged prompt")
    };
    assert!(!cast.targets.contains(&Target::Object(protected)));
    assert!(cast.targets.contains(&Target::Player(human.opponent())));
    let view = frame.game.as_ref().unwrap();
    // Own hexproof creatures remain valid even for the same blue source.
    for own in
        view.state.public_objects.iter().filter(|o| {
            o.card == "M01 ward" && o.controller == human && o.zone == Zone::Battlefield
        })
    {
        assert!(cast.targets.contains(&Target::Object(own.id)));
    }
}
