use super::*;
use Player::{One as A, Two as B};

const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];
const RED: [u16; 6] = [0, 0, 0, 1, 0, 0];

fn generic(n: u16) -> ManaCost {
    ManaCost {
        generic: n,
        ..Default::default()
    }
}

fn exact(required: [u16; 6]) -> ManaCost {
    ManaCost {
        required,
        ..Default::default()
    }
}

fn game<'a>(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|&(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
        },
    )
    .unwrap()
}

fn artifact(ability: Option<ManaAbility>, rules: BTreeSet<StaticAbility>) -> Definition {
    Definition::Artifact {
        cost: ManaCost::default(),
        ability: None,
        mana_ability: ability,
        enter_triggers: vec![],
        static_abilities: rules,
    }
}

fn creature() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 2,
            toughness: 2,
        },
        keywords: Default::default(),
        abilities: Default::default(),
    }
}

fn tap(source: u64, mana: Mana) -> ManaUse {
    ManaUse {
        source: ObjectId(source),
        mana,
    }
}

fn funded(action: Action, abilities: &[ManaUse]) -> Action {
    Action::PayWithManaAbilities {
        action: Box::new(action),
        abilities: abilities.to_vec(),
    }
}

fn pass_pair(game: &mut Game<'_>) {
    for _ in 0..2 {
        game.act(game.decision_actor().unwrap(), &Action::Pass)
            .unwrap();
    }
}

#[test]
fn alternative_tax_locks_before_funding_and_the_tapped_land_returns_to_its_owner() {
    let mut defs = Definitions::from([
        (
            "Metered Crucible".into(),
            artifact(
                Some(ManaAbility {
                    choices: vec![Mana::Colorless],
                    amount: 1,
                    cost: ManaActivationCost::TapSacrifice,
                    damage_controller: 0,
                }),
                [StaticAbility::NamedCardRules {
                    spell_tax: 2,
                    disable_nonmana: false,
                }]
                .into(),
            ),
        ),
        (
            "Silt Junction".into(),
            Definition::TypedLand {
                types: [BasicLandType::Island, BasicLandType::Mountain].into(),
                life_for_untapped: None,
            },
        ),
        (
            "Rising Sluice".into(),
            Definition::AlternativeInstant {
                cost: exact([0, 3, 0, 0, 0, 0]),
                effect: Effect::Damage { amount: 1 },
                alternative: AlternativeCost::ReturnLand {
                    land_type: BasicLandType::Island,
                },
            },
        ),
    ]);
    defs.set_nameable_cards(["Rising Sluice".to_owned()]);
    let mut g = game(
        &defs,
        &[
            ("Metered Crucible", A, Zone::Hand),
            ("Silt Junction", B, Zone::Battlefield),
            ("Rising Sluice", A, Zone::Hand),
        ],
    );
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass_pair(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::NameCard {
                name: "Rising Sluice".into(),
            },
        },
    )
    .unwrap();
    g.snapshot
        .state
        .objects
        .get_mut(&ObjectId(2))
        .unwrap()
        .controller = A;
    let action = |payment| Action::CastPaid {
        spell: ObjectId(3),
        target: Target::Player(B),
        payment: CastPayment::AlternativeAndMana {
            alternative: AlternativePayment::ReturnLand { land: ObjectId(2) },
            payment,
        },
    };
    let uses = [tap(5, Mana::Colorless), tap(2, Mana::Red)];
    let before = g.snapshot.clone();
    let draft = g.mana_payment_prompt(A, &action([0; 6]), &[]).unwrap();
    assert_eq!(draft.cost, generic(2));
    assert_eq!(draft.mana_sources[0].choices, [Mana::Blue, Mana::Red]);
    let draft = g.mana_payment_prompt(A, &action([0; 6]), &uses).unwrap();
    assert_eq!(draft.cost, generic(2));
    assert_eq!(draft.available, [0, 0, 0, 1, 0, 1]);
    assert!(draft.mana_sources.is_empty());
    assert_eq!(g.snapshot, before);
    assert_eq!(
        g.act(A, &funded(action([0; 6]), &uses)),
        Err(Error::Payment)
    );
    assert_eq!(g.snapshot, before);
    g.act(A, &funded(action(draft.available), &uses)).unwrap();
    assert_eq!(g.snapshot.mana[0], [0; 6]);
    assert_eq!(g.observe(B).state.own_hand[0].card, "Silt Junction");
    assert!(g.observe(A).state.own_hand.is_empty());
    assert!(g.observe(A).named_card_restrictions.is_empty());
    assert_eq!(g.snapshot.stack.len(), 1);
}

#[test]
fn life_payment_is_checked_after_funding_and_last_life_is_legal() {
    let restriction = artifact(None, [StaticAbility::PlayersCantPayLife].into());
    let defs = Definitions::from([
        ("Still Meter".into(), restriction),
        (
            "Spark Vat".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Blue],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 1,
                },
            },
        ),
        (
            "Blue Voucher".into(),
            Definition::AlternativeInstant {
                cost: exact(BLUE),
                effect: Effect::Damage { amount: 1 },
                alternative: AlternativeCost::PayLifeAndExile {
                    life: 1,
                    color: Color::Blue,
                },
            },
        ),
    ]);
    let setup = [
        ("Spark Vat", A, Zone::Battlefield),
        ("Blue Voucher", A, Zone::Hand),
        ("Blue Voucher", A, Zone::Hand),
        ("Still Meter", B, Zone::Battlefield),
    ];
    let cast = |payment| Action::CastPaid {
        spell: ObjectId(2),
        target: Target::Player(B),
        payment,
    };
    let alternate = |card| {
        cast(CastPayment::Alternative(AlternativePayment::ExileCard {
            card: ObjectId(card),
        }))
    };
    let mut locked = game(&defs, &setup);
    let before = locked.snapshot.clone();
    assert_eq!(locked.act(A, &alternate(3)), Err(Error::Payment));
    assert_eq!(locked.snapshot, before);
    locked
        .act(
            A,
            &funded(cast(CastPayment::Mana(BLUE)), &[tap(1, Mana::Blue)]),
        )
        .unwrap();
    assert_eq!(locked.snapshot.state.life[0], 19);

    let mut last_life = game(&defs, &setup[..3]);
    last_life.snapshot.state.life[0] = 1;
    let before = last_life.snapshot.clone();
    assert_eq!(last_life.act(A, &alternate(2)), Err(Error::Payment));
    assert_eq!(last_life.snapshot, before);
    last_life.act(A, &alternate(3)).unwrap();
    assert_eq!(last_life.snapshot.progress, Progress::Winner(B));
    assert_eq!(last_life.snapshot.stack.len(), 1);

    // A Phyrexian announcement still owes life after this source's damage.
    let mut defs = defs;
    defs.insert(
        "Pressure Valve".into(),
        Definition::Instant {
            cost: ManaCost {
                phyrexian: [0, 1, 0, 0, 0],
                ..generic(1)
            },
            effect: Effect::Damage { amount: 1 },
        },
    );
    let phyrexian = cast(CastPayment::Phyrexian {
        life_symbols: [0, 1, 0, 0, 0],
        payment: BLUE,
    });
    for starting_life in [2, 3] {
        let mut g = game(&defs, &[setup[0], ("Pressure Valve", A, Zone::Hand)]);
        g.snapshot.state.life[0] = starting_life;
        let before = g.snapshot.clone();
        let attempt = funded(phyrexian.clone(), &[tap(1, Mana::Blue)]);
        if starting_life == 2 {
            assert_eq!(g.act(A, &attempt), Err(Error::Payment));
            assert_eq!(g.snapshot, before);
        } else {
            g.act(A, &attempt).unwrap();
            assert_eq!(g.snapshot.progress, Progress::Winner(B));
        }
    }
}

#[test]
fn compound_activation_rejects_double_spending_and_marks_cost_replacement() {
    let mut defs = Definitions::from([
        (
            "Furnace Lever".into(),
            Definition::BasicLand { mana: Mana::Red },
        ),
        (
            "Ash Wick".into(),
            Definition::ManaLand {
                ability: ManaAbility {
                    choices: vec![Mana::Red],
                    amount: 1,
                    cost: ManaActivationCost::TapSacrifice,
                    damage_controller: 0,
                },
            },
        ),
        ("Ash Sieve".into(), artifact(None, BTreeSet::new())),
        (
            "Passing Ember".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 1 },
            },
        ),
    ]);
    defs.set_sacrifice_ability(
        "Furnace Lever",
        SacrificeAbility {
            tap: true,
            sacrifice_source: false,
            cost: exact(RED),
            subtype: "Wick".into(),
            instructions: vec![Instruction::GainLife { amount: 2 }],
        },
    )
    .unwrap();
    defs.set_graveyard_replacements(
        "Ash Sieve",
        vec![GraveyardReplacement {
            counter: None,
            player: ReplacementPlayer::Any,
            include_tokens: false,
        }],
    )
    .unwrap();
    let mut g = game(
        &defs,
        &[
            ("Furnace Lever", A, Zone::Battlefield),
            ("Ash Wick", A, Zone::Battlefield),
            ("Ash Sieve", B, Zone::Battlefield),
            ("Ash Sieve", B, Zone::Battlefield),
            ("Furnace Lever", A, Zone::Battlefield),
            ("Passing Ember", A, Zone::Hand),
            ("Ash Wick", A, Zone::Battlefield),
        ],
    );
    g.snapshot
        .state
        .objects
        .get_mut(&ObjectId(2))
        .unwrap()
        .added_subtypes
        .insert("Wick".into());
    let activate = Action::ActivateSacrifice {
        source: ObjectId(1),
        sacrifice: ObjectId(2),
        payment: RED,
    };
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(A, &funded(activate.clone(), &[tap(1, Mana::Red)])),
        Err(Error::IllegalObject)
    );
    assert_eq!(
        g.act(A, &funded(activate.clone(), &[tap(2, Mana::Red)])),
        Err(Error::IllegalObject)
    );
    // One choice during funding and a second during the compound cost would
    // need a larger proof. Reject the entire action before opening either.
    assert!(matches!(
        g.act(A, &funded(activate.clone(), &[tap(7, Mana::Red)])),
        Err(Error::Unsupported(_))
    ));
    assert_eq!(g.snapshot, before);
    let mut one_replacement = Game {
        definitions: &defs,
        snapshot: before.clone(),
    };
    one_replacement.snapshot.state.objects.remove(&ObjectId(4));
    let single_before = one_replacement.snapshot.clone();
    assert_eq!(
        one_replacement.act(A, &funded(activate.clone(), &[tap(2, Mana::Red)])),
        Err(Error::IllegalObject)
    );
    assert_eq!(one_replacement.snapshot, single_before);

    let draft = g
        .mana_payment_prompt(A, &activate, &[tap(5, Mana::Red)])
        .unwrap();
    assert_eq!(draft.available, RED);
    assert_eq!(g.snapshot, before);
    g.act(A, &funded(activate, &[tap(5, Mana::Red)])).unwrap();
    let prompt = g.replacement_prompt(A).unwrap().unwrap();
    assert_eq!(prompt.cost, Some(ZoneCost::Sacrifice));
    // Submission has started the existing replacement workflow. The actor
    // cannot take priority or start another draft before the choice.
    assert!(g.snapshot.state.objects[&ObjectId(5)].tapped);
    let waiting = g.snapshot.clone();
    assert_eq!(g.act(A, &Action::Pass), Err(Error::PendingDecision));
    assert_eq!(g.snapshot, waiting);
    assert_eq!(g.snapshot.mana[0], [0; 6]);
    g.act(
        A,
        &Action::ChooseReplacement {
            effect: prompt.effects[0].id,
        },
    )
    .unwrap();
    assert!(g.snapshot.state.objects[&ObjectId(1)].tapped);
    assert!(g.snapshot.state.objects[&ObjectId(5)].tapped);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Ash Wick" && o.zone == Zone::Exile)
    );
    pass_pair(&mut g);
    assert_eq!(g.snapshot.state.life[0], 22);

    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(6),
            target: Target::Player(B),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass_pair(&mut g);
    assert_eq!(g.replacement_prompt(A).unwrap().unwrap().cost, None);
}

#[test]
fn equip_class_and_replicate_use_their_announced_costs() {
    let defs = Definitions::from([
        (
            "Cinder Basin".into(),
            Definition::BasicLand { mana: Mana::Red },
        ),
        ("Lantern Bearer".into(), creature()),
        (
            "Beacon Rig".into(),
            Definition::Equipment {
                cost: ManaCost::default(),
                equip_cost: generic(1),
                power: 1,
                toughness: 0,
                keywords: Default::default(),
                cast_triggers: vec![],
            },
        ),
        (
            "Beacon Lesson".into(),
            Definition::Class {
                cost: ManaCost::default(),
                enter_triggers: vec![],
                levels: vec![ClassLevel {
                    cost: generic(1),
                    on_gain: None,
                    cast_triggers: vec![],
                }],
            },
        ),
        (
            "Echo Cinder".into(),
            Definition::ReplicateSpell {
                cost: exact(RED),
                replicate: generic(1),
                timing: SpellTiming::Instant,
                effect: Effect::Damage { amount: 1 },
            },
        ),
    ]);
    let mut g = game(
        &defs,
        &[
            ("Beacon Rig", A, Zone::Battlefield),
            ("Lantern Bearer", A, Zone::Battlefield),
            ("Beacon Lesson", A, Zone::Battlefield),
            ("Cinder Basin", A, Zone::Battlefield),
            ("Cinder Basin", A, Zone::Battlefield),
            ("Cinder Basin", A, Zone::Battlefield),
            ("Cinder Basin", A, Zone::Battlefield),
            ("Cinder Basin", A, Zone::Battlefield),
            ("Echo Cinder", A, Zone::Hand),
        ],
    );
    let equip = Action::Equip {
        source: ObjectId(1),
        target: ObjectId(2),
        payment: RED,
    };
    let level = Action::GainClassLevel {
        source: ObjectId(3),
        payment: RED,
    };
    for (action, source) in [(equip, 4), (level, 5)] {
        assert_eq!(
            g.mana_payment_prompt(A, &action, &[]).unwrap().cost,
            generic(1)
        );
        g.act(A, &funded(action, &[tap(source, Mana::Red)]))
            .unwrap();
        pass_pair(&mut g);
    }
    assert_eq!(
        g.snapshot.state.objects[&ObjectId(1)].attached_to,
        Some(ObjectId(2))
    );
    assert_eq!(g.snapshot.state.objects[&ObjectId(3)].class_level, 2);
    let replicate = Action::CastReplicate {
        spell: ObjectId(9),
        target: Target::Player(B),
        times: 2,
        payment: [0, 0, 0, 3, 0, 0],
    };
    let sources = [tap(6, Mana::Red), tap(7, Mana::Red), tap(8, Mana::Red)];
    let before = g.snapshot.clone();
    assert_eq!(
        g.mana_payment_prompt(A, &replicate, &sources).unwrap().cost,
        ManaCost {
            generic: 2,
            ..exact(RED)
        }
    );
    assert_eq!(
        g.act(A, &funded(replicate.clone(), &sources[..2])),
        Err(Error::Payment)
    );
    assert_eq!(g.snapshot, before);
    g.act(A, &funded(replicate, &sources)).unwrap();
    assert!(matches!(
        g.snapshot.stack[0].kind,
        SpellKind::ReplicatedTargeted {
            replicate_count: 2,
            ..
        }
    ));
    assert!(matches!(
        g.snapshot.stack[1].kind,
        SpellKind::TriggeredAbility { .. }
    ));
}

#[test]
fn pitch_on_opposing_turn_and_divided_damage_keep_their_normal_cost_paths() {
    let defs = Definitions::from([
        (
            "Amber Well".into(),
            Definition::BasicLand { mana: Mana::Red },
        ),
        (
            "Rill Well".into(),
            Definition::BasicLand { mana: Mana::Blue },
        ),
        ("Workshop Guard".into(), creature()),
        (
            "Red Fraction".into(),
            Definition::DividedCreatureDamage {
                cost: exact(RED),
                timing: SpellTiming::Instant,
                amount: 2,
                minimum_targets: 1,
                alternative: Some(AlternativeCost::PayLifeAndExile {
                    life: 0,
                    color: Color::Red,
                }),
            },
        ),
        (
            "Closing Screen".into(),
            Definition::AlternativeInstant {
                cost: exact(BLUE),
                effect: Effect::Counter,
                alternative: AlternativeCost::ExileOnOpponentsTurn { color: Color::Blue },
            },
        ),
    ]);
    for alternate in [false, true] {
        let mut g = game(
            &defs,
            &[
                ("Amber Well", A, Zone::Battlefield),
                ("Rill Well", B, Zone::Battlefield),
                ("Workshop Guard", B, Zone::Battlefield),
                ("Red Fraction", A, Zone::Hand),
                ("Red Fraction", A, Zone::Hand),
                ("Closing Screen", B, Zone::Hand),
                ("Closing Screen", B, Zone::Hand),
            ],
        );
        let divided = Action::CastDividedDamage {
            spell: ObjectId(4),
            assignments: vec![DamageAllocation {
                target: ObjectId(3),
                amount: 2,
            }],
            payment: if alternate {
                CastPayment::Alternative(AlternativePayment::ExileCard { card: ObjectId(5) })
            } else {
                CastPayment::Mana(RED)
            },
        };
        let cast = if alternate {
            divided
        } else {
            funded(divided, &[tap(1, Mana::Red)])
        };
        g.act(A, &cast).unwrap();
        let target = Target::Object(g.snapshot.stack[0].object);
        g.act(A, &Action::Pass).unwrap();
        let counter = if alternate {
            Action::CastAlternative {
                spell: ObjectId(6),
                target,
                alternative: AlternativePayment::ExileCard { card: ObjectId(7) },
            }
        } else {
            funded(
                Action::Cast {
                    spell: ObjectId(6),
                    target,
                    payment: BLUE,
                },
                &[tap(2, Mana::Blue)],
            )
        };
        g.act(B, &counter).unwrap();
        pass_pair(&mut g);
        assert!(g.snapshot.stack.is_empty());
        assert_eq!(
            g.snapshot.state.objects[&ObjectId(3)].zone,
            Zone::Battlefield
        );
        assert_eq!(g.snapshot.state.life, [20; 2]);
        assert_eq!(g.snapshot.state.objects[&ObjectId(1)].tapped, !alternate);
        assert_eq!(g.snapshot.state.objects[&ObjectId(2)].tapped, !alternate);
        for seat in [A, B] {
            let view = g.observe(seat);
            assert_eq!(view.state.own_hand.len(), usize::from(!alternate));
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.zone == Zone::Exile && o.owner == seat)
                    .count(),
                usize::from(alternate)
            );
        }
    }
}

#[test]
fn staged_mana_damage_can_be_prevented_or_redirected_before_payment_commits() {
    use prevention::{DamageReplacement, DamageReplacementKind};

    let defs = Definitions::from([
        (
            "Ember Generator".into(),
            artifact(
                Some(ManaAbility {
                    choices: vec![Mana::Red],
                    amount: 1,
                    cost: ManaActivationCost::Tap,
                    damage_controller: 1,
                }),
                Default::default(),
            ),
        ),
        (
            "Ember Test Spell".into(),
            Definition::Instant {
                cost: exact(RED),
                effect: Effect::Damage { amount: 1 },
            },
        ),
    ]);
    for (choice, expected_life) in [(0, [20, 20]), (1, [20, 19])] {
        let mut game = game(
            &defs,
            &[
                ("Ember Generator", A, Zone::Battlefield),
                ("Ember Test Spell", A, Zone::Hand),
            ],
        );
        game.snapshot.damage_replacements = [
            DamageReplacementKind::Shield {
                remaining: 1,
                from_colors: None,
            },
            DamageReplacementKind::Redirect {
                to: Target::Player(B),
            },
        ]
        .into_iter()
        .map(|kind| DamageReplacement {
            target: Target::Player(A),
            source: ObjectId(1),
            source_card: "Ember Generator".into(),
            kind,
        })
        .collect();
        let cast = Action::Cast {
            spell: ObjectId(2),
            target: Target::Player(B),
            payment: RED,
        };
        let abilities = [tap(1, Mana::Red)];
        let before = game.snapshot.clone();
        let views = [game.observe(A), game.observe(B)];
        assert_eq!(
            game.mana_payment_prompt(A, &cast, &abilities)
                .unwrap()
                .available,
            RED
        );
        assert_eq!(game.snapshot, before);
        game.act(A, &funded(cast, &abilities)).unwrap();
        let prompt = game.replacement_prompt(A).unwrap().unwrap();
        assert!(matches!(
            prompt.event,
            ReplacementEvent::Damage { damage } if damage.source == ObjectId(1)
        ));
        assert_eq!(prompt.cost, None);
        assert_eq!(game.replacement_prompt(B), Err(Error::Priority));
        assert_eq!([game.observe(A), game.observe(B)], views);
        let answer = Action::ChooseReplacement {
            effect: prompt.effects[choice].id,
        };
        let waiting = game.snapshot.clone();
        assert_eq!(game.act(B, &answer), Err(Error::Priority));
        assert_eq!(game.snapshot, waiting);
        game.act(A, &answer).unwrap();
        let view = game.observe(A);
        assert_eq!(view.state.life, expected_life);
        assert_eq!(view.mana[0], [0; 6]);
        assert_eq!(view.stack.len(), 1);
        assert!(game.snapshot.state.objects[&ObjectId(1)].tapped);
        assert!(game.replacement_prompt(A).unwrap().is_none());
    }
}
