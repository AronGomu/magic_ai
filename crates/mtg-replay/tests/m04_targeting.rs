#[path = "common/m04.rs"]
mod fixture;

use fixture::{COLORLESS, LIFE, Toll};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

fn case(toll: Toll, actor: Player, pay: bool) -> Case {
    let opponent = actor.opponent();
    let mut decisions = vec![
        Decision {
            actor,
            action: Action::TapLand {
                source: ObjectId(4),
                mana: Mana::Blue,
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
    if pay && toll != Toll::Life {
        decisions.push(Decision {
            actor,
            action: Action::Resolve {
                choice: ResolutionChoice::TapMana {
                    source: ObjectId(5),
                    mana: if toll == Toll::Colorless {
                        Mana::Colorless
                    } else {
                        Mana::Blue
                    },
                },
            },
        });
    }
    decisions.push(Decision {
        actor,
        action: Action::Resolve {
            choice: match toll {
                Toll::Generic => ResolutionChoice::PayMana {
                    payment: pay.then_some(BLUE),
                },
                Toll::Colorless => ResolutionChoice::PayMana {
                    payment: pay.then_some(COLORLESS),
                },
                Toll::Life => ResolutionChoice::PayLife { pay },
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
            (
                if toll == Toll::Colorless {
                    fixture::FORK
                } else {
                    fixture::LAND
                },
                actor,
                Zone::Battlefield,
            ),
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
        name: format!("m04-ward-{toll:?}-{actor:?}-pay-{pay}"),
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
            life: final_life(toll, actor, pay),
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

fn final_life(toll: Toll, actor: Player, pay: bool) -> [i32; 2] {
    let mut life = [20; 2];
    if toll == Toll::Life && pay {
        life[actor.index()] -= i32::from(LIFE);
    }
    life
}

#[test]
fn ward_and_protection_are_bound_to_replay() {
    for toll in [Toll::Generic, Toll::Colorless, Toll::Life] {
        verify_toll_recordings(toll);
    }
}

fn verify_toll_recordings(toll: Toll) {
    let defs = fixture::definitions(toll);
    for actor in [Player::One, Player::Two] {
        for pay in [false, true] {
            let recording = rules::execute(&case(toll, actor, pay), &defs).unwrap();
            rules::verify(&recording, &defs).unwrap();
            let targets = &recording.checkpoints[1].cast_prompts[0].targets;
            assert_eq!(targets.len(), 3);
            for target in [
                Target::Object(ObjectId(2)),
                Target::Player(actor),
                Target::Player(actor.opponent()),
            ] {
                assert!(targets.contains(&target));
            }
            let pending = &recording.checkpoints[4];
            assert!(pending.priority_prompt.is_none());
            if toll == Toll::Life {
                assert_eq!(
                    pending.resolution_prompt,
                    Some(ResolutionPrompt::PayLife {
                        actor,
                        target: ObjectId(6),
                        amount: LIFE,
                        can_pay: true,
                    })
                );
            } else {
                assert!(matches!(&pending.resolution_prompt,
                    Some(ResolutionPrompt::PayMana {
                        actor: payer, target, cost, available, mana_sources, may_copy_spell: false,
                        may_pay_for_effect: false,
                    })
                        if *payer == actor && *target == ObjectId(6)
                            && cost.generic == u16::from(toll == Toll::Generic)
                            && cost.required == if toll == Toll::Colorless { COLORLESS } else { [0; 6] }
                            && *available == [0; 6] && mana_sources.iter().map(|s| s.source).eq([ObjectId(5)])));
            }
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
                assert_eq!(view.state.life, final_life(toll, actor, pay));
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
            old.schema = 51;
            assert!(
                rules::verify(&old, &defs)
                    .unwrap_err()
                    .contains(&format!("expected {}", rules::SCHEMA_VERSION))
            );

            if let Some(dir) = std::env::var_os("MAGIC_M04_REPLAY_ARTIFACTS") {
                let path =
                    std::path::PathBuf::from(dir).join(format!("{}.json", recording.case.name));
                std::fs::write(path, serde_json::to_vec(&recording).unwrap()).unwrap();
            }
        }
    }
}
