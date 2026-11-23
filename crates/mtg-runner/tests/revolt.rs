use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};

// Synthetic creatures isolate the fixed-symbol mana-value boundary. They do
// not grant support to an unimplemented Oracle card or copying mechanic.
fn definitions(value: u16, indestructible: bool) -> Definitions {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        "Boundary Creature".into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost {
                hybrid: [0; 10],
                phyrexian: [0; 5],
                generic: value,
                required: [0; 6],
                any_color: false,
            },
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
            keywords: if indestructible {
                [Keyword::Indestructible].into()
            } else {
                Default::default()
            },
            abilities: Default::default(),
        },
    );
    defs
}

fn setup(petal_owner: Player) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("Fatal Push", A, Zone::Hand),
            ("Swamp", A, Zone::Battlefield),
            ("Boundary Creature", B, Zone::Battlefield),
            ("Lotus Petal", petal_owner, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    }
}

fn act(g: &mut Game<'_>, actor: Player, action: Action) {
    g.act(actor, &action).unwrap();
}
fn resolve(g: &mut Game<'_>) {
    let actor = g.observe(A).state.priority;
    act(g, actor, Action::Pass);
    act(g, actor.opponent(), Action::Pass);
}
fn cast(g: &mut Game<'_>) {
    act(
        g,
        A,
        Action::TapLand {
            source: Id(2),
            mana: Mana::Black,
        },
    );
    act(
        g,
        A,
        Action::Cast {
            spell: Id(1),
            target: Target::Object(Id(3)),
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
}
fn sacrifice(g: &mut Game<'_>, actor: Player) {
    act(
        g,
        actor,
        Action::TapLand {
            source: Id(4),
            mana: Mana::Blue,
        },
    );
}
fn survives(g: &Game<'_>) -> bool {
    g.observe(A)
        .state
        .public_objects
        .iter()
        .any(|o| o.id == Id(3) && o.zone == Zone::Battlefield)
}

#[test]
fn any_creature_is_targetable_but_mana_value_limits_destruction() {
    for value in [0, 1, 2, 3, 4, 5] {
        let defs = definitions(value, false);
        let mut g = Game::new(&defs, &setup(A)).unwrap();
        cast(&mut g);
        resolve(&mut g);
        assert_eq!(survives(&g), value > 2, "mana value {value}");
    }
}

#[test]
fn revolt_is_checked_on_resolution_including_a_sacrifice_after_cast() {
    for value in [2, 3, 4, 5] {
        for after_cast in [false, true] {
            let defs = definitions(value, false);
            let mut g = Game::new(&defs, &setup(A)).unwrap();
            if !after_cast {
                sacrifice(&mut g, A);
            }
            cast(&mut g);
            if after_cast {
                sacrifice(&mut g, A);
            }
            resolve(&mut g);
            assert_eq!(
                survives(&g),
                value > 4,
                "mana value {value}, after cast {after_cast}"
            );
        }
    }
}

#[test]
fn opponents_departure_does_not_enable_casters_revolt() {
    let defs = definitions(4, false);
    let mut g = Game::new(&defs, &setup(B)).unwrap();
    cast(&mut g);
    act(&mut g, A, Action::Pass);
    sacrifice(&mut g, B);
    resolve(&mut g);
    assert!(survives(&g));
}

#[test]
fn destruction_respects_indestructible_even_with_revolt() {
    let defs = definitions(2, true);
    let mut g = Game::new(&defs, &setup(A)).unwrap();
    sacrifice(&mut g, A);
    cast(&mut g);
    resolve(&mut g);
    assert!(survives(&g));
}

#[test]
fn policy_funds_and_targets_push_using_only_public_revolt_history() {
    use mtg_policy::{
        WorkBudget,
        controlled::{Choice, ControlledPolicy, Prompt},
    };
    for revolt in [false, true] {
        let defs = definitions(4, false);
        let mut g = Game::new(&defs, &setup(A)).unwrap();
        if revolt {
            sacrifice(&mut g, A);
        }
        let mut policy = ControlledPolicy::new(&defs);
        let priority = g.priority_prompt(A).unwrap();
        let choice = policy
            .choose(
                &g.observe(A),
                Prompt::Priority(&priority),
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap();
        if revolt {
            assert!(matches!(choice, Choice::ManaSource(Id(2))));
        } else {
            assert_eq!(choice, Choice::Action(Action::Pass));
        }
        act(
            &mut g,
            A,
            Action::TapLand {
                source: Id(2),
                mana: Mana::Black,
            },
        );
        let prompt = g.cast_prompt(A, Id(1)).unwrap();
        let choice = policy
            .choose(
                &g.observe(A),
                Prompt::TargetedCast(&prompt),
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap();
        if revolt {
            assert!(matches!(
                choice,
                Choice::Action(Action::Cast {
                    target: Target::Object(Id(3)),
                    ..
                })
            ));
        } else {
            assert_eq!(choice, Choice::Action(Action::Pass));
        }
    }
}

#[test]
fn shared_push_scenarios_reexecute_and_reject_forged_public_history() {
    use mtg_replay::rules::{self, Case};
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, survives) in [
        ("pushBears", false),
        ("pushFourNoRevolt", true),
        ("pushFourRevolt", false),
        ("pushFourRevoltResponse", false),
        ("pushSixRevolt", true),
        ("pushOpponentDeparture", true),
        ("pushOwnBears", false),
        ("pushTargetGone", false),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/revolt")
            .join(format!("{name}.json"));
        let case: Case = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
        let raw = serde_json::to_value(&record).unwrap();
        let last = raw["checkpoints"].as_array().unwrap().last().unwrap();
        let objects = last["observations"][0]["state"]["public_objects"]
            .as_array()
            .unwrap();
        assert_eq!(
            objects
                .iter()
                .any(|o| o["id"] == 3 && o["zone"] == "Battlefield"),
            survives,
            "{name}"
        );
        for actor in 0..2 {
            let mut forged = raw.clone();
            forged["checkpoints"][0]["observations"][actor]["permanent_left_battlefield_this_turn"]
                [0] = true.into();
            assert!(rules::verify(&serde_json::from_value(forged).unwrap(), &defs).is_err());
        }
    }
}
