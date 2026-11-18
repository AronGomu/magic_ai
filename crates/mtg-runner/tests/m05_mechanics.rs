use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};

#[test]
fn host_resumes_a_sacrifice_cost_then_damage_and_checks_loss_once() {
    let mut defs = Definitions::from([(
        "Volatile Spring".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Colorless],
                amount: 2,
                cost: ManaActivationCost::TapSacrifice,
                damage_controller: 2,
            },
        },
    )]);
    let mut objects = vec![SetupObject {
        card: "Volatile Spring".into(),
        owner: B,
        zone: Zone::Battlefield,
    }];
    for card in ["Echo Coil", "Echo Frame"] {
        defs.insert(
            card.into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::DoubleDamage].into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        );
        defs.set_graveyard_replacements(
            card,
            vec![GraveyardReplacement {
                counter: None,
                player: ReplacementPlayer::Opponent,
                include_tokens: false,
            }],
        )
        .unwrap();
        objects.push(SetupObject {
            card: card.into(),
            owner: A,
            zone: Zone::Battlefield,
        });
    }
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: B,
            life: [20, 8],
            objects,
        },
    )
    .unwrap();
    game.act(
        B,
        &Action::TapLand {
            source: ObjectId(1),
            mana: Mana::Colorless,
        },
    )
    .unwrap();
    let first = game.replacement_prompt(B).unwrap().unwrap();
    assert_eq!(
        first.event,
        ReplacementEvent::Zone {
            object: ObjectId(1),
            from: Zone::Battlefield,
            destination: Zone::Graveyard,
        }
    );
    assert_eq!(game.observe(B).mana[B.index()], [0; 6]);

    let mut bot = GeneralistPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 100 };
    let choice = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(choice.actor, B);
    assert_eq!(
        choice.action,
        Action::ChooseReplacement {
            effect: first.effects[0].id
        }
    );

    let second = game.replacement_prompt(B).unwrap().unwrap();
    assert_eq!(
        second.event,
        ReplacementEvent::Damage {
            damage: DamageEvent {
                source: ObjectId(1),
                target: Target::Player(B),
                amount: 2
            },
        }
    );
    let choice = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(choice.actor, B);
    assert_eq!(
        choice.action,
        Action::ChooseReplacement {
            effect: second.effects[0].id
        }
    );
    for viewer in [A, B] {
        let view = game.observe(viewer);
        assert_eq!(view.progress, Progress::Winner(A));
        assert_eq!(view.state.life, [20, 0]);
        assert_eq!(view.mana[B.index()], [0, 0, 0, 0, 0, 2]);
        let lands: Vec<_> = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Volatile Spring")
            .collect();
        assert_eq!(lands.len(), 1);
        assert_eq!(lands[0].zone, Zone::Exile);
    }
}

#[test]
fn generalist_submits_shared_finite_shield_allocation() {
    let defs = Definitions::from([
        (
            "Training Scout".into(),
            Definition::Creature {
                cost: ManaCost::default(),
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 2,
                },
                keywords: Default::default(),
                abilities: Default::default(),
            },
        ),
        (
            "Canvas Ward".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::ReplaceDamageUntilEndOfTurn {
                    kind: DamageReplacementKind::Shield {
                        remaining: 3,
                        from_colors: None,
                    },
                },
            },
        ),
    ]);
    let setup = Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("Training Scout", Zone::Battlefield),
            ("Training Scout", Zone::Battlefield),
            ("Canvas Ward", Zone::Hand),
        ]
        .map(|(name, zone)| SetupObject {
            card: name.into(),
            owner: A,
            zone,
        })
        .to_vec(),
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    game.act(
        A,
        &Action::Cast {
            spell: ObjectId(3),
            target: Target::Player(B),
            payment: [0; 6],
        },
    )
    .unwrap();
    let mut policy = GeneralistPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 10_000 };
    // Explicitly pass each priority window and attack with both Scouts.
    for _ in 0..20 {
        if game.replacement_prompt(B).unwrap().is_some() {
            break;
        }
        let actor = game.decision_actor().unwrap();
        let recipient = Target::Player(B);
        let action = match game.turn_prompt(actor).unwrap() {
            Some(TurnPrompt::Attackers(_)) => Action::DeclareAttacks {
                attacks: [1, 2]
                    .map(|id| Attack {
                        attacker: ObjectId(id),
                        destination: recipient,
                    })
                    .to_vec(),
            },
            Some(TurnPrompt::Blockers(_)) => Action::DeclareBlockers { blocks: vec![] },
            Some(TurnPrompt::CombatDamage(prompt)) => Action::AssignCombatDamage {
                assignments: prompt
                    .sources
                    .iter()
                    .map(|source| DamageAssignment {
                        source: source.source,
                        damage: vec![DamagePortion {
                            recipient,
                            amount: source.power,
                        }],
                    })
                    .collect(),
            },
            other => {
                assert!(other.is_none());
                Action::Pass
            }
        };
        game.act(actor, &action).unwrap();
    }
    assert!(matches!(
        game.replacement_prompt(B).unwrap().unwrap().event,
        ReplacementEvent::DamageShield { .. }
    ));
    let choice = mtg_runner::policy_step(&mut game, &mut policy, &mut budget).unwrap();
    assert_eq!(choice.actor, B);
    assert_eq!(
        choice.action,
        Action::AllocateDamageShield {
            amounts: vec![2, 1]
        }
    );
    assert_eq!(game.observe(B).state.life, [20, 19]);
    assert!(game.observe(A).damage_replacements.is_empty());
}
