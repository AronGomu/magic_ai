use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy};
use mtg_replay::rules::{self, Case};

const CASES: [&str; 7] = [
    include_str!("../../../fixtures/flash/thrullSuppressesOwn.json"),
    include_str!("../../../fixtures/flash/thrullSuppressesOpponent.json"),
    include_str!("../../../fixtures/flash/thrullRemovedBeforeEntry.json"),
    include_str!("../../../fixtures/flash/thrullRemovedAfterEntry.json"),
    include_str!("../../../fixtures/flash/thrullDoesNotStopTalent.json"),
    include_str!("../../../fixtures/flash/thrullFlashBeforeEntry.json"),
    include_str!("../../../fixtures/flash/thrullFlashAfterEntry.json"),
];

#[test]
fn artifact_entry_draw_is_suppressed_by_thrull_but_not_torpor_orb() {
    for suppressor in [None, Some("Torpor Orb"), Some("Doorkeeper Thrull")] {
        let mut defs = mtg_cards::turn_scenario_definitions();
        defs.insert(
            "Artifact entry fixture".into(),
            Definition::Artifact {
                mana_ability: None,
                cost: ManaCost::default(),
                enter_triggers: vec![TriggeredAbility {
                    instructions: vec![Instruction::Draw { count: 1 }],
                }],
                static_abilities: Default::default(),
                ability: None,
            },
        );
        let mut objects = vec![
            ("Artifact entry fixture", A, Zone::Hand),
            ("Forest", A, Zone::Library),
        ];
        if let Some(card) = suppressor {
            objects.push((card, B, Zone::Battlefield));
        }
        let mut g = Game::with_turns(&defs, &setup(&objects)).unwrap();
        act(
            &mut g,
            A,
            Action::CastSpell {
                spell: Id(1),
                payment: [0; 6],
            },
        );
        resolve(&mut g);
        let suppressed = suppressor == Some("Doorkeeper Thrull");
        assert_eq!(g.observe(A).stack.len(), usize::from(!suppressed));
        if !suppressed {
            resolve(&mut g);
        }
        assert_eq!(g.observe(A).state.own_hand.len(), usize::from(!suppressed));
    }
}

#[test]
fn shared_flash_scenarios_replay_and_preserve_trigger_lifetimes() {
    let defs = mtg_cards::turn_scenario_definitions();
    for source in CASES {
        let case: Case = serde_json::from_str(source).unwrap();
        let recording = rules::execute(&case, &defs).unwrap();
        assert_eq!(recording.schema, mtg_replay::rules::SCHEMA_VERSION);
        rules::verify(&recording, &defs).unwrap();
        assert_eq!(recording, rules::execute(&case, &defs).unwrap());
        let view = &recording.checkpoints.last().unwrap().observations[0];
        if case.name == "thrullDoesNotStopTalent" {
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Otter Token" && o.zone == Zone::Battlefield)
            );
        } else {
            let exchange = matches!(
                case.name.as_str(),
                "thrullRemovedBeforeEntry" | "thrullFlashAfterEntry"
            );
            let drake = view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "Gilded Drake")
                .unwrap();
            assert_eq!(drake.zone, Zone::Battlefield);
            assert_eq!(drake.controller, if exchange { B } else { A });
        }
        for field in ["schema", "engine_source_hash", "content_hash"] {
            let mut changed = serde_json::to_value(&recording).unwrap();
            changed[field] = if field == "schema" {
                22.into()
            } else {
                "incorrect".into()
            };
            assert!(rules::verify(&serde_json::from_value(changed).unwrap(), &defs).is_err());
        }
        let mut changed = recording;
        changed.checkpoints.last_mut().unwrap().observations[0]
            .state
            .life[0] += 1;
        assert!(rules::verify(&changed, &defs).is_err());
    }
}

fn setup(objects: &[(&str, Player, Zone)]) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: objects
            .iter()
            .map(|(card, owner, zone)| SetupObject {
                card: (*card).into(),
                owner: *owner,
                zone: *zone,
            })
            .collect(),
    }
}
fn act(g: &mut Game<'_>, actor: Player, action: Action) {
    g.act(actor, &action).unwrap();
}
fn resolve(g: &mut Game<'_>) {
    for _ in 0..2 {
        act(g, g.decision_actor().unwrap(), Action::Pass);
    }
}

#[test]
fn flash_response_suppresses_drake_entry_and_policy_can_fund_it() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(
        defs.contains_key("Doorkeeper Thrull"),
        "missing scoped card"
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Gilded Drake", A, Zone::Hand),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
            ("Doorkeeper Thrull", B, Zone::Hand),
            ("Plains", B, Zone::Battlefield),
            ("Plains", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    for source in [Id(2), Id(3)] {
        act(&mut g, A, Action::TapForMana { source });
    }
    act(
        &mut g,
        A,
        Action::CastCreature {
            spell: Id(1),
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    act(&mut g, A, Action::Pass);
    let mut policy = ControlledPolicy::new(&defs);
    for _ in 0..2 {
        let d = mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 })
            .unwrap();
        assert_eq!(d.actor, B);
        assert!(matches!(
            d.action,
            Action::TapForMana { .. } | Action::TapLand { .. }
        ));
    }
    assert_eq!(g.priority_prompt(B).unwrap().creature_spells, vec![Id(4)]);
    let d =
        mtg_runner::policy_step(&mut g, &mut policy, &mut WorkBudget { remaining: 10000 }).unwrap();
    assert!(matches!(
        d.action,
        Action::CastCreature { spell: Id(4), .. }
    ));
    assert_eq!(g.observe(A).stack.len(), 2);
    resolve(&mut g);
    resolve(&mut g);
    let view = g.observe(A);
    assert!(view.stack.is_empty());
    for (card, controller) in [("Gilded Drake", A), ("Doorkeeper Thrull", B)] {
        assert!(
            view.state.public_objects.iter().any(|o| o.card == card
                && o.zone == Zone::Battlefield
                && o.controller == controller)
        );
    }
}

#[test]
fn flash_does_not_bypass_priority_payment_or_normal_creature_timing() {
    let defs = mtg_cards::turn_scenario_definitions();
    assert!(
        defs.contains_key("Doorkeeper Thrull"),
        "missing scoped card"
    );
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("Doorkeeper Thrull", B, Zone::Hand),
            ("Grizzly Bears", B, Zone::Hand),
            ("Plains", B, Zone::Battlefield),
            ("Plains", B, Zone::Battlefield),
        ]),
    )
    .unwrap();
    let cast = Action::CastCreature {
        spell: Id(1),
        payment: [2, 0, 0, 0, 0, 0],
    };
    let before = g.snapshot().clone();
    assert!(g.act(B, &cast).is_err());
    assert_eq!(g.snapshot(), &before);
    act(&mut g, A, Action::Pass);
    let before = g.snapshot().clone();
    assert!(g.creature_cast_prompt(B, Id(1)).is_err());
    assert!(g.act(B, &cast).is_err());
    assert_eq!(g.snapshot(), &before);
    for source in [Id(3), Id(4)] {
        act(&mut g, B, Action::TapForMana { source });
    }
    assert!(g.creature_cast_prompt(B, Id(1)).is_ok());
    assert!(g.creature_cast_prompt(B, Id(2)).is_err());
    let before = g.snapshot().clone();
    assert!(
        g.act(
            B,
            &Action::CastCreature {
                spell: Id(2),
                payment: [2, 0, 0, 0, 0, 0]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    act(&mut g, B, cast);
    resolve(&mut g);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Doorkeeper Thrull" && o.zone == Zone::Battlefield)
    );
}
