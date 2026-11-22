use mtg_core::{CounterKind, ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case, Decision, Flow, Source};

fn definitions() -> Definitions {
    let mut d = Definitions::from([
        (
            "Gideon Jura".into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost {
                    generic: 3,
                    required: [2, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
                loyalty: 6,
                static_abilities: Default::default(),
            },
        ),
        (
            "Leyline of Punishment".into(),
            Definition::Enchantment {
                cost: ManaCost {
                    generic: 2,
                    required: [0, 0, 0, 2, 0, 0],
                    ..Default::default()
                },
                static_abilities: [
                    StaticAbility::PlayersCantGainLife,
                    StaticAbility::DamageCantBePrevented,
                ]
                .into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
        (
            "Lightning Bolt".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 0, 0, 1, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 3 },
            },
        ),
    ]);
    d.set_loyalty_abilities(
        "Gideon Jura",
        vec![LoyaltyAbility {
            variable: None,
            delta: 0,
            effect: None,
            instructions: vec![
                Instruction::ContinuousEffect {
                    selection: continuous::Selection::Source,
                    changes: vec![
                        layers::Change::AddTypesAndSubtypes {
                            types: [CardType::Creature].into(),
                            subtypes: ["Human".into(), "Soldier".into()].into(),
                        },
                        layers::Change::BaseStats(6, 6),
                    ],
                    duration: continuous::Duration::UntilCleanup,
                },
                Instruction::PreventDamageToSourceUntilEndOfTurn,
            ],
        }],
    )
    .unwrap();
    d
}
fn act(g: &mut Game<'_>, ds: &mut Vec<Decision>, actor: Player, action: Action) {
    g.act(actor, &action).unwrap();
    ds.push(Decision { actor, action });
}
fn passes(g: &mut Game<'_>, ds: &mut Vec<Decision>) {
    for _ in 0..2 {
        let a = g.decision_actor().unwrap();
        act(g, ds, a, Action::Pass);
    }
}
#[test]
fn m05_gideon_bypass_both_seats_observations_replay_and_integrity() {
    for seat in [Player::One, Player::Two] {
        for bypass in [false, true] {
            let d = definitions();
            let mut objects = vec![
                SetupObject {
                    card: "Gideon Jura".into(),
                    owner: seat,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Mountain".into(),
                    owner: seat,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "Lightning Bolt".into(),
                    owner: seat,
                    zone: Zone::Hand,
                },
            ];
            if bypass {
                objects.push(SetupObject {
                    card: "Leyline of Punishment".into(),
                    owner: seat,
                    zone: Zone::Battlefield,
                });
            }
            for owner in [Player::One, Player::Two] {
                for _ in 0..2 {
                    objects.push(SetupObject {
                        card: "Mountain".into(),
                        owner,
                        zone: Zone::Library,
                    });
                }
            }
            let setup = Setup {
                active: seat,
                life: [20; 2],
                objects,
            };
            let mut g = Game::with_turns(&d, &setup).unwrap();
            let mut decisions = vec![];
            let mut points = vec![0];
            act(
                &mut g,
                &mut decisions,
                seat,
                Action::ActivateLoyalty {
                    source: ObjectId(1),
                    ability: 0,
                    target: None,
                },
            );
            passes(&mut g, &mut decisions);
            points.push(decisions.len());
            assert_eq!(g.observe(seat).damage_prevention.len(), 1);
            // Match the original's postcombat Bolt timing using ordinary phase actions.
            for _ in 0..60 {
                if g.observe(seat).turn.as_ref().unwrap().step == Step::PostcombatMain {
                    break;
                }
                let a = g.decision_actor().unwrap();
                let action = match g.turn_prompt(a).unwrap() {
                    Some(TurnPrompt::Attackers(_)) => {
                        Action::DeclareAttackers { attackers: vec![] }
                    }
                    Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
                    Some(TurnPrompt::CombatDamage(_)) => Action::AssignCombatDamage {
                        assignments: vec![],
                    },
                    Some(p) => panic!("unexpected {p:?}"),
                    None => Action::Pass,
                };
                act(&mut g, &mut decisions, a, action);
            }
            act(
                &mut g,
                &mut decisions,
                seat,
                Action::TapForMana {
                    source: ObjectId(2),
                },
            );
            act(
                &mut g,
                &mut decisions,
                seat,
                Action::Cast {
                    spell: ObjectId(3),
                    target: Target::Object(ObjectId(1)),
                    payment: [0, 0, 0, 1, 0, 0],
                },
            );
            passes(&mut g, &mut decisions);
            points.push(decisions.len());
            for viewer in [Player::One, Player::Two] {
                let v = g.observe(viewer);
                let c = v
                    .creatures
                    .iter()
                    .find(|c| c.object == ObjectId(1))
                    .unwrap();
                assert_eq!(c.damage, if bypass { 3 } else { 0 });
                assert_eq!(
                    v.state
                        .public_objects
                        .iter()
                        .find(|o| o.id == ObjectId(1))
                        .unwrap()
                        .counters[&CounterKind::Loyalty],
                    if bypass { 3 } else { 6 }
                );
            }
            // Continue through cleanup; prevention and animation expire together.
            for _ in 0..60 {
                if g.observe(seat).turn.as_ref().unwrap().number == 2 {
                    break;
                }
                let a = g.decision_actor().unwrap();
                act(&mut g, &mut decisions, a, Action::Pass);
            }
            assert!(g.observe(seat).damage_prevention.is_empty());
            points.push(decisions.len());
            let case = Case {
                schema: 5,
                flow: Flow::Turns,
                name: format!("m05-{seat:?}-{bypass}"),
                source: Source {
                    engine: "authored-bounded-companion".into(),
                    revision: "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8".into(),
                    file: "GideonTest.java".into(),
                    method: "testGideonJuraNoPrevention".into(),
                    license: "MIT".into(),
                },
                setup: Some(setup),
                opening: None,
                random_outcomes: vec![],
                decisions,
                assertions: vec![rules::Expected {
                    checkpoint: points[3],
                    life: [20; 2],
                    stack_size: 0,
                    progress: Progress::Active,
                    step: None,
                    creatures: None,
                    hand_sizes: None,
                    library_sizes: None,
                }],
            };
            let r = rules::execute(&case, &d).unwrap();
            rules::verify(&r, &d).unwrap();
            for side in 0..2 {
                let mut bad = r.clone();
                bad.checkpoints[points[2]].observations[side]
                    .damage_prevention
                    .clear();
                assert!(rules::verify(&bad, &d).is_err());
            }
            let mut old = r.clone();
            old.schema = 43;
            assert!(rules::verify(&old, &d).is_err());
            if let Some(out) = std::env::var_os("MAGIC_M05_OUTPUT") {
                let out = std::path::PathBuf::from(out);
                std::fs::create_dir_all(&out).unwrap();
                std::fs::write(
                    out.join(format!("{seat:?}-{bypass}.json")),
                    serde_json::to_vec_pretty(&r).unwrap(),
                )
                .unwrap();
                std::fs::write(
                    out.join(format!("{seat:?}-{bypass}-points.json")),
                    serde_json::to_vec(&points).unwrap(),
                )
                .unwrap();
            }
        }
    }
}

fn verify_actions(d: &Definitions, setup: Setup, ds: Vec<Decision>, life: [i32; 2]) {
    let count = ds.len();
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: "m05-authored-interaction".into(),
        source: Source {
            engine: "authored".into(),
            revision: "m05-batch1".into(),
            file: "m05_prevention.rs".into(),
            method: "verify_actions".into(),
            license: "project".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        decisions: ds,
        assertions: vec![rules::Expected {
            checkpoint: count,
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: None,
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
    };
    let r = rules::execute(&case, d).unwrap();
    rules::verify(&r, d).unwrap();
}
fn protected() -> Definition {
    Definition::Creature {
        cost: ManaCost::default(),
        additional_types: Default::default(),
        stats: Stats::Fixed {
            power: 2,
            toughness: 2,
        },
        keywords: Default::default(),
        abilities: CreatureAbilities {
            static_abilities: [StaticAbility::PreventDamageFromColor(Color::Red)].into(),
            ..Default::default()
        },
    }
}
#[test]
fn m05_current_source_color_and_static_ability_removal() {
    for blue in [false, true] {
        let mut d = Definitions::from([
            ("protected".into(), protected()),
            (
                "damage".into(),
                Definition::Instant {
                    cost: ManaCost::default(),
                    effect: Effect::Damage { amount: 1 },
                },
            ),
            (
                "remove".into(),
                Definition::TargetedSpell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    effect: Effect::ChangeCharacteristics {
                        target_type: Some(CardType::Creature),
                        changes: vec![layers::Change::RemoveAbilities],
                        duration: continuous::Duration::UntilCleanup,
                    },
                },
            ),
            (
                "color".into(),
                Definition::Enchantment {
                    cost: ManaCost::default(),
                    static_abilities: Default::default(),
                    enter_triggers: vec![],
                    cast_triggers: vec![],
                },
            ),
        ]);
        d.set_color_indicator("damage", [Color::Red].into())
            .unwrap();
        if blue {
            d.set_continuous_effects(
                "color",
                vec![continuous::StaticEffect {
                    selection: continuous::Selection::Matching {
                        zone: Zone::Stack,
                        card_type: Some(CardType::Instant),
                        color: None,
                        controller: None,
                    },
                    changes: vec![layers::Change::Colors([Color::Blue].into())],
                }],
            )
            .unwrap();
        }
        let setup = Setup {
            active: Player::One,
            life: [20; 2],
            objects: [
                ("protected", Zone::Battlefield),
                ("color", Zone::Battlefield),
                ("damage", Zone::Hand),
                ("remove", Zone::Hand),
                ("damage", Zone::Hand),
            ]
            .into_iter()
            .map(|(card, zone)| SetupObject {
                card: card.into(),
                owner: Player::One,
                zone,
            })
            .collect(),
        };
        let mut g = Game::with_turns(&d, &setup).unwrap();
        let mut ds = vec![];
        for id in [3, 4, 5] {
            act(
                &mut g,
                &mut ds,
                Player::One,
                Action::Cast {
                    spell: ObjectId(id),
                    target: Target::Object(ObjectId(1)),
                    payment: [0; 6],
                },
            );
            passes(&mut g, &mut ds);
            if id == 3 {
                assert_eq!(g.observe(Player::One).creatures[0].damage, u32::from(blue));
            }
        }
        let v = g.observe(Player::One);
        if blue {
            assert!(v.creatures.is_empty());
        } else {
            assert_eq!(v.creatures[0].damage, 1);
        }
        verify_actions(&d, setup, ds, [20; 2]);
    }
}
#[test]
fn m05_prevented_combat_has_no_lifelink_or_deathtouch() {
    let mut d = Definitions::from([
        ("protected".into(), protected()),
        (
            "attacker".into(),
            Definition::Creature {
                cost: ManaCost::default(),
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
                keywords: [Keyword::Lifelink, Keyword::Deathtouch].into(),
                abilities: Default::default(),
            },
        ),
    ]);
    d.set_color_indicator("attacker", [Color::Red].into())
        .unwrap();
    let setup = Setup {
        active: Player::One,
        life: [20; 2],
        objects: vec![
            SetupObject {
                card: "attacker".into(),
                owner: Player::One,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "protected".into(),
                owner: Player::Two,
                zone: Zone::Battlefield,
            },
        ],
    };
    let mut g = Game::with_turns(&d, &setup).unwrap();
    let mut ds = vec![];
    let mut assigned = false;
    for _ in 0..80 {
        let actor = g.decision_actor().unwrap();
        let action = match g.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(_)) => Action::DeclareAttackers {
                attackers: vec![ObjectId(1)],
            },
            Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers {
                blocks: vec![Block {
                    blocker: ObjectId(2),
                    attacker: ObjectId(1),
                }],
            },
            Some(TurnPrompt::CombatDamage(p)) => {
                assigned = true;
                Action::AssignCombatDamage {
                    assignments: p
                        .sources
                        .into_iter()
                        .map(|s| DamageAssignment {
                            source: s.source,
                            damage: vec![DamagePortion {
                                recipient: s.recipients[0],
                                amount: s.power,
                            }],
                        })
                        .collect(),
                }
            }
            Some(p) => panic!("unexpected {p:?}"),
            None => Action::Pass,
        };
        act(&mut g, &mut ds, actor, action);
        if assigned && g.observe(Player::One).creatures.len() == 1 {
            break;
        }
    }
    let v = g.observe(Player::One);
    assert_eq!(v.state.life, [20; 2]);
    assert_eq!(v.creatures.len(), 1);
    assert_eq!(v.creatures[0].object, ObjectId(2));
    assert_eq!(v.creatures[0].damage, 0);
    verify_actions(&d, setup, ds, [20; 2]);
}

#[test]
fn m05_loss_checks_wait_for_resolution_and_price_is_simultaneous() {
    for rescue in [false, true] {
        let d = Definitions::from([
            (
                "sequence".into(),
                Definition::Spell {
                    cost: ManaCost::default(),
                    timing: SpellTiming::Instant,
                    instructions: if rescue {
                        vec![
                            Instruction::LoseLife { amount: 2 },
                            Instruction::GainLife { amount: 2 },
                        ]
                    } else {
                        vec![Instruction::DamageEachPlayerForNonbasicLands { amount_per_land: 2 }]
                    },
                },
            ),
            (
                "dual".into(),
                Definition::TypedLand {
                    types: [BasicLandType::Island, BasicLandType::Mountain].into(),
                    life_for_untapped: None,
                },
            ),
        ]);
        let setup = Setup {
            active: Player::One,
            life: [1; 2],
            objects: vec![
                SetupObject {
                    card: "sequence".into(),
                    owner: Player::One,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "dual".into(),
                    owner: Player::One,
                    zone: Zone::Battlefield,
                },
                SetupObject {
                    card: "dual".into(),
                    owner: Player::Two,
                    zone: Zone::Battlefield,
                },
            ],
        };
        let mut g = Game::with_turns(&d, &setup).unwrap();
        let mut ds = vec![];
        act(
            &mut g,
            &mut ds,
            Player::One,
            Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        );
        passes(&mut g, &mut ds);
        let v = g.observe(Player::One);
        assert_eq!(
            v.progress,
            if rescue {
                Progress::Active
            } else {
                Progress::Draw
            }
        );
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: "m05-loss-timing".into(),
            source: Source {
                engine: "authored".into(),
                revision: "m05-batch1".into(),
                file: "m05_prevention.rs".into(),
                method: "loss_checks".into(),
                license: "project".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![rules::Expected {
                checkpoint: ds.len(),
                life: if rescue { [1; 2] } else { [-1; 2] },
                progress: v.progress,
                stack_size: 0,
                step: None,
                creatures: None,
                hand_sizes: None,
                library_sizes: None,
            }],
            decisions: ds,
        };
        let r = rules::execute(&case, &d).unwrap();
        rules::verify(&r, &d).unwrap();
    }
}
