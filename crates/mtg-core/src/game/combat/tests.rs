//! Authored mechanics only; native original qualification is separately pending.
use super::*;
use crate::CounterKind;
use Player::{One as A, Two as B};
fn creature(power: i16, keywords: &[Keyword]) -> Definition {
    Definition::Creature {
        cost: ManaCost::default(),
        additional_types: Default::default(),
        abilities: Default::default(),
        stats: Stats::Fixed {
            power,
            toughness: 2,
        },
        keywords: keywords.iter().copied().collect(),
    }
}
fn defs() -> Definitions {
    Definitions::from([
        ("bear".into(), creature(2, &[])),
        (
            "trample".into(),
            creature(5, &[Keyword::Trample, Keyword::Lifelink]),
        ),
        ("double".into(), creature(2, &[Keyword::DoubleStrike])),
        (
            "walker".into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost::default(),
                loyalty: 3,
                static_abilities: Default::default(),
            },
        ),
        (
            "siege".into(),
            Definition::Siege {
                cost: ManaCost::default(),
                defense: 3,
                back_face: "bear".into(),
                enter_triggers: vec![],
            },
        ),
        (
            "battle".into(),
            Definition::NonSiegeBattle {
                cost: ManaCost::default(),
                defense: 3,
            },
        ),
    ])
}
fn game<'a>(defs: &'a Definitions, attacker: &str) -> Game<'a> {
    let mut g = Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects: [
                (attacker, A),
                ("walker", B),
                ("siege", A),
                ("battle", B),
                ("bear", B),
                ("siege", B),
                ("walker", A),
            ]
            .iter()
            .map(|(card, owner)| SetupObject {
                card: (*card).into(),
                owner: *owner,
                zone: Zone::Battlefield,
            })
            .collect(),
        },
    )
    .unwrap();
    let turn = g.snapshot.turn.as_mut().unwrap();
    turn.step = Step::DeclareAttackers;
    turn.pending = Some(Pending::Attackers);
    g
}
fn attack(g: &mut Game<'_>, destination: Target) {
    g.act(
        A,
        &Action::DeclareAttacks {
            attacks: vec![Attack {
                attacker: ObjectId(1),
                destination,
            }],
        },
    )
    .unwrap();
}
fn portion(source: u64, recipient: Target, amount: u32) -> DamageAssignment {
    DamageAssignment {
        source: ObjectId(source),
        damage: vec![DamagePortion { recipient, amount }],
    }
}
#[test]
fn destinations_protector_identity_and_atomic_invalid_choices() {
    let defs = defs();
    let mut g = game(&defs, "bear");
    assert_eq!(
        attack_prompt(&defs, &g.snapshot).destinations,
        vec![
            Target::Player(B),
            Target::Object(ObjectId(2)),
            Target::Object(ObjectId(3)),
            Target::Object(ObjectId(4))
        ]
    );
    for destination in [
        Target::Player(A),
        Target::Object(ObjectId(5)),
        Target::Object(ObjectId(6)),
        Target::Object(ObjectId(7)),
        Target::Object(ObjectId(99)),
    ] {
        let before = g.snapshot.clone();
        assert!(
            g.act(
                A,
                &Action::DeclareAttacks {
                    attacks: vec![Attack {
                        attacker: ObjectId(1),
                        destination
                    }]
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot, before);
    }
    let before = g.snapshot.clone();
    assert!(
        g.act(
            A,
            &Action::DeclareAttacks {
                attacks: vec![
                    Attack {
                        attacker: ObjectId(1),
                        destination: Target::Player(B)
                    };
                    2
                ]
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot, before);
    attack(&mut g, Target::Object(ObjectId(3)));
    assert!(
        block_prompt(&defs, &g.snapshot)
            .legal_pairs
            .contains(&Block {
                blocker: ObjectId(5),
                attacker: ObjectId(1)
            })
    );
    let a = g.observe(A).turn.unwrap().combat;
    assert_eq!(a, g.observe(B).turn.unwrap().combat);
}
#[test]
fn defending_permanent_control_change_or_reentry_never_redirects() {
    let defs = defs();
    for id in [ObjectId(2), ObjectId(3)] {
        let mut g = game(&defs, "bear");
        attack(&mut g, Target::Object(id));
        control::gain(&mut g.snapshot, id, if id == ObjectId(2) { A } else { B });
        control::gain(&mut g.snapshot, id, if id == ObjectId(2) { B } else { A });
        prune(&defs, &mut g.snapshot);
        assert_eq!(
            g.snapshot.turn.as_ref().unwrap().combat.attackers[&ObjectId(1)].destination,
            None
        );
        begin_damage(&defs, &mut g.snapshot, true);
        assert!(damage_prompt(&defs, &g.snapshot, A).sources.is_empty());
        assert!(!block_prompt(&defs, &g.snapshot).legal_pairs.is_empty());
        let mut g = game(&defs, "bear");
        attack(&mut g, Target::Object(id));
        let fresh = zones::move_object(&defs, &mut g.snapshot, id, Zone::Exile).unwrap();
        zones::move_object(&defs, &mut g.snapshot, fresh, Zone::Battlefield).unwrap();
        begin_damage(&defs, &mut g.snapshot, true);
        assert!(damage_prompt(&defs, &g.snapshot, A).sources.is_empty());
    }
}
#[test]
fn protector_repair_waits_until_no_longer_attacked() {
    let defs = defs();
    let mut g = game(&defs, "bear");
    // Deliberately invalid protector models a state requiring CR 310.11 repair.
    g.snapshot.battle_protectors.insert(ObjectId(6), B);
    attack(&mut g, Target::Object(ObjectId(6)));
    siege::repair_protectors(&defs, &mut g.snapshot);
    assert_eq!(g.snapshot.battle_protectors[&ObjectId(6)], B);
    g.snapshot.turn.as_mut().unwrap().combat.attackers.clear();
    siege::repair_protectors(&defs, &mut g.snapshot);
    assert_eq!(g.snapshot.battle_protectors[&ObjectId(6)], A);
}
#[test]
fn loyalty_defense_simultaneous_damage_trample_and_trigger_lifetime() {
    let defs = defs();
    for destination in [
        Target::Player(B),
        Target::Object(ObjectId(2)),
        Target::Object(ObjectId(3)),
        Target::Object(ObjectId(4)),
    ] {
        let mut g = game(&defs, "trample");
        attack(&mut g, destination);
        declare_blockers(
            &defs,
            &mut g.snapshot,
            &[Block {
                blocker: ObjectId(5),
                attacker: ObjectId(1),
            }],
        )
        .unwrap();
        begin_damage(&defs, &mut g.snapshot, true);
        assert_eq!(
            damage_prompt(&defs, &g.snapshot, A).sources[0].trample_to,
            Some(destination)
        );
        let before = g.snapshot.clone();
        assert!(
            assign_damage(
                &defs,
                &mut g.snapshot,
                A,
                &[DamageAssignment {
                    source: ObjectId(1),
                    damage: vec![
                        DamagePortion {
                            recipient: Target::Object(ObjectId(5)),
                            amount: 1
                        },
                        DamagePortion {
                            recipient: destination,
                            amount: 4
                        }
                    ]
                }]
            )
            .is_err()
        );
        assert_eq!(g.snapshot, before);
        assign_damage(
            &defs,
            &mut g.snapshot,
            A,
            &[DamageAssignment {
                source: ObjectId(1),
                damage: vec![
                    DamagePortion {
                        recipient: Target::Object(ObjectId(5)),
                        amount: 2,
                    },
                    DamagePortion {
                        recipient: destination,
                        amount: 3,
                    },
                ],
            }],
        )
        .unwrap();
        assert_eq!(g.snapshot.state.life, [20, 20]); // neither seat applied yet
        assign_damage(
            &defs,
            &mut g.snapshot,
            B,
            &[portion(5, Target::Object(ObjectId(1)), 2)],
        )
        .unwrap();
        assert_eq!(
            g.snapshot.state.life,
            if destination == Target::Player(B) {
                [25, 17]
            } else {
                [25, 20]
            }
        );
        assert!(!g.snapshot.state.objects.contains_key(&ObjectId(5)));
        if destination == Target::Object(ObjectId(3)) {
            assert!(siege::source_trigger_pending(&g.snapshot, ObjectId(3)));
            assert_eq!(
                g.snapshot.state.objects[&ObjectId(3)]
                    .counters
                    .get(&CounterKind::Defense),
                None
            );
        } else if let Target::Object(id) = destination {
            assert!(!g.snapshot.state.objects.contains_key(&id));
        }
    }
}
#[test]
fn double_strike_stops_hitting_a_defeated_destination() {
    let defs = defs();
    let mut g = game(&defs, "double");
    g.snapshot
        .state
        .objects
        .get_mut(&ObjectId(2))
        .unwrap()
        .counters
        .insert(CounterKind::Loyalty, 2);
    attack(&mut g, Target::Object(ObjectId(2)));
    begin_damage(&defs, &mut g.snapshot, true);
    assign_damage(
        &defs,
        &mut g.snapshot,
        A,
        &[portion(1, Target::Object(ObjectId(2)), 2)],
    )
    .unwrap();
    assign_damage(&defs, &mut g.snapshot, B, &[]).unwrap();
    begin_damage(&defs, &mut g.snapshot, false);
    assert!(damage_prompt(&defs, &g.snapshot, A).sources.is_empty());
    assert_eq!(g.snapshot.state.life, [20, 20]);
}

#[test]
fn regeneration_removes_first_strike_blocker_from_combat_and_preserves_blocked_status() {
    let mut defs = defs();
    defs.insert(
        "fang".into(),
        creature(1, &[Keyword::FirstStrike, Keyword::Deathtouch]),
    );
    defs.insert(
        "ward".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::RegeneratePermanent,
        },
    );
    let mut g = game(&defs, "fang");
    let ward = g
        .snapshot
        .state
        .insert("ward".into(), A, Zone::Hand)
        .unwrap();
    // Install the shield before combat, through the same cast and priority path.
    g.snapshot.turn.as_mut().unwrap().pending = None;
    g.act(
        A,
        &Action::Cast {
            spell: ward,
            target: Target::Object(ObjectId(5)),
            payment: [0; 6],
        },
    )
    .unwrap();
    for actor in [A, B] {
        g.act(actor, &Action::Pass).unwrap();
    }
    g.snapshot.turn.as_mut().unwrap().pending = Some(Pending::Attackers);
    attack(&mut g, Target::Player(B));
    declare_blockers(
        &defs,
        &mut g.snapshot,
        &[Block {
            blocker: ObjectId(5),
            attacker: ObjectId(1),
        }],
    )
    .unwrap();
    begin_damage(&defs, &mut g.snapshot, true);
    g.act(
        A,
        &Action::AssignCombatDamage {
            assignments: vec![portion(1, Target::Object(ObjectId(5)), 1)],
        },
    )
    .unwrap();
    g.act(
        B,
        &Action::AssignCombatDamage {
            assignments: vec![],
        },
    )
    .unwrap();

    let blocker = &g.snapshot.state.objects[&ObjectId(5)];
    assert!(blocker.tapped);
    assert_eq!(blocker.zone, Zone::Battlefield);
    assert!(g.snapshot.damage.is_empty());
    assert!(g.snapshot.deathtouch_damage.is_empty());
    assert!(g.snapshot.regeneration_shields.is_empty());
    let attack = &g.snapshot.turn.as_ref().unwrap().combat.attackers[&ObjectId(1)];
    assert!(attack.blocked);
    assert!(attack.blockers.is_empty());
    begin_damage(&defs, &mut g.snapshot, false);
    assert!(damage_prompt(&defs, &g.snapshot, B).sources.is_empty());
}

#[test]
fn redirected_deathtouch_checks_the_destination_for_indestructible() {
    for indestructible in [false, true] {
        let mut defs = defs();
        defs.insert("fang".into(), creature(1, &[Keyword::Deathtouch]));
        if indestructible {
            defs.insert("bear".into(), creature(2, &[Keyword::Indestructible]));
        }
        let mut g = game(&defs, "fang");
        let player = Target::Player(B);
        let creature = ObjectId(5);
        g.snapshot.damage_replacements.push(DamageReplacement {
            target: player,
            source: ObjectId(5),
            source_card: "bear".into(),
            kind: DamageReplacementKind::Redirect {
                to: Target::Object(creature),
            },
        });
        attack(&mut g, player);
        declare_blockers(&defs, &mut g.snapshot, &[]).unwrap();
        begin_damage(&defs, &mut g.snapshot, false);
        for (actor, assignments) in [(A, vec![portion(1, player, 1)]), (B, vec![])] {
            g.act(actor, &Action::AssignCombatDamage { assignments })
                .unwrap();
        }
        assert_eq!(g.snapshot.state.life, [20; 2]);
        assert_eq!(
            g.snapshot.damage.get(&creature).copied(),
            indestructible.then_some(1)
        );
        assert_eq!(
            g.snapshot.state.objects.contains_key(&creature),
            indestructible
        );
    }
}

#[test]
fn converging_combat_portions_trigger_once_with_total_damage() {
    let mut defs = defs();
    defs.set_combat_damage_player_abilities(
        "trample",
        vec![CombatDamagePlayerAbility::AddCounters {
            kind: crate::PlayerCounterKind::Rad,
            amount: CombatDamageAmount::Dealt,
        }],
    )
    .unwrap();
    let mut g = game(&defs, "trample");
    let player = Target::Player(B);
    let blocker = Target::Object(ObjectId(5));
    g.snapshot.damage_replacements.push(DamageReplacement {
        target: blocker,
        source: ObjectId(5),
        source_card: "bear".into(),
        kind: DamageReplacementKind::Redirect { to: player },
    });
    attack(&mut g, player);
    declare_blockers(
        &defs,
        &mut g.snapshot,
        &[Block {
            blocker: ObjectId(5),
            attacker: ObjectId(1),
        }],
    )
    .unwrap();
    begin_damage(&defs, &mut g.snapshot, false);
    g.act(
        A,
        &Action::AssignCombatDamage {
            assignments: vec![DamageAssignment {
                source: ObjectId(1),
                damage: vec![
                    DamagePortion {
                        recipient: blocker,
                        amount: 2,
                    },
                    DamagePortion {
                        recipient: player,
                        amount: 3,
                    },
                ],
            }],
        },
    )
    .unwrap();
    g.act(
        B,
        &Action::AssignCombatDamage {
            assignments: vec![portion(5, Target::Object(ObjectId(1)), 2)],
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.state.life, [25, 15]);
    assert_eq!(g.snapshot.stack.len(), 1);
    for actor in [A, B] {
        g.act(actor, &Action::Pass).unwrap();
    }
    assert_eq!(
        g.snapshot
            .state
            .player_counter(B, crate::PlayerCounterKind::Rad),
        5
    );
}

#[test]
fn optional_mill_binds_positive_damage_after_prevention() {
    let mut defs = defs();
    defs.set_combat_damage_player_abilities(
        "bear",
        vec![CombatDamagePlayerAbility::MayMillThenPutCardInHand {
            card_type: CardType::Creature,
        }],
    )
    .unwrap();
    for prevented in [0, 1, 2] {
        let mut g = game(&defs, "bear");
        let player = Target::Player(B);
        if prevented > 0 {
            g.snapshot.damage_replacements.push(DamageReplacement {
                target: player,
                source: ObjectId(5),
                source_card: "bear".into(),
                kind: DamageReplacementKind::Shield {
                    remaining: prevented,
                    from_colors: None,
                },
            });
        }
        attack(&mut g, player);
        declare_blockers(&defs, &mut g.snapshot, &[]).unwrap();
        begin_damage(&defs, &mut g.snapshot, false);
        g.act(
            A,
            &Action::AssignCombatDamage {
                assignments: vec![portion(1, player, 2)],
            },
        )
        .unwrap();
        g.act(
            B,
            &Action::AssignCombatDamage {
                assignments: vec![],
            },
        )
        .unwrap();
        let dealt = 2 - prevented;
        assert_eq!(g.snapshot.state.life, [20, 20 - dealt as i32]);
        if dealt == 0 {
            assert!(g.snapshot.stack.is_empty());
        } else {
            let [trigger] = g.snapshot.stack.as_slice() else {
                panic!("expected one damage trigger");
            };
            assert_eq!(
                trigger.kind,
                SpellKind::TriggeredAbility {
                    source: ObjectId(1),
                    source_card: "bear".into(),
                    instructions: vec![Instruction::MayMillThenPutCardInHand {
                        count: dealt as usize,
                        card_type: CardType::Creature,
                    }],
                }
            );
        }
    }
}

#[test]
fn block_prompt_preserves_deterministic_order_with_evasion_protections_and_continuous_effects() {
    let mk_creature = |cost: ManaCost, keywords: &[Keyword], statics: &[StaticAbility]| {
        Definition::Creature {
            additional_types: Default::default(),
            cost,
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
            keywords: keywords.iter().copied().collect(),
            abilities: CreatureAbilities {
                static_abilities: statics.iter().cloned().collect(),
                ..Default::default()
            },
        }
    };
    let red = ManaCost {
        required: [0, 0, 0, 1, 0, 0],
        ..Default::default()
    };
    let blue = ManaCost {
        required: [0, 1, 0, 0, 0, 0],
        ..Default::default()
    };
    let mut defs = Definitions::from([
        ("menace_flyer".into(), mk_creature(red.clone(), &[Keyword::Menace, Keyword::Flying], &[])),
        ("prot_red".into(), mk_creature(blue.clone(), &[], &[])),
        ("shadow_att".into(), mk_creature(ManaCost::default(), &[Keyword::Shadow], &[])),
        ("red_reach".into(), mk_creature(red.clone(), &[Keyword::Reach], &[])),
        ("blue_flyer".into(), mk_creature(blue.clone(), &[Keyword::Flying], &[])),
        ("only_flyers".into(), mk_creature(blue.clone(), &[], &[StaticAbility::BlocksOnlyFlying])),
        ("cant_block".into(), mk_creature(blue.clone(), &[Keyword::Reach], &[StaticAbility::CantBlock])),
        ("shadow_blk".into(), mk_creature(ManaCost::default(), &[Keyword::Shadow], &[])),
        ("plain_blk".into(), mk_creature(ManaCost::default(), &[], &[])),
        (
            "erase_all".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
    ]);
    defs.set_targeting_restrictions(
        "prot_red",
        vec![TargetingRestriction::ProtectionFromColors([Color::Red].into())],
    )
    .unwrap();
    defs.set_continuous_effects(
        "erase_all",
        vec![continuous::StaticEffect {
            selection: continuous::Selection::Matching {
                zone: Zone::Battlefield,
                card_type: Some(CardType::Creature),
                color: None,
                controller: None,
            },
            changes: vec![layers::Change::RemoveAbilities],
        }],
    )
    .unwrap();

    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                // Attackers (IDs 1, 2, 3)
                SetupObject { card: "menace_flyer".into(), owner: A, zone: Zone::Battlefield },
                SetupObject { card: "prot_red".into(), owner: A, zone: Zone::Battlefield },
                SetupObject { card: "shadow_att".into(), owner: A, zone: Zone::Battlefield },
                // Blockers (IDs 4..=9)
                SetupObject { card: "red_reach".into(), owner: B, zone: Zone::Battlefield },
                SetupObject { card: "blue_flyer".into(), owner: B, zone: Zone::Battlefield },
                SetupObject { card: "only_flyers".into(), owner: B, zone: Zone::Battlefield },
                SetupObject { card: "cant_block".into(), owner: B, zone: Zone::Battlefield },
                SetupObject { card: "shadow_blk".into(), owner: B, zone: Zone::Battlefield },
                SetupObject { card: "plain_blk".into(), owner: B, zone: Zone::Battlefield },
            ],
        },
    )
    .unwrap();
    // Tap plain_blk? No, keep untapped to verify ordinary blocking.
    g.snapshot.turn.as_mut().unwrap().step = Step::DeclareAttackers;
    g.snapshot.turn.as_mut().unwrap().pending = Some(Pending::Attackers);
    declare_attackers(&defs, &mut g.snapshot, &[ObjectId(1), ObjectId(2), ObjectId(3)]).unwrap();
    g.snapshot.turn.as_mut().unwrap().step = Step::DeclareBlockers;
    g.snapshot.turn.as_mut().unwrap().pending = Some(Pending::Blockers);

    let prompt = block_prompt(&defs, &g.snapshot);
    assert_eq!(prompt.menace_attackers, vec![ObjectId(1)]);
    // Exact order: grouped by attacker ascending (1, 2, 3), then blocker ascending!
    // Attacker 1 (menace_flyer): red_reach (4) + blue_flyer (5). (only_flyers (6) lacks flying/reach; cant_block (7) can't block; shadow_blk (8) has shadow; plain_blk (9) lacks flying/reach)
    // Attacker 2 (prot_red, non-flying): blue_flyer (5) + plain_blk (9). (red_reach (4) blocked by prot_red; only_flyers (6) blocks only flying; cant_block (7) can't block; shadow_blk (8) has shadow)
    // Attacker 3 (shadow_att): shadow_blk (8) only.
    assert_eq!(
        prompt.legal_pairs,
        vec![
            Block { blocker: ObjectId(4), attacker: ObjectId(1) },
            Block { blocker: ObjectId(5), attacker: ObjectId(1) },
            Block { blocker: ObjectId(5), attacker: ObjectId(2) },
            Block { blocker: ObjectId(9), attacker: ObjectId(2) },
            Block { blocker: ObjectId(8), attacker: ObjectId(3) },
        ]
    );

    // Single blocker on menace attacker is rejected; two blockers accepted!
    let mut reject_snap = g.snapshot.clone();
    assert_eq!(
        declare_blockers(
            &defs,
            &mut reject_snap,
            &[Block { blocker: ObjectId(4), attacker: ObjectId(1) }]
        ),
        Err(Error::Choice)
    );
    let mut accept_snap = g.snapshot.clone();
    declare_blockers(
        &defs,
        &mut accept_snap,
        &[
            Block { blocker: ObjectId(4), attacker: ObjectId(1) },
            Block { blocker: ObjectId(5), attacker: ObjectId(1) },
            Block { blocker: ObjectId(9), attacker: ObjectId(2) },
            Block { blocker: ObjectId(8), attacker: ObjectId(3) },
        ],
    )
    .unwrap();

    // With Dress Down (erase_all) on battlefield, all keywords, protections, and CantBlock/BlocksOnlyFlying vanish!
    g.snapshot
        .state
        .insert("erase_all".into(), B, Zone::Battlefield)
        .unwrap();
    continuous::refresh(&defs, &mut g.snapshot).unwrap();
    let erased_prompt = block_prompt(&defs, &g.snapshot);
    assert!(erased_prompt.menace_attackers.is_empty());
    let mut expected_all = Vec::new();
    for attacker in [ObjectId(1), ObjectId(2), ObjectId(3)] {
        for blocker in [4, 5, 6, 7, 8, 9].into_iter().map(ObjectId) {
            expected_all.push(Block { blocker, attacker });
        }
    }
    assert_eq!(erased_prompt.legal_pairs, expected_all);
}
