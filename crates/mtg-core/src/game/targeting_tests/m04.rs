//! Project-authored M04 interaction fixtures.
use super::*;

fn blue_protection() -> TargetingRestriction {
    TargetingRestriction::ProtectionFromColors(BTreeSet::from([Color::Blue]))
}

fn type_protection(card_type: CardType) -> TargetingRestriction {
    TargetingRestriction::ProtectionFromCardTypes([card_type].into())
}

#[test]
fn protection_rejects_own_sources_and_removes_only_illegal_divided_portions() {
    let d = defs();
    let mut g = game(&d);
    let protected = ObjectId(4);
    let assign = Action::CastDividedDamage {
        spell: ObjectId(5),
        assignments: vec![
            DamageAllocation {
                target: ObjectId(3),
                amount: 1,
            },
            DamageAllocation {
                target: protected,
                amount: 3,
            },
        ],
        payment: CastPayment::Mana([0, 1, 0, 0, 0, 0]),
    };
    g.act(A, &assign).unwrap();
    grant(&mut g.snapshot, A, blue_protection(), true, true);
    passes(&mut g);
    assert_eq!(g.snapshot.damage, BTreeMap::from([(ObjectId(3), 1)]));

    let prompt = g.cast_prompt(A, ObjectId(1)).unwrap();
    assert!(prompt.targets.contains(&Target::Object(ObjectId(3))));
    for target in [Target::Object(protected), Target::Player(A)] {
        assert!(!prompt.targets.contains(&target));
        let before = g.snapshot.clone();
        assert_eq!(
            g.act(
                A,
                &Action::Cast {
                    spell: ObjectId(1),
                    target,
                    payment: [0, 1, 0, 0, 0, 0],
                },
            ),
            Err(Error::Target)
        );
        assert_eq!(g.snapshot, before);
    }
}

#[test]
fn protection_detaches_matching_equipment_after_exchange_but_shroud_keeps_it() {
    for protection in [blue_protection(), type_protection(CardType::Artifact)] {
        protection_detaches_equipment(protection);
    }
}

fn protection_detaches_equipment(protection: TargetingRestriction) {
    let mut d = defs();
    d.insert(
        "prism harness".into(),
        Definition::Equipment {
            cost: ManaCost {
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            equip_cost: ManaCost::default(),
            power: 1,
            toughness: 0,
            keywords: BTreeSet::new(),
            cast_triggers: vec![],
        },
    );
    let mut g = game(&d);
    g.snapshot.turn.as_mut().unwrap().step = Step::PrecombatMain;
    let source = g
        .snapshot
        .state
        .insert("prism harness".into(), A, Zone::Battlefield)
        .unwrap();
    let creature = ObjectId(4);
    let equip = Action::Equip {
        source,
        target: creature,
        payment: [0; 6],
    };
    grant(&mut g.snapshot, A, protection.clone(), false, true);
    assert!(
        !g.equip_prompt(A, source)
            .unwrap()
            .targets
            .contains(&creature)
    );
    assert_eq!(g.act(A, &equip), Err(Error::Target));
    g.snapshot.targeting_grants.clear();
    g.act(A, &equip).unwrap();
    passes(&mut g);
    assert_eq!(
        g.snapshot.state.objects[&source].attached_to,
        Some(creature)
    );

    let exchanger = g
        .snapshot
        .state
        .insert("creature".into(), B, Zone::Battlefield)
        .unwrap();
    triggers::queue_targeted(
        &mut g.snapshot,
        exchanger,
        "creature".into(),
        B,
        Effect::ExchangeControlOrSacrificeSource,
    )
    .unwrap();
    triggers::prepare(&d, &mut g.snapshot).unwrap();
    let ability = g.trigger_target_prompt(B).unwrap().unwrap().ability.object;
    g.act(
        B,
        &Action::ChooseTriggerTarget {
            ability,
            target: Some(Target::Object(creature)),
        },
    )
    .unwrap();
    passes(&mut g);
    assert_eq!(g.snapshot.state.objects[&creature].controller, B);
    assert_eq!(g.snapshot.state.objects[&source].controller, A);
    assert_eq!(
        g.snapshot.state.objects[&source].attached_to,
        Some(creature)
    );

    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Shroud,
        false,
        true,
    );
    state_based_actions(&d, &mut g.snapshot).unwrap();
    assert_eq!(
        g.snapshot.state.objects[&source].attached_to,
        Some(creature)
    );
    grant(&mut g.snapshot, B, protection, false, true);
    state_based_actions(&d, &mut g.snapshot).unwrap();
    assert_eq!(g.snapshot.state.objects[&source].attached_to, None);
    assert_eq!(g.snapshot.state.objects[&source].zone, Zone::Battlefield);
    assert!(!attachments::attach(
        &d,
        &mut g.snapshot,
        source,
        creature,
        attachments::Kind::Equipment
    ));
}

#[test]
fn protection_uses_replacement_ordering_and_respects_unpreventable_damage() {
    for protection in [blue_protection(), type_protection(CardType::Instant)] {
        protection_damage_replacement(protection);
    }
}

fn protection_damage_replacement(protection: TargetingRestriction) {
    for bypass in [false, true] {
        let mut d = defs();
        d.insert(
            "amplifier".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: BTreeSet::from([
                    StaticAbility::DoubleDamage,
                    if bypass {
                        StaticAbility::DamageCantBePrevented
                    } else {
                        StaticAbility::DoubleDamage
                    },
                ]),
                ability: None,
            },
        );
        d.insert(
            "arc pulse".into(),
            Definition::Spell {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Damage {
                    target: Target::Player(B),
                    amount: 2,
                }],
            },
        );
        let mut g = game(&d);
        let spell = g
            .snapshot
            .state
            .insert("arc pulse".into(), A, Zone::Hand)
            .unwrap();
        g.snapshot
            .state
            .insert("amplifier".into(), A, Zone::Battlefield)
            .unwrap();
        grant(&mut g.snapshot, B, protection.clone(), true, false);
        g.act(
            A,
            &Action::CastSpell {
                spell,
                payment: [0, 1, 0, 0, 0, 0],
            },
        )
        .unwrap();
        passes(&mut g);
        if bypass {
            assert_eq!(g.snapshot.state.life[B.index()], 16);
        } else {
            let prompt = g.replacement_prompt(B).unwrap().unwrap();
            assert_eq!(prompt.effects.len(), 2);
            let protection = prompt.effects.iter().find(|o| o.id.temporary).unwrap().id;
            assert_eq!(g.snapshot.state.life[B.index()], 20);
            g.act(B, &Action::ChooseReplacement { effect: protection })
                .unwrap();
            assert_eq!(g.snapshot.state.life[B.index()], 20);
        }
        assert!(g.snapshot.resolving.is_none());
    }
}

#[test]
fn ward_decline_counters_a_paid_activation_and_survives_its_own_source_leaving() {
    let mut d = defs();
    d.set_targeting_restrictions("creature", vec![TargetingRestriction::Ward { amount: 2 }])
        .unwrap();
    d.insert(
        "erosion well".into(),
        Definition::ActivatedLand {
            cost: LandActivationCost::TapSacrifice,
            mana: Mana::Colorless,
            effect: Effect::DestroyPermanent {
                can_regenerate: true,
            },
        },
    );
    let mut g = game(&d);
    let target = Target::Object(ObjectId(3));
    let well = g
        .snapshot
        .state
        .insert("erosion well".into(), A, Zone::Battlefield)
        .unwrap();
    assert!(
        g.activation_prompt(A, well)
            .unwrap()
            .targets
            .contains(&target)
    );
    g.act(
        A,
        &Action::ActivateLand {
            source: well,
            target,
        },
    )
    .unwrap();
    assert!(!g.snapshot.state.objects.contains_key(&well));
    let ability = g.snapshot.stack[0].object;
    assert!(g.snapshot.stack[0].kind.is_ability());
    assert!(g.snapshot.stack[1].kind.is_triggered_ability());
    zones::move_object(&d, &mut g.snapshot, ObjectId(3), Zone::Hand).unwrap();
    passes(&mut g);
    assert!(
        matches!(g.resolution_prompt(A).unwrap(), Some(ResolutionPrompt::PayMana { target, .. }) if target == ability)
    );
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: Some([1, 0, 0, 0, 0, 0])
                }
            }
        ),
        Err(Error::Payment)
    );
    assert_eq!(g.snapshot, before);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        },
    )
    .unwrap();
    assert!(g.snapshot.stack.is_empty());
    assert!(!g.snapshot.state.objects.contains_key(&well));
}

#[test]
fn multiple_wards_order_independently_and_skip_payment_after_target_is_countered() {
    let mut d = defs();
    d.set_targeting_restrictions(
        "creature",
        vec![
            TargetingRestriction::Ward { amount: 1 },
            TargetingRestriction::Ward { amount: 2 },
        ],
    )
    .unwrap();
    let mut g = game(&d);
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(ObjectId(3)),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    let prompt = g.trigger_prompt(B).unwrap().unwrap();
    assert_eq!(prompt.abilities.len(), 2);
    let order = prompt
        .abilities
        .into_iter()
        .map(|t| t.object)
        .collect::<Vec<_>>();
    g.act(B, &Action::OrderTriggers { abilities: order })
        .unwrap();
    passes(&mut g);
    assert!(
        matches!(g.resolution_prompt(A).unwrap(), Some(ResolutionPrompt::PayMana { cost, .. }) if cost.generic == 2)
    );
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        },
    )
    .unwrap();
    passes(&mut g);
    assert_eq!(g.resolution_prompt(A).unwrap(), None);
    assert!(g.snapshot.stack.is_empty());
    assert!(g.snapshot.damage.is_empty());
}

#[test]
fn ward_from_a_trigger_target_stacks_after_the_existing_apnap_batch() {
    let mut d = defs();
    d.set_targeting_restrictions("creature", vec![TargetingRestriction::Ward { amount: 1 }])
        .unwrap();
    let mut g = game(&d);
    triggers::queue_targeted(
        &mut g.snapshot,
        ObjectId(4),
        "creature".into(),
        A,
        Effect::Damage { amount: 1 },
    )
    .unwrap();
    triggers::queue(
        &mut g.snapshot,
        ObjectId(3),
        "creature".into(),
        B,
        vec![Instruction::GainLife { amount: 1 }],
    )
    .unwrap();
    triggers::prepare(&d, &mut g.snapshot).unwrap();
    let ability = g.trigger_target_prompt(A).unwrap().unwrap().ability.object;
    g.act(
        A,
        &Action::ChooseTriggerTarget {
            ability,
            target: Some(Target::Object(ObjectId(3))),
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.stack.len(), 3);
    assert!(
        matches!(&g.snapshot.stack[1].kind, SpellKind::TriggeredAbility { instructions, .. } if matches!(instructions.as_slice(), [Instruction::GainLife { amount: 1 }]))
    );
    assert!(
        matches!(&g.snapshot.stack[2].kind, SpellKind::TriggeredAbility { instructions, .. } if matches!(instructions.as_slice(), [Instruction::Ward { target, payer: A, amount: 1 }] if *target == ability))
    );
}

#[test]
fn ward_applies_to_a_copy_but_respects_uncounterability_and_own_targets() {
    let mut d = defs();
    d.set_targeting_restrictions("creature", vec![TargetingRestriction::Ward { amount: 1 }])
        .unwrap();
    let mut g = game(&d);
    let original = Spell {
        cost_choice: None,
        object: ObjectId(100),
        controller: A,
        kind: SpellKind::ReplicatedTargeted {
            target: Target::Object(ObjectId(4)),
            effect: Effect::Damage { amount: 2 },
            replicate_count: 1,
        },
    };
    stack_copy::copy_single(&d, &mut g.snapshot, A, &original, "blue", None).unwrap();
    assert_eq!(g.snapshot.stack.len(), 1);
    assert!(g.snapshot.waiting_triggers.is_empty());
    passes(&mut g);
    countering::grant_until_cleanup(&mut g.snapshot, A);
    stack_copy::copy_single(
        &d,
        &mut g.snapshot,
        A,
        &original,
        "blue",
        Some(Target::Object(ObjectId(3))),
    )
    .unwrap();
    triggers::prepare(&d, &mut g.snapshot).unwrap();
    assert_eq!(g.snapshot.stack.len(), 2);
    passes(&mut g);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::PayMana { payment: None },
        },
    )
    .unwrap();
    assert_eq!(g.snapshot.stack.len(), 1);
    passes(&mut g);
    assert_eq!(
        g.snapshot.damage,
        BTreeMap::from([(ObjectId(3), 2), (ObjectId(4), 2)])
    );
}

#[test]
fn only_blockers_matching_attacker_protection_are_excluded() {
    let mut d = defs();
    let mut blocker = d["creature"].clone();
    let Definition::Creature {
        cost,
        additional_types,
        ..
    } = &mut blocker
    else {
        unreachable!()
    };
    cost.required[Mana::Blue.index()] = 1;
    additional_types.insert(CardType::Artifact);
    d.insert("azure guard".into(), blocker);
    let mut g = game(&d);
    let attacker = ObjectId(4);
    let blue = g
        .snapshot
        .state
        .insert("azure guard".into(), B, Zone::Battlefield)
        .unwrap();
    let attack = combat::AttackState {
        destination: Some(Target::Player(B)),
        defending_player: Some(B),
        ..Default::default()
    };
    g.snapshot
        .turn
        .as_mut()
        .unwrap()
        .combat
        .attackers
        .insert(attacker, attack);
    let ordinary = Block {
        blocker: ObjectId(3),
        attacker,
    };
    let matching = Block {
        blocker: blue,
        attacker,
    };
    assert_eq!(
        combat::block_prompt(&d, &g.snapshot).legal_pairs,
        vec![ordinary.clone(), matching]
    );
    for protection in [blue_protection(), type_protection(CardType::Artifact)] {
        g.snapshot.targeting_grants.clear();
        grant(&mut g.snapshot, A, protection, false, true);
        assert_eq!(
            combat::block_prompt(&d, &g.snapshot).legal_pairs.as_slice(),
            std::slice::from_ref(&ordinary)
        );
    }
}

#[test]
fn card_type_protection_uses_last_known_types_for_targeting_and_damage() {
    let d = defs();
    for artifact in [false, true] {
        let mut g = game(&d);
        let source = ObjectId(4);
        let recipient = ObjectId(3);
        let target = Target::Object(recipient);
        if artifact {
            // The printed creature is only an artifact while on the battlefield.
            continuous::install(
                &d,
                &mut g.snapshot,
                source,
                A,
                continuous::Selection::Source,
                vec![layers::Change::AddTypesAndSubtypes {
                    types: [CardType::Artifact].into(),
                    subtypes: BTreeSet::new(),
                }],
                continuous::Duration::UntilSourceLeaves,
            )
            .unwrap();
        }
        triggers::queue(
            &mut g.snapshot,
            source,
            "creature".into(),
            A,
            vec![Instruction::Damage { target, amount: 1 }],
        )
        .unwrap();
        triggers::queue_targeted(
            &mut g.snapshot,
            source,
            "creature".into(),
            A,
            Effect::Damage { amount: 2 },
        )
        .unwrap();
        let order = g
            .snapshot
            .waiting_triggers
            .iter()
            .map(|t| t.object)
            .collect();
        triggers::prepare(&d, &mut g.snapshot).unwrap();
        g.act(A, &Action::OrderTriggers { abilities: order })
            .unwrap();
        let ability = g.trigger_target_prompt(A).unwrap().unwrap().ability.object;
        g.act(
            A,
            &Action::ChooseTriggerTarget {
                ability,
                target: Some(target),
            },
        )
        .unwrap();
        grant(
            &mut g.snapshot,
            B,
            type_protection(CardType::Artifact),
            false,
            true,
        );
        zones::move_object(&d, &mut g.snapshot, source, Zone::Exile).unwrap();
        passes(&mut g);
        assert_eq!(g.snapshot.damage.get(&recipient), (!artifact).then_some(&2));
        passes(&mut g);
        assert_eq!(g.snapshot.damage.get(&recipient), (!artifact).then_some(&3));
    }
}

#[test]
fn life_ward_rejects_unaffordable_payment_and_accepts_exact_life() {
    let mut d = defs();
    d.set_targeting_restrictions(
        "creature",
        vec![TargetingRestriction::WardWithCost(WardCost::Life(3))],
    )
    .unwrap();
    for life in [2, 3] {
        let mut g = game(&d);
        g.snapshot.state.life[A.index()] = life;
        let ward_target = Target::Object(ObjectId(3));
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target: ward_target,
                payment: [0, 1, 0, 0, 0, 0],
            },
        )
        .unwrap();
        let target = g.snapshot.stack[0].object;
        passes(&mut g);
        assert_eq!(
            g.resolution_prompt(A).unwrap(),
            Some(ResolutionPrompt::PayLife {
                actor: A,
                target,
                amount: 3,
                can_pay: life == 3
            })
        );
        let pay = Action::Resolve {
            choice: ResolutionChoice::PayLife { pay: true },
        };
        if life == 3 {
            g.act(A, &pay).unwrap();
            assert_eq!(g.snapshot.state.life[A.index()], 0);
            assert_eq!(g.snapshot.progress, Progress::Winner(B));
        } else {
            let before = g.snapshot.clone();
            assert_eq!(g.act(A, &pay), Err(Error::Payment));
            assert_eq!(g.snapshot, before);
            g.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::PayLife { pay: false },
                },
            )
            .unwrap();
            assert!(g.snapshot.stack.is_empty());
            assert_eq!(g.snapshot.state.life[A.index()], life);
        }
    }
}

#[test]
fn ward_requires_fixed_colors_and_colorless_alongside_generic_mana() {
    let mut d = defs();
    let required = [0, 0, 0, 1, 0, 1];
    d.set_targeting_restrictions(
        "creature",
        vec![TargetingRestriction::WardWithCost(WardCost::Mana {
            required,
            generic: 1,
        })],
    )
    .unwrap();
    let mut g = game(&d);
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(ObjectId(3)),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    let available = g.snapshot.mana[A.index()];
    let before = g.snapshot.clone();
    for payment in [[0, 1, 0, 2, 0, 0], [0, 1, 0, 0, 0, 2], required] {
        assert_eq!(
            g.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::PayMana {
                        payment: Some(payment)
                    },
                }
            ),
            Err(Error::Payment)
        );
        assert_eq!(g.snapshot, before);
    }
    let payment = [0, 1, 0, 1, 0, 1];
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::PayMana {
                payment: Some(payment),
            },
        },
    )
    .unwrap();
    assert_eq!(
        g.snapshot.mana[A.index()],
        std::array::from_fn(|i| available[i] - payment[i])
    );
    passes(&mut g);
    assert_eq!(g.snapshot.damage[&ObjectId(3)], 3);
}

#[test]
fn an_exchange_trigger_checks_protection_and_still_sacrifices_on_illegal_resolution() {
    let mut d = defs();
    let mut envoy = d["creature"].clone();
    let Definition::Creature { cost, .. } = &mut envoy else {
        unreachable!()
    };
    cost.required[Mana::Blue.index()] = 1;
    d.insert("azure envoy".into(), envoy);
    let mut g = game(&d);
    let source = g
        .snapshot
        .state
        .insert("azure envoy".into(), A, Zone::Battlefield)
        .unwrap();
    triggers::queue_targeted(
        &mut g.snapshot,
        source,
        "azure envoy".into(),
        A,
        Effect::ExchangeControlOrSacrificeSource,
    )
    .unwrap();
    triggers::prepare(&d, &mut g.snapshot).unwrap();
    let target = Target::Object(ObjectId(3));
    let prompt = g.trigger_target_prompt(A).unwrap().unwrap();
    assert_eq!(prompt.minimum, 0);
    assert_eq!(prompt.targets, [target]);
    g.act(
        A,
        &Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(target),
        },
    )
    .unwrap();
    grant(&mut g.snapshot, B, blue_protection(), false, true);
    passes(&mut g);
    assert_eq!(g.snapshot.state.objects[&ObjectId(3)].controller, B);
    assert!(
        g.snapshot
            .state
            .objects
            .values()
            .any(|o| o.card == "azure envoy" && o.zone == Zone::Graveyard)
    );
}
