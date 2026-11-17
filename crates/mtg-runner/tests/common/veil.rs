//! Actual pinned Veil plus authored host companions; validation pending, no original credit.
use mtg_core::{ObjectId, Player, game::*};
use mtg_runner::{
    matches::{self, Config, MatchRecording},
    session::{Frame, Prompt, Response},
};
use std::sync::OnceLock;
pub fn definitions() -> Definitions {
    let mut defs =
        Definitions::from([("Island".into(), Definition::BasicLand { mana: Mana::Blue })]);
    mtg_cards::registration::register_families(&mut defs, &[mtg_cards::veil_family()]).unwrap();
    defs.insert("Forest".into(), Definition::BasicLand { mana: Mana::Green });
    for i in 0..8 {
        defs.insert(
            format!("VEIL bolt {i}"),
            // Authored colorless sorcery: cannot be cast over Veil, so the
            // actual green instant can resolve before a future spell is cast.
            Definition::TargetedSpell {
                cost: ManaCost {
                    generic: 2,
                    ..Default::default()
                },
                timing: SpellTiming::Sorcery,
                // Ends the authored match after actual resolution, avoiding deck-exhaustion replay.
                effect: Effect::Damage { amount: 20 },
            },
        );
    }
    for i in 0..10 {
        defs.insert(
            format!("VEIL counter {i}"),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                // Shared exact domain excludes green Veil;
                // it can target the future colorless sorcery, even protected.
                effect: Effect::CounterTriggeredOrColorless,
            },
        );
    }
    defs
}
fn seeded_config(seed: u64, human: Player) -> Config {
    // Complete seat-specific matches: the counter player keeps ordinary blue
    // resources; the opponent casts actual Veil plus authored future sorceries.
    // No competing counter chain can consume every probe before Veil resolves.
    let mut spells = serde_json::json!({"Forest":24,"Veil of Summer":4});
    let mut counters = serde_json::json!({"Island":20});
    for i in 0..8 {
        spells[format!("VEIL bolt {i}")] = serde_json::json!(4);
    }
    for i in 0..10 {
        counters[format!("VEIL counter {i}")] = serde_json::json!(4);
    }
    let decks = if human == Player::One {
        [counters, spells]
    } else {
        [spells, counters]
    };
    serde_json::from_value(serde_json::json!({"setup":{"decks":[{"main":decks[0],"sideboard":{}},{"main":decks[1],"sideboard":{}}],"first_chooser":"One","seed":seed},"plans":[{"play_first":true,"rules":[]},{"play_first":true,"rules":[]}],"max_games":4,"max_decisions":20000,"work_per_decision":100000})).unwrap()
}
pub fn reference(human: Player) -> &'static MatchRecording {
    static RECORD: [OnceLock<MatchRecording>; 2] = [const { OnceLock::new() }; 2];
    RECORD[human.index()].get_or_init(|| {
        {
            let seed = if human == Player::One { 2 } else { 1 };
            let record =
                matches::play_development(seeded_config(seed, human), &definitions()).unwrap();
            let mut covered = [false; 2];
            for event in &record.events {
                let matches::Event::Game(game) = event else {
                    continue;
                };
                for (i, decision) in game.case.decisions.iter().enumerate() {
                    let view = &game.checkpoints[i].observations[decision.actor.index()];
                    if let Action::Cast {
                        spell,
                        target: Target::Object(target),
                        ..
                    } = decision.action
                        && view
                            .state
                            .own_hand
                            .iter()
                            .any(|o| o.id == spell && o.card.starts_with("VEIL counter "))
                        && view.stack.iter().any(|s| {
                            s.object == target
                                && !s.kind.is_ability()
                                && view.uncounterable_players.contains(&s.controller)
                        })
                    {
                        covered[decision.actor.index()] = true;
                    }
                }
            }
            eprintln!("VEIL seed {seed} coverage {covered:?}");
            if covered[human.index()] {
                matches::verify(&record, &definitions()).unwrap();
                return record;
            }
        }
        panic!(
            "pinned seat-specific seed did not produce the required legal protected-spell counter"
        );
    })
}
pub fn config(human: Player) -> Config {
    reference(human).config.clone()
}
pub fn responses(human: Player) -> Vec<Response> {
    let mut result = vec![];
    for event in &reference(human).events {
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
pub fn protected_counter(
    frame: &Frame,
    response: &Response,
    human: Player,
) -> Option<(ObjectId, ObjectId)> {
    let Response::Game(Action::Cast {
        spell,
        target: Target::Object(target),
        ..
    }) = response
    else {
        return None;
    };
    let view = frame.game.as_ref()?;
    if !view
        .state
        .own_hand
        .iter()
        .any(|o| o.id == *spell && o.card.starts_with("VEIL counter "))
    {
        return None;
    }
    view.stack.iter().find(|s| {
        s.object == *target
            && !s.kind.is_ability()
            && s.controller == human.opponent()
            && view.uncounterable_players.contains(&s.controller)
    })?;
    Some((*spell, *target))
}
pub fn invalid_target(response: &Response, _target: ObjectId) -> Response {
    let Response::Game(Action::Cast { spell, payment, .. }) = response else {
        panic!()
    };
    Response::Game(Action::Cast {
        spell: *spell,
        target: Target::Player(Player::One),
        payment: *payment,
    })
}
pub fn assert_legal(prompt: &Prompt, frame: &Frame, target: ObjectId, human: Player) {
    let Prompt::TargetedCast(cast) = prompt else {
        panic!("wrong staged prompt")
    };
    assert!(
        cast.targets.contains(&Target::Object(target)),
        "uncounterability must not remove legal counter targets"
    );
    assert!(!cast.targets.contains(&Target::Player(human.opponent())));
    let view = frame.game.as_ref().unwrap();
    assert!(view.uncounterable_players.contains(&human.opponent()));
    for spell in view.stack.iter().filter(|s| !s.kind.is_ability()) {
        assert!(cast.targets.contains(&Target::Object(spell.object)));
    }
    // Actual Veil grants the resolving controller and current permanents colored hexproof.
    assert!(!view.targeting_restrictions.is_empty());
}
