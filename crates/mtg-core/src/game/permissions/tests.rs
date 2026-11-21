use super::*;
use crate::CounterKind::Void;
use Player::{One as A, Two as B};

fn creature(keywords: &[Keyword]) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost {
            generic: 5,
            ..Default::default()
        },
        stats: Stats::Fixed {
            power: 3,
            toughness: 3,
        },
        keywords: keywords.iter().copied().collect(),
        abilities: Default::default(),
    }
}
fn defs() -> Definitions {
    let expensive = ManaCost {
        required: [0, 0, 0, 1, 0, 0],
        generic: 4,
        ..Default::default()
    };
    let mut d = Definitions::from([
        ("land".into(), Definition::BasicLand { mana: Mana::Red }),
        ("creature".into(), creature(&[])),
        ("source".into(), creature(&[Keyword::Shadow])),
        (
            "instant".into(),
            Definition::Instant {
                cost: expensive.clone(),
                effect: Effect::Damage { amount: 1 },
            },
        ),
        (
            "sorcery".into(),
            Definition::Spell {
                cost: expensive.clone(),
                timing: SpellTiming::Sorcery,
                instructions: vec![Instruction::GainLife { amount: 1 }],
            },
        ),
        (
            "modal".into(),
            Definition::ModalSpell {
                cost: expensive.clone(),
                timing: SpellTiming::Instant,
                modes: vec![Effect::Damage { amount: 1 }],
            },
        ),
        (
            "divided".into(),
            Definition::DividedCreatureDamage {
                cost: expensive.clone(),
                timing: SpellTiming::Instant,
                amount: 1,
                minimum_targets: 1,
                alternative: Some(AlternativeCost::PayLifeAndExile {
                    life: 1,
                    color: Color::Red,
                }),
            },
        ),
        (
            "replicate".into(),
            Definition::ReplicateSpell {
                cost: expensive.clone(),
                timing: SpellTiming::Instant,
                effect: Effect::Damage { amount: 1 },
                replicate: ManaCost {
                    generic: 1,
                    ..Default::default()
                },
            },
        ),
        (
            "alternative".into(),
            Definition::AlternativeInstant {
                cost: expensive,
                effect: Effect::Damage { amount: 1 },
                alternative: AlternativeCost::PayLifeAndExile {
                    life: 1,
                    color: Color::Red,
                },
            },
        ),
        (
            "phyrexian".into(),
            Definition::Instant {
                cost: ManaCost {
                    phyrexian: [0, 0, 1, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 1 },
            },
        ),
        (
            "enchantment".into(),
            Definition::Enchantment {
                cost: ManaCost {
                    generic: 5,
                    ..Default::default()
                },
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
    ]);
    d.set_sacrifice_ability(
        "source",
        SacrificeAbility {
            tap: true,
            sacrifice_source: true,
            cost: ManaCost::default(),
            subtype: String::new(),
            instructions: vec![Instruction::ChooseExiledForFreePlay { counter: Void }],
        },
    )
    .unwrap();
    d.set_graveyard_replacements(
        "source",
        vec![GraveyardReplacement {
            player: ReplacementPlayer::Opponent,
            include_tokens: false,
            counter: Some(Void),
        }],
    )
    .unwrap();
    d
}
fn game<'a>(d: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        d,
        &Setup {
            active: A,
            life: [20; 2],
            objects: objects
                .iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: (*card).into(),
                    owner: *owner,
                    zone: *zone,
                })
                .collect(),
        },
    )
    .unwrap()
}
fn permit(g: &mut Game<'_>, id: u64) {
    g.snapshot
        .state
        .add_counters(ObjectId(id), Void, 1)
        .unwrap();
    grant(&mut g.snapshot, A, Void, ObjectId(id)).unwrap();
}
fn pass(g: &mut Game<'_>) {
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
}
fn reject(g: &mut Game<'_>, actor: Player, action: Action) {
    let before = g.snapshot.clone();
    assert!(g.act(actor, &action).is_err(), "{action:?}");
    assert_eq!(g.snapshot, before);
}
fn activate(id: u64) -> Action {
    Action::ActivateSacrifice {
        source: ObjectId(id),
        sacrifice: ObjectId(id),
        payment: [0; 6],
    }
}

#[test]
fn playing_opponents_land_keeps_owner_changes_controller_and_consumes_permission() {
    let d = defs();
    let mut g = game(&d, &[("land", B, Zone::Exile), ("land", A, Zone::Hand)]);
    permit(&mut g, 1);
    assert!(g.priority_prompt(A).unwrap().lands.contains(&ObjectId(1)));
    assert!(!free(&g.snapshot, B, ObjectId(1)));
    g.act(A, &Action::PlayLand { land: ObjectId(1) }).unwrap();
    assert!(g.observe(A).exile_play_permissions.is_empty());
    let land = &g.observe(A).state.public_objects[0];
    assert_eq!(
        (land.owner, land.controller, land.zone),
        (B, A, Zone::Battlefield)
    );
    assert!(land.counters.is_empty());
    reject(&mut g, A, Action::PlayLand { land: ObjectId(2) });
}

#[test]
fn permission_expires_at_cleanup_even_when_cleanup_repeats() {
    let mut d = defs();
    let mut zero = creature(&[]);
    if let Definition::Creature { stats, .. } = &mut zero {
        *stats = Stats::Fixed {
            power: 0,
            toughness: 0,
        };
    }
    d.insert("zero".into(), zero);
    for repeat in [false, true] {
        let mut g = game(
            &d,
            &[
                ("instant", B, Zone::Exile),
                ("creature", A, Zone::Battlefield),
            ],
        );
        permit(&mut g, 1);
        g.snapshot.turn.as_mut().unwrap().step = Step::End;
        if repeat {
            let id = g
                .snapshot
                .state
                .insert("zero".into(), A, Zone::Battlefield)
                .unwrap();
            g.snapshot
                .state
                .objects
                .get_mut(&id)
                .unwrap()
                .temporary_stats = [0, 1];
        }
        pass(&mut g);
        pass(&mut g);
        assert!(g.snapshot.exile_play_permissions.is_empty());
        assert!(!free(&g.snapshot, A, ObjectId(1)));
        assert_eq!(
            g.snapshot.turn.as_ref().unwrap().step,
            if repeat { Step::Cleanup } else { Step::Upkeep }
        );
    }
}

#[test]
fn permission_cannot_survive_a_zone_change_or_attach_to_a_new_exile_identity() {
    let d = defs();
    let mut g = game(&d, &[("instant", B, Zone::Exile)]);
    permit(&mut g, 1);
    grant(&mut g.snapshot, A, Void, ObjectId(1)).unwrap();
    assert_eq!(g.snapshot.exile_play_permissions.len(), 1);
    let hand = zones::move_object(&d, &mut g.snapshot, ObjectId(1), Zone::Hand).unwrap();
    let fresh = zones::move_object(&d, &mut g.snapshot, hand, Zone::Exile).unwrap();
    assert_ne!(fresh, ObjectId(1));
    assert!(g.snapshot.exile_play_permissions.is_empty());
    assert!(g.snapshot.state.objects[&fresh].counters.is_empty());
    assert_eq!(
        require_cast_origin(&d, &g.snapshot, A, fresh),
        Err(Error::IllegalObject)
    );
}

#[test]
fn adventure_permission_follows_the_resolving_controller_and_exile_identity() {
    let mut d = defs();
    d.set_adventure("creature", "sorcery").unwrap();
    let mut g = game(&d, &[("creature", B, Zone::Exile)]);
    let original = ObjectId(1);
    assert_eq!(g.spell_cast_prompt(A, original), Err(Error::IllegalObject));
    // An independent permission can cast either form of an opponent's card.
    permit(&mut g, 1);
    assert!(g.spell_cast_prompt(A, original).unwrap().cost.is_zero());
    g.act(
        A,
        &Action::CastSpell {
            spell: original,
            payment: [0; 6],
        },
    )
    .unwrap();
    let spell = g.snapshot.stack[0].clone();
    assert_eq!(spell.cost_choice, Some(CastCostChoice::WithoutManaCost));
    let view = g.observe(B);
    assert_eq!(view.characteristics[&spell.object].name, "sorcery");
    assert_eq!(
        view.characteristics[&spell.object].types,
        [CardType::Sorcery].into()
    );
    assert_eq!(
        view.characteristics[&spell.object].colors,
        [Color::Red].into()
    );
    assert_eq!(view.mana_values[&spell.object], 5);
    assert!(!g.snapshot.state.objects.contains_key(&original));

    stack_copy::place(
        &d,
        &mut g.snapshot,
        A,
        &spell,
        "sorcery",
        stack_copy::NewTargets::Keep,
    )
    .unwrap();
    let copy = g.snapshot.stack[1].object;
    assert!(
        g.observe(A).characteristics[&copy]
            .subtypes
            .contains("Adventure")
    );
    pass(&mut g);
    pass(&mut g);
    assert_eq!(g.snapshot.state.life, [21, 20]);
    assert!(g.snapshot.adventure_permissions.is_empty());
    assert_eq!(g.snapshot.stack, [spell]);
    assert!(!g.snapshot.state.objects.values().any(|o| o.spell_copy));

    pass(&mut g);
    pass(&mut g);
    assert_eq!(g.snapshot.state.life, [22, 20]);
    let (&exile, &controller) = g.snapshot.adventure_permissions.first_key_value().unwrap();
    assert_eq!(controller, A);
    assert_eq!(g.snapshot.state.objects[&exile].owner, B);
    assert_eq!(g.snapshot.state.objects[&exile].card, "creature");
    assert!(g.snapshot.exile_play_permissions.is_empty());
    assert_eq!(g.spell_cast_prompt(A, exile), Err(Error::IllegalObject));
    assert_eq!(
        g.creature_cast_prompt_for_payment(A, exile, true)
            .unwrap()
            .cost
            .generic,
        5
    );
    assert_eq!(
        require_cast_origin(&d, &g.snapshot, B, exile),
        Err(Error::IllegalObject)
    );

    g.snapshot.turn.as_mut().unwrap().step = Step::End;
    pass(&mut g);
    pass(&mut g);
    assert_eq!(g.snapshot.active, B);
    assert_eq!(g.snapshot.adventure_permissions.get(&exile), Some(&A));
    let fresh = zones::move_object(&d, &mut g.snapshot, exile, Zone::Exile).unwrap();
    assert_ne!(fresh, exile);
    assert!(g.snapshot.adventure_permissions.is_empty());
    assert_eq!(
        require_cast_origin(&d, &g.snapshot, A, fresh),
        Err(Error::IllegalObject)
    );
}

#[test]
fn adventure_spell_cannot_be_prepared_as_a_standalone_card() {
    let mut d = defs();
    d.set_adventure("creature", "sorcery").unwrap();
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: vec![SetupObject {
            card: "sorcery".into(),
            owner: A,
            zone: Zone::Hand,
        }],
    };
    assert!(matches!(
        Game::with_turns(&d, &setup),
        Err(Error::Unsupported(_))
    ));
    d.remove("creature");
    assert!(matches!(
        Game::with_turns(
            &d,
            &Setup {
                objects: vec![],
                ..setup
            }
        ),
        Err(Error::Unsupported(_))
    ));
}

#[test]
fn choice_requires_opponent_owned_noncopy_card_with_void_counter() {
    let d = defs();
    let mut g = game(
        &d,
        &[
            ("instant", A, Zone::Exile),
            ("instant", B, Zone::Exile),
            ("instant", B, Zone::Graveyard),
            ("instant", B, Zone::Exile),
        ],
    );
    for id in [1, 3, 4] {
        g.snapshot
            .state
            .add_counters(ObjectId(id), Void, 1)
            .unwrap();
    }
    for id in [1, 2, 3, 999] {
        assert_eq!(
            grant(&mut g.snapshot, A, Void, ObjectId(id)),
            Err(Error::Choice)
        );
    }
    assert_eq!(candidates(&g.snapshot, A, Void), vec![ObjectId(4)]);
    g.snapshot
        .state
        .objects
        .get_mut(&ObjectId(4))
        .unwrap()
        .spell_copy = true;
    assert!(candidates(&g.snapshot, A, Void).is_empty());
}

#[test]
fn all_casting_shapes_share_free_cost_and_owner_controller_semantics() {
    let d = defs();
    for name in [
        "creature",
        "instant",
        "sorcery",
        "modal",
        "divided",
        "replicate",
        "alternative",
        "phyrexian",
        "enchantment",
    ] {
        let mut g = game(
            &d,
            &[(name, B, Zone::Exile), ("creature", B, Zone::Battlefield)],
        );
        permit(&mut g, 1);
        let spell = ObjectId(1);
        let target = Target::Player(B);
        let action = match name {
            "creature" => {
                assert!(g.creature_cast_prompt(A, spell).unwrap().cost.is_zero());
                Action::CastCreature {
                    spell,
                    payment: [0; 6],
                }
            }
            "sorcery" | "enchantment" => {
                assert!(g.spell_cast_prompt(A, spell).unwrap().cost.is_zero());
                Action::CastSpell {
                    spell,
                    payment: [0; 6],
                }
            }
            "modal" => {
                assert!(g.mode_cast_prompt(A, spell, 0).unwrap().cost.is_zero());
                Action::CastMode {
                    spell,
                    mode: 0,
                    target,
                    payment: [0; 6],
                }
            }
            "divided" => {
                let p = g.divided_damage_prompt(A, spell).unwrap();
                assert!(p.cost.is_zero());
                assert!(p.alternative.is_none());
                Action::CastDividedDamage {
                    spell,
                    assignments: vec![DamageAllocation {
                        target: ObjectId(2),
                        amount: 1,
                    }],
                    payment: CastPayment::Mana([0; 6]),
                }
            }
            _ => {
                let p = g.cast_prompt(A, spell).unwrap();
                assert!(p.cost.is_zero());
                assert!(p.alternative.is_none());
                assert!(p.phyrexian.is_none());
                Action::Cast {
                    spell,
                    target,
                    payment: [0; 6],
                }
            }
        };
        let printed = d[name].mana_value();
        g.act(A, &action).unwrap();
        let object = g
            .snapshot
            .state
            .objects
            .values()
            .find(|o| o.card == name && o.zone == Zone::Stack)
            .unwrap();
        assert_eq!((object.owner, object.controller), (B, A));
        assert!(object.counters.is_empty());
        assert_eq!(d[&object.card].mana_value(), printed);
        assert!(g.snapshot.exile_play_permissions.is_empty());
        pass(&mut g);
        pass(&mut g);
        if ["creature", "enchantment"].contains(&name) {
            let o = g
                .snapshot
                .state
                .objects
                .values()
                .find(|o| o.card == name && o.owner == B && o.controller == A)
                .unwrap();
            assert_eq!(o.zone, Zone::Battlefield);
        }
    }
}

#[test]
fn alternative_and_phyrexian_life_costs_cannot_replace_the_free_cast() {
    let d = defs();
    for (name, payment) in [
        (
            "alternative",
            CastPayment::Alternative(AlternativePayment::ExileCard { card: ObjectId(2) }),
        ),
        (
            "phyrexian",
            CastPayment::Phyrexian {
                life_symbols: [0, 0, 1, 0, 0],
                payment: [0; 6],
            },
        ),
    ] {
        let mut g = game(&d, &[(name, B, Zone::Exile), ("instant", A, Zone::Hand)]);
        permit(&mut g, 1);
        reject(
            &mut g,
            A,
            Action::CastPaid {
                spell: ObjectId(1),
                target: Target::Player(B),
                payment,
            },
        );
        assert_eq!(g.snapshot.state.life, [20; 2]);
        assert!(free(&g.snapshot, A, ObjectId(1)));
    }
}

#[test]
fn free_cast_does_not_waive_replicate_cost() {
    let d = defs();
    let mut g = game(&d, &[("replicate", B, Zone::Exile)]);
    permit(&mut g, 1);
    let action = Action::CastReplicate {
        spell: ObjectId(1),
        target: Target::Player(B),
        times: 2,
        payment: [0; 6],
    };
    reject(&mut g, A, action);
    g.snapshot.mana[0][3] = 2;
    assert_eq!(
        g.cast_prompt(A, ObjectId(1))
            .unwrap()
            .replicate
            .unwrap()
            .maximum,
        2
    );
    g.act(
        A,
        &Action::CastReplicate {
            spell: ObjectId(1),
            target: Target::Player(B),
            times: 2,
            payment: [0, 0, 0, 2, 0, 0],
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.mana[0], [0; 6]);
    assert_eq!(g.snapshot.stack.len(), 2);
}

#[test]
fn free_cast_does_not_waive_timing_or_land_restrictions() {
    let d = defs();
    for name in ["creature", "sorcery", "enchantment", "land"] {
        let mut g = game(&d, &[(name, B, Zone::Exile)]);
        permit(&mut g, 1);
        g.snapshot.active = B;
        g.snapshot.turn.as_mut().unwrap().step = Step::PrecombatMain;
        let action = match name {
            "creature" => Action::CastCreature {
                spell: ObjectId(1),
                payment: [0; 6],
            },
            "land" => Action::PlayLand { land: ObjectId(1) },
            _ => Action::CastSpell {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        };
        reject(&mut g, A, action);
    }
    let mut g = game(&d, &[("instant", B, Zone::Exile)]);
    permit(&mut g, 1);
    g.snapshot.active = B;
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Player(B),
            payment: [0; 6],
        },
    )
    .unwrap();
}

#[test]
fn ready_source_can_activate_off_turn_but_new_and_control_changed_sources_cannot() {
    let d = defs();
    let mut g = game(
        &d,
        &[("source", B, Zone::Battlefield), ("source", A, Zone::Hand)],
    );
    pass(&mut g);
    assert!(g.sacrifice_activation_prompt(B, ObjectId(1)).is_ok());
    g.act(B, &activate(1)).unwrap();
    pass(&mut g);
    pass(&mut g);
    assert!(g.snapshot.stack.is_empty());
    assert!(g.resolution_prompt(A).unwrap().is_none());
    g.snapshot.mana[0][3] = 5;
    g.act(
        A,
        &Action::CastCreature {
            spell: ObjectId(2),
            payment: [0, 0, 0, 5, 0, 0],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    let source = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "source" && o.zone == Zone::Battlefield)
        .unwrap()
        .id;
    assert!(g.snapshot.tap_unready.contains(&source));
    reject(&mut g, A, activate(source.0));
    g.snapshot.turn.as_mut().unwrap().step = Step::End;
    pass(&mut g);
    pass(&mut g);
    // Opponent's untap does not make this creature eligible.
    pass(&mut g);
    assert!(g.sacrifice_activation_prompt(A, source).is_err());
    g.snapshot.turn.as_mut().unwrap().step = Step::End;
    pass(&mut g); // A passes, ends B's turn.
    assert_eq!(g.snapshot.active, A);
    assert!(g.sacrifice_activation_prompt(A, source).is_ok());
    control::gain(&mut g.snapshot, source, B);
    control::gain(&mut g.snapshot, source, A);
    reject(&mut g, A, activate(source.0));
}

#[test]
fn haste_bypasses_readiness_but_not_tap_cost_or_identity_overflow() {
    let mut d = defs();
    if let Definition::Creature { keywords, .. } = d.get_mut("source").unwrap() {
        keywords.insert(Keyword::Haste);
    }
    for mode in [0, 1, 2] {
        let mut g = game(&d, &[("source", A, Zone::Battlefield)]);
        g.snapshot.tap_unready.insert(ObjectId(1));
        if mode == 1 {
            g.snapshot
                .state
                .objects
                .get_mut(&ObjectId(1))
                .unwrap()
                .tapped = true;
        }
        if mode == 2 {
            g.snapshot.state.next_id = u64::MAX - 1;
        }
        if mode == 0 {
            g.act(A, &activate(1)).unwrap();
        } else {
            reject(&mut g, A, activate(1));
        }
    }
}

#[test]
fn shadow_only_blocks_shadow_and_other_evasion_still_applies() {
    for (attack, block, legal) in [
        (vec![Keyword::Shadow], vec![], false),
        (vec![], vec![Keyword::Shadow], false),
        (vec![Keyword::Shadow], vec![Keyword::Shadow], true),
        (
            vec![Keyword::Shadow, Keyword::Flying],
            vec![Keyword::Shadow],
            false,
        ),
        (
            vec![Keyword::Shadow, Keyword::Flying],
            vec![Keyword::Shadow, Keyword::Reach],
            true,
        ),
    ] {
        let d = Definitions::from([
            ("attack".into(), creature(&attack)),
            ("block".into(), creature(&block)),
        ]);
        let mut g = game(
            &d,
            &[
                ("attack", A, Zone::Battlefield),
                ("block", B, Zone::Battlefield),
            ],
        );
        g.snapshot.turn.as_mut().unwrap().step = Step::BeginningCombat;
        pass(&mut g);
        pass(&mut g);
        g.act(
            A,
            &Action::DeclareAttackers {
                attackers: vec![ObjectId(1)],
            },
        )
        .unwrap();
        pass(&mut g);
        pass(&mut g);
        let p = combat::block_prompt(&d, &g.snapshot);
        assert_eq!(!p.legal_pairs.is_empty(), legal);
        let block = Action::DeclareBlockers {
            blocks: vec![Block {
                attacker: ObjectId(1),
                blocker: ObjectId(2),
            }],
        };
        if legal {
            g.act(B, &block).unwrap();
        } else {
            reject(&mut g, B, block);
        }
    }
}

#[test]
fn chosen_replacement_alone_determines_void_counter() {
    let mut d = defs();
    if let Definition::Instant { effect, .. } = d.get_mut("instant").unwrap() {
        *effect = Effect::Damage { amount: 3 };
    }
    d.insert("other replacement".into(), creature(&[]));
    d.set_graveyard_replacements(
        "other replacement",
        vec![GraveyardReplacement {
            player: ReplacementPlayer::Any,
            include_tokens: true,
            counter: None,
        }],
    )
    .unwrap();
    for chosen in [1, 2] {
        let mut g = game(
            &d,
            &[
                ("source", A, Zone::Battlefield),
                ("other replacement", A, Zone::Battlefield),
                ("creature", B, Zone::Battlefield),
                ("instant", A, Zone::Hand),
            ],
        );
        g.snapshot.mana[0][3] = 5;
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(4),
                target: Target::Object(ObjectId(3)),
                payment: [0, 0, 0, 5, 0, 0],
            },
        )
        .unwrap();
        pass(&mut g);
        pass(&mut g);
        let p = g.replacement_prompt(B).unwrap().unwrap();
        assert!(matches!(p.event, ReplacementEvent::Zone { object, .. } if object == ObjectId(3)));
        g.act(
            B,
            &Action::ChooseReplacement {
                effect: ReplacementId {
                    source: ObjectId(chosen),
                    ability: 0,
                    temporary: false,
                },
            },
        )
        .unwrap();
        let card = g
            .snapshot
            .state
            .objects
            .values()
            .find(|o| o.card == "creature")
            .unwrap();
        assert_eq!(card.zone, Zone::Exile);
        assert_eq!(
            card.counters.get(&Void).copied(),
            if chosen == 1 { Some(1) } else { None }
        );
    }
}

#[test]
fn departing_source_applies_to_the_entire_simultaneous_death_batch() {
    let mut d = defs();
    d.insert(
        "sweep".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Sorcery,
            instructions: vec![
                Instruction::Damage {
                    target: Target::Object(ObjectId(1)),
                    amount: 3,
                },
                Instruction::Damage {
                    target: Target::Object(ObjectId(2)),
                    amount: 3,
                },
            ],
        },
    );
    let mut g = game(
        &d,
        &[
            ("source", A, Zone::Battlefield),
            ("creature", B, Zone::Battlefield),
            ("sweep", A, Zone::Hand),
        ],
    );
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    let c = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "creature")
        .unwrap();
    assert_eq!(c.zone, Zone::Exile);
    assert_eq!(c.counters.get(&Void), Some(&1));
    assert_eq!(
        g.snapshot
            .state
            .objects
            .values()
            .find(|o| o.card == "source")
            .unwrap()
            .zone,
        Zone::Graveyard
    );
}

#[test]
fn opponent_replacement_can_exile_the_sacrificed_source_and_ability_still_resolves() {
    let d = defs();
    let mut g = game(
        &d,
        &[
            ("source", A, Zone::Battlefield),
            ("source", B, Zone::Battlefield),
            ("creature", B, Zone::Exile),
        ],
    );
    g.snapshot.state.add_counters(ObjectId(3), Void, 1).unwrap();
    g.act(A, &activate(1)).unwrap();
    let source = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "source" && o.owner == A)
        .unwrap();
    assert_eq!(source.zone, Zone::Exile);
    assert_eq!(source.counters.get(&Void), Some(&1));
    pass(&mut g);
    pass(&mut g);
    let ResolutionPrompt::ExilePlayPermission { cards, .. } =
        g.resolution_prompt(A).unwrap().unwrap()
    else {
        panic!()
    };
    assert_eq!(
        cards.iter().map(|o| o.id).collect::<Vec<_>>(),
        vec![ObjectId(3)]
    );
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::ExilePlayPermission { card: ObjectId(3) },
        },
    )
    .unwrap();
    assert!(free(&g.snapshot, A, ObjectId(3)));
}

#[test]
fn countering_the_activation_grants_no_permission_and_refunds_no_cost() {
    let mut d = defs();
    d.insert(
        "stifle".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::CounterAbility,
        },
    );
    let mut g = game(
        &d,
        &[
            ("source", A, Zone::Battlefield),
            ("creature", B, Zone::Exile),
            ("stifle", B, Zone::Hand),
        ],
    );
    g.snapshot.state.add_counters(ObjectId(2), Void, 1).unwrap();
    g.act(A, &activate(1)).unwrap();
    let target = Target::Object(g.snapshot.stack[0].object);
    pass(&mut g);
    g.act(
        B,
        &Action::Cast {
            spell: ObjectId(3),
            target,
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    assert!(g.snapshot.stack.is_empty());
    assert!(g.snapshot.exile_play_permissions.is_empty());
    assert!(!g.snapshot.state.objects.contains_key(&ObjectId(1)));
}

#[test]
fn free_cast_still_pays_named_tax_and_named_ability_lock_does_not_stop_replacement() {
    let mut d = defs();
    d.insert(
        "tax".into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::NamedCardRules {
                spell_tax: 3,
                disable_nonmana: true,
            }]
            .into(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    d.set_nameable_cards(["instant".to_string(), "source".to_string()]);
    let mut g = game(
        &d,
        &[
            ("instant", B, Zone::Exile),
            ("tax", A, Zone::Hand),
            ("source", A, Zone::Battlefield),
        ],
    );
    permit(&mut g, 1);
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(2),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::NameCard {
                name: "instant".into(),
            },
        },
    )
    .unwrap();
    let tax = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "tax")
        .unwrap()
        .id;
    reject(
        &mut g,
        A,
        Action::Cast {
            spell: ObjectId(1),
            target: Target::Player(B),
            payment: [0; 6],
        },
    );
    g.snapshot.mana[0][3] = 3;
    let p = g.cast_prompt(A, ObjectId(1)).unwrap();
    assert_eq!(p.cost.generic, 3);
    assert_eq!(p.cost.required, [0; 6]);
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Player(B),
            payment: [0, 0, 0, 3, 0, 0],
        },
    )
    .unwrap();
    pass(&mut g);
    pass(&mut g);
    // After resolution the B-owned card is voided again by A's source, with a new identity.
    let fresh = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "instant")
        .unwrap()
        .id;
    assert_ne!(fresh, ObjectId(1));
    assert!(!free(&g.snapshot, A, fresh));
    assert_eq!(
        g.snapshot.state.objects[&fresh].counters.get(&Void),
        Some(&1)
    );
    g.snapshot.state.objects.get_mut(&tax).unwrap().chosen_name = Some("source".into());
    reject(&mut g, A, activate(3));
    assert_eq!(g.snapshot.state.life, [20, 19]);
}
