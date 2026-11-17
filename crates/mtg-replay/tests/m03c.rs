//! Pinned original translations for the exercised front/entry/token/combat branch.
//! Execution and native equality remain pending until the native build slot opens.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision};
#[derive(Default)]
struct Trace {
    decisions: Vec<Decision>,
    snapshots: Vec<String>,
}
fn act(g: &mut Game<'_>, decisions: &mut Trace, actor: Player, action: Action) {
    g.act(actor, &action).unwrap();
    decisions.decisions.push(Decision { actor, action });
    decisions
        .snapshots
        .push(serde_json::to_string(g.snapshot()).unwrap());
}
fn passes(g: &mut Game<'_>, decisions: &mut Trace) {
    for _ in 0..2 {
        let actor = g.decision_actor().unwrap();
        act(g, decisions, actor, Action::Pass);
    }
}
#[test]
fn m03c_real_belenon_attack_and_block_replay() {
    let defs: Definitions =
        serde_json::from_str(include_str!("../../../fixtures/m03c/definitions.json")).unwrap();
    for blocked in [false, true] {
        let objects = vec![
            SetupObject {
                card: "Plains".into(),
                owner: A,
                zone: Zone::Battlefield
            };
            3
        ]
        .into_iter()
        .chain([
            SetupObject {
                card: "Grizzly Bears".into(),
                owner: A,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "Invasion of Belenon".into(),
                owner: A,
                zone: Zone::Hand,
            },
        ])
        .chain(blocked.then_some(SetupObject {
            card: "Grizzly Bears".into(),
            owner: B,
            zone: Zone::Battlefield,
        }))
        .collect();
        let setup = Setup {
            active: A,
            life: [20, 20],
            objects,
        };
        let mut g = Game::with_turns_and_random(&defs, &setup, &[]).unwrap();
        let mut decisions = Trace::default();
        decisions
            .snapshots
            .push(serde_json::to_string(g.snapshot()).unwrap());
        for source in 1..=3 {
            act(
                &mut g,
                &mut decisions,
                A,
                Action::TapForMana {
                    source: ObjectId(source),
                },
            );
        }
        act(
            &mut g,
            &mut decisions,
            A,
            Action::CastSpell {
                spell: ObjectId(5),
                payment: [3, 0, 0, 0, 0, 0],
            },
        );
        passes(&mut g, &mut decisions); // front enters
        passes(&mut g, &mut decisions); // real 2/2 white vigilant Knight
        let battle = g.observe(A).battles[0].object;
        passes(&mut g, &mut decisions);
        passes(&mut g, &mut decisions);
        act(
            &mut g,
            &mut decisions,
            A,
            Action::DeclareAttacks {
                attacks: vec![Attack {
                    attacker: ObjectId(4),
                    destination: Target::Object(battle),
                }],
            },
        );
        passes(&mut g, &mut decisions);
        act(
            &mut g,
            &mut decisions,
            B,
            Action::DeclareBlockers {
                blocks: if blocked {
                    vec![Block {
                        blocker: ObjectId(6),
                        attacker: ObjectId(4),
                    }]
                } else {
                    vec![]
                },
            },
        );
        passes(&mut g, &mut decisions);
        let attacker_recipient = if blocked {
            Target::Object(ObjectId(6))
        } else {
            Target::Object(battle)
        };
        act(
            &mut g,
            &mut decisions,
            A,
            Action::AssignCombatDamage {
                assignments: vec![DamageAssignment {
                    source: ObjectId(4),
                    damage: vec![DamagePortion {
                        recipient: attacker_recipient,
                        amount: 2,
                    }],
                }],
            },
        );
        act(
            &mut g,
            &mut decisions,
            B,
            Action::AssignCombatDamage {
                assignments: if blocked {
                    vec![DamageAssignment {
                        source: ObjectId(6),
                        damage: vec![DamagePortion {
                            recipient: Target::Object(ObjectId(4)),
                            amount: 2,
                        }],
                    }]
                } else {
                    vec![]
                },
            },
        );
        passes(&mut g, &mut decisions);
        passes(&mut g, &mut decisions);
        passes(&mut g, &mut decisions);
        let view = g.observe(A);
        assert_eq!(view.state.life, [20, 20]);
        let siege = view
            .state
            .public_objects
            .iter()
            .find(|o| o.id == battle)
            .unwrap();
        assert_eq!(
            siege.counters[&mtg_core::CounterKind::Defense],
            if blocked { 5 } else { 3 }
        );
        let knight = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Knight Token")
            .unwrap();
        assert_eq!(knight.controller, A);
        assert_eq!(view.turn.as_ref().unwrap().step, Step::End);
        let value = serde_json::json!({"schema":5,"flow":"Turns","name":if blocked {"testAttackBattleBlock"} else {"testAttackBattle"},"source":{"engine":"xmage","revision":"688ee53a9a2dc4646bf0588cd900f2ab91ca45e8","file":"Mage.Tests/src/test/java/org/mage/test/cards/battle/BattleDuelTest.java","method":if blocked {"testAttackBattleBlock"} else {"testAttackBattle"},"license":"MIT"},"setup":setup,"decisions":decisions.decisions,"assertions":[{"checkpoint":decisions.decisions.len(),"life":[20,20],"stack_size":0,"progress":"Active","step":"End"}]});
        let case: Case = serde_json::from_value(value).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        rules::verify(&record, &defs).unwrap();
        let mut tampered = record.clone();
        tampered.checkpoints.last_mut().unwrap().observations[1]
            .state
            .life[0] -= 1;
        assert!(rules::verify(&tampered, &defs).is_err());
        for (snapshot, checkpoint) in decisions.snapshots.iter().zip(&record.checkpoints) {
            use sha2::{Digest, Sha256};
            assert_eq!(
                format!("{:x}", Sha256::digest(snapshot.as_bytes())),
                checkpoint.state_hash
            );
        }
        if let Some(out) = std::env::var_os("MAGIC_M03C_RUST") {
            let path = std::path::PathBuf::from(out);
            std::fs::create_dir_all(&path).unwrap();
            use std::io::Write;
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path.join(format!("{}.json", case.name)))
                .unwrap()
                .write_all(&serde_json::to_vec_pretty(&record).unwrap())
                .unwrap();
            let trace = serde_json::json!({"snapshots":decisions.snapshots,"replay_verified":true,"engine_source_hash":record.engine_source_hash,"content_hash":record.content_hash});
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path.join(format!("{}.trace.json", case.name)))
                .unwrap()
                .write_all(&serde_json::to_vec_pretty(&trace).unwrap())
                .unwrap();
        }
    }
}
