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

#[test]
fn host_resumes_a_fetch_entry_before_mandatory_shuffle_without_repaying() {
    let defs = Definitions::from([
        (
            "Chart".into(),
            Definition::FetchLand {
                types: [BasicLandType::Island].into(),
            },
        ),
        (
            "Islet".into(),
            Definition::TriggeredLand {
                types: [BasicLandType::Island].into(),
                enters_tapped: true,
                enter_triggers: vec![],
                enters_tapped_unless: None,
                untapped_triggers: vec![],
            },
        ),
        ("Marker".into(), Definition::BasicLand { mana: Mana::Red }),
        (
            "Bank".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::PermanentsEnterTapped {
                    card_type: Some(CardType::Land),
                    controller: EntryController::Opponent,
                }]
                .into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
    ]);
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: [
            ("Chart", A, Zone::Battlefield),
            ("Bank", B, Zone::Battlefield),
            ("Islet", A, Zone::Library),
            ("Marker", A, Zone::Library),
            ("Marker", A, Zone::Library),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    };
    let pending_fetch = |outcomes: &[u64]| {
        let mut game = Game::with_turns_and_random(&defs, &setup, outcomes).unwrap();
        game.act(
            A,
            &Action::ActivateFetch {
                source: ObjectId(1),
            },
        )
        .unwrap();
        game.act(A, &Action::Pass).unwrap();
        game.act(B, &Action::Pass).unwrap();
        game.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::SearchLand {
                    card: Some(ObjectId(3)),
                },
            },
        )
        .unwrap();
        game
    };
    let mut no_random = pending_fetch(&[]);
    let prompt = no_random.replacement_prompt(A).unwrap().unwrap();
    let before = no_random.snapshot().clone();
    assert!(matches!(
        no_random.act(
            A,
            &Action::ChooseReplacement {
                effect: prompt.effects[0].id
            }
        ),
        Err(Error::Random(_))
    ));
    assert_eq!(no_random.snapshot(), &before);
    let mut game = pending_fetch(&[0]);
    let pending = game.replacement_prompt(A).unwrap().unwrap();
    assert_eq!(pending.effects.len(), 2);
    assert_eq!(game.observe(A).state.life[0], 19);
    assert_eq!(game.observe(A).state.library_sizes[0], 3);
    let mut bot = GeneralistPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 100 };
    let step = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(step.actor, A);
    assert_eq!(
        step.action,
        Action::ChooseReplacement {
            effect: pending.effects[0].id
        }
    );
    let view = game.observe(B);
    assert_eq!(view.state.life[0], 19);
    assert_eq!(view.state.library_sizes[0], 2);
    assert_eq!(view.turn.unwrap().lands_played, 0);
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Islet" && o.tapped && o.zone == Zone::Battlefield)
    );
}

#[test]
fn policy_host_orders_then_declines_an_optional_draw_before_mandatory_redirection() {
    let defs = Definitions::from([
        (
            "Archive Gate".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::MayReplaceDraw {
                    player: DrawPlayer::Any,
                    replacement: DrawReplacement::Skip,
                }]
                .into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        (
            "Archive Rival".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: [StaticAbility::ReplaceDraw {
                    player: DrawPlayer::Opponent,
                    replacement: DrawReplacement::DrawForController {
                        except_first_in_own_draw_step: false,
                    },
                }]
                .into(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        (
            "Request".into(),
            Definition::Spell {
                timing: SpellTiming::Instant,
                cost: ManaCost::default(),
                instructions: vec![Instruction::Draw { count: 1 }],
            },
        ),
        (
            "Filed Note".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
    ]);
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects: [
                ("Archive Gate", A, Zone::Battlefield),
                ("Archive Rival", B, Zone::Battlefield),
                ("Request", A, Zone::Hand),
                ("Filed Note", B, Zone::Library),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        },
    )
    .unwrap();
    game.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    for _ in 0..2 {
        game.act(game.decision_actor().unwrap(), &Action::Pass)
            .unwrap();
    }
    let prompt = game.replacement_prompt(A).unwrap().unwrap();
    let effect = prompt.effects[0].id;
    let mut bot = GeneralistPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 100 };
    let order = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(order.action, Action::ChooseReplacement { effect });
    let decline = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(decline.actor, A);
    assert_eq!(
        decline.action,
        Action::ConfirmReplacement {
            effect,
            accept: false
        }
    );
    assert!(game.replacement_prompt(B).unwrap().is_none());
    assert_eq!(game.observe(B).state.own_hand[0].card, "Filed Note");
    assert!(
        !serde_json::to_string(&game.observe(A))
            .unwrap()
            .contains("Filed Note")
    );
}

#[test]
fn generalist_declines_an_entry_copy_through_the_shared_prompt() {
    let defs = Definitions::from([
        (
            "Survey Plate".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: [StaticAbility::MayEnterAsCopy {
                    template_type: CardType::Creature,
                }]
                .into(),
                ability: None,
            },
        ),
        (
            "Shore Crawler".into(),
            Definition::Creature {
                additional_types: Default::default(),
                abilities: Default::default(),
                cost: ManaCost::default(),
                keywords: Default::default(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 3,
                },
            },
        ),
    ]);
    let mut game = Game::with_turns(
        &defs,
        &Setup {
            active: B,
            life: [20; 2],
            objects: vec![
                SetupObject {
                    card: "Survey Plate".into(),
                    owner: B,
                    zone: Zone::Hand,
                },
                SetupObject {
                    card: "Shore Crawler".into(),
                    owner: A,
                    zone: Zone::Battlefield,
                },
            ],
        },
    )
    .unwrap();
    game.act(
        B,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    game.act(B, &Action::Pass).unwrap();
    game.act(A, &Action::Pass).unwrap();
    assert!(matches!(
        game.replacement_prompt(B).unwrap().unwrap().event,
        ReplacementEvent::EntryCopy { entry_copy, .. } if entry_copy == [ObjectId(2)]
    ));
    let mut bot = GeneralistPolicy::new(&defs);
    let mut budget = WorkBudget { remaining: 100 };
    let choice = mtg_runner::policy_step(&mut game, &mut bot, &mut budget).unwrap();
    assert_eq!(
        (choice.actor, choice.action),
        (B, Action::ChooseEntryCopy { template: None })
    );
    assert!(game.observe(A).state.public_objects.iter().any(|o| {
        o.card == "Survey Plate" && o.uncopied_face.is_none() && o.zone == Zone::Battlefield
    }));
}
