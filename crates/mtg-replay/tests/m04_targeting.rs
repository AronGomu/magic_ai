#[path = "common/m04.rs"]
mod fixture;

use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

fn case(actor: Player, pay: bool) -> Case {
    let opponent = actor.opponent();
    let mut decisions = vec![
        Decision {
            actor,
            action: Action::TapForMana {
                source: ObjectId(4),
            },
        },
        Decision {
            actor,
            action: Action::Cast {
                spell: ObjectId(1),
                target: Target::Object(ObjectId(2)),
                payment: BLUE,
            },
        },
        Decision {
            actor,
            action: Action::Pass,
        },
        Decision {
            actor: opponent,
            action: Action::Pass,
        },
    ];
    if pay {
        decisions.push(Decision {
            actor,
            action: Action::Resolve {
                choice: ResolutionChoice::TapMana {
                    source: ObjectId(5),
                    mana: Mana::Blue,
                },
            },
        });
    }
    decisions.push(Decision {
        actor,
        action: Action::Resolve {
            choice: ResolutionChoice::PayMana {
                payment: pay.then_some(BLUE),
            },
        },
    });
    if pay {
        decisions.extend([
            Decision {
                actor,
                action: Action::Pass,
            },
            Decision {
                actor: opponent,
                action: Action::Pass,
            },
        ]);
    }
    let setup = Setup {
        active: actor,
        life: [20; 2],
        objects: [
            (fixture::SPELL, actor, Zone::Hand),
            (fixture::WARD, opponent, Zone::Battlefield),
            (fixture::PROTECTED, actor, Zone::Battlefield),
            (fixture::LAND, actor, Zone::Battlefield),
            (fixture::LAND, actor, Zone::Battlefield),
        ]
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .into(),
    };
    Case {
        schema: 5,
        flow: Flow::Turns,
        name: format!("m04-ward-{actor:?}-pay-{pay}"),
        source: Source {
            engine: "project-original".into(),
            revision: "M04".into(),
            file: file!().into(),
            method: "ward_and_protection_are_bound_to_replay".into(),
            license: "project-authored".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        assertions: vec![Expected {
            checkpoint: decisions.len(),
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: None,
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
        decisions,
    }
}

#[test]
fn ward_and_protection_are_bound_to_replay() {
    let defs = fixture::definitions();
    for actor in [Player::One, Player::Two] {
        for pay in [false, true] {
            let recording = rules::execute(&case(actor, pay), &defs).unwrap();
            rules::verify(&recording, &defs).unwrap();
            let targets = &recording.checkpoints[1].cast_prompts[0].targets;
            assert!(targets.contains(&Target::Object(ObjectId(2))));
            assert!(!targets.contains(&Target::Object(ObjectId(3))));
            let pending = &recording.checkpoints[4];
            assert!(pending.priority_prompt.is_none());
            assert!(matches!(&pending.resolution_prompt,
                Some(ResolutionPrompt::PayMana { actor: payer, target, cost, available, mana_sources })
                    if *payer == actor && *target == ObjectId(6) && cost.generic == 1
                        && *available == [0; 6] && mana_sources.iter().map(|s| s.source).eq([ObjectId(5)])));
            for view in &pending.observations {
                let resolving = view.resolving.as_ref().unwrap();
                assert_eq!(resolving.controller, actor.opponent());
                assert_eq!(resolving.decision_actor, actor);
                assert_eq!(view.targeting_restrictions.len(), 2);
            }
            let end = &recording.checkpoints.last().unwrap().observations;
            for view in end {
                let sentinel = view
                    .creatures
                    .iter()
                    .find(|c| c.object == ObjectId(2))
                    .unwrap();
                assert_eq!(sentinel.damage, if pay { 3 } else { 0 });
                assert_eq!(view.mana, [[0; 6]; 2]);
            }
            for seat in 0..2 {
                let mut tampered = recording.clone();
                tampered.checkpoints[4].observations[seat]
                    .targeting_restrictions
                    .clear();
                assert!(rules::verify(&tampered, &defs).is_err());
            }
            let mut tampered = recording.clone();
            tampered.checkpoints[4].resolution_prompt = None;
            assert!(rules::verify(&tampered, &defs).is_err());
            let mut old = recording.clone();
            old.schema = 50;
            assert!(
                rules::verify(&old, &defs)
                    .unwrap_err()
                    .contains("expected 51")
            );

            if let Some(dir) = std::env::var_os("MAGIC_M04_REPLAY_ARTIFACTS") {
                let path =
                    std::path::PathBuf::from(dir).join(format!("{}.json", recording.case.name));
                std::fs::write(path, serde_json::to_vec(&recording).unwrap()).unwrap();
            }
        }
    }
}
