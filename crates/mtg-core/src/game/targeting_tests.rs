//! Authored M01 mechanic fixtures, not translations of native original methods.
use super::*;
use Player::{One as A, Two as B};
fn defs() -> Definitions {
    Definitions::from([
        (
            "creature".into(),
            Definition::Creature {
                cost: ManaCost::default(),
                additional_types: BTreeSet::new(),
                abilities: CreatureAbilities::default(),
                keywords: BTreeSet::new(),
                stats: Stats::Fixed {
                    power: 2,
                    toughness: 8,
                },
            },
        ),
        (
            "blue".into(),
            Definition::Instant {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "grant".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                    restriction: TargetingRestriction::HexproofFromColors(BTreeSet::from([
                        Color::Blue,
                        Color::Black,
                    ])),
                    player: true,
                    permanents: true,
                }],
            },
        ),
        (
            "divide".into(),
            Definition::DividedCreatureDamage {
                cost: ManaCost {
                    required: [0, 1, 0, 0, 0, 0],
                    ..Default::default()
                },
                timing: SpellTiming::Instant,
                amount: 4,
                minimum_targets: 1,
                alternative: None,
            },
        ),
        (
            "bauble".into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                static_abilities: BTreeSet::new(),
                ability: Some(ArtifactAbility::LookAndDelayedDraw { look: 1, draw: 1 }),
            },
        ),
    ])
}
fn setup() -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            SetupObject {
                card: "blue".into(),
                owner: A,
                zone: Zone::Hand,
            },
            SetupObject {
                card: "grant".into(),
                owner: B,
                zone: Zone::Hand,
            },
            SetupObject {
                card: "creature".into(),
                owner: B,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "creature".into(),
                owner: A,
                zone: Zone::Battlefield,
            },
            SetupObject {
                card: "divide".into(),
                owner: A,
                zone: Zone::Hand,
            },
            SetupObject {
                card: "bauble".into(),
                owner: A,
                zone: Zone::Battlefield,
            },
        ],
    }
}
fn game(defs: &Definitions) -> Game<'_> {
    let mut g = Game::with_turns(defs, &setup()).unwrap();
    g.snapshot.mana = [[9; 6]; 2];
    g
}
fn passes(g: &mut Game<'_>) {
    let actor = g.snapshot.state.priority;
    g.act(actor, &Action::Pass).unwrap();
    g.act(actor.opponent(), &Action::Pass).unwrap();
}
fn grant_response(g: &mut Game<'_>) {
    g.act(A, &Action::Pass).unwrap();
    g.act(
        B,
        &Action::CastSpell {
            spell: ObjectId(2),
            payment: [0; 6],
        },
    )
    .unwrap();
    passes(g);
}
#[test]
fn color_overlap_controller_and_shroud_matrix() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::HexproofFromColors(BTreeSet::from([Color::Blue, Color::Black])),
        true,
        true,
    );
    for target in [Target::Player(B), Target::Object(ObjectId(3))] {
        for (colors, blocked) in [
            (BTreeSet::new(), false),
            (BTreeSet::from([Color::Red]), false),
            (BTreeSet::from([Color::Blue]), true),
            (BTreeSet::from([Color::Black, Color::Green]), true),
        ] {
            assert_eq!(
                permits(
                    &d,
                    &g.snapshot,
                    &Source {
                        object: None,
                        controller: A,
                        is_ability: false,
                        qualities: SourceQualities {
                            colors: colors.clone(),
                            ..Default::default()
                        }
                    },
                    target
                ),
                !blocked
            );
            assert!(permits(
                &d,
                &g.snapshot,
                &Source {
                    object: None,
                    controller: B,
                    is_ability: false,
                    qualities: SourceQualities {
                        colors,
                        ..Default::default()
                    }
                },
                target
            ));
        }
    }
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Shroud,
        true,
        false,
    );
    assert!(!permits(
        &d,
        &g.snapshot,
        &Source::card(&d, B, "blue"),
        Target::Player(B)
    ));
}
#[test]
fn prompt_filters_and_rejected_cast_are_atomic_for_both_observers() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        true,
        true,
    );
    let prompt = g.cast_prompt(A, ObjectId(1)).unwrap();
    assert!(!prompt.targets.contains(&Target::Player(B)));
    assert!(!prompt.targets.contains(&Target::Object(ObjectId(3))));
    assert!(prompt.targets.contains(&Target::Player(A)));
    let before = serde_json::to_vec(g.snapshot()).unwrap();
    let views = [g.observe(A), g.observe(B)];
    assert_eq!(
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Player(B),
                payment: [0, 1, 0, 0, 0, 0]
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(serde_json::to_vec(g.snapshot()).unwrap(), before);
    assert_eq!([g.observe(A), g.observe(B)], views);
}
#[test]
fn resolution_rechecks_player_and_permanent_targets() {
    for target in [Target::Player(B), Target::Object(ObjectId(3))] {
        let d = defs();
        let mut g = game(&d);
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target,
                payment: [0, 1, 0, 0, 0, 0],
            },
        )
        .unwrap();
        grant_response(&mut g);
        passes(&mut g);
        assert_eq!(g.snapshot.state.life, [20, 20]);
        assert!(g.snapshot.damage.is_empty());
        assert!(g.snapshot.stack.is_empty());
    }
}
#[test]
fn divided_damage_rechecks_individually_without_redistribution() {
    let d = defs();
    let mut g = game(&d);
    g.act(
        A,
        &Action::CastDividedDamage {
            spell: ObjectId(5),
            assignments: vec![
                DamageAllocation {
                    target: ObjectId(3),
                    amount: 1,
                },
                DamageAllocation {
                    target: ObjectId(4),
                    amount: 3,
                },
            ],
            payment: CastPayment::Mana([0, 1, 0, 0, 0, 0]),
        },
    )
    .unwrap();
    grant_response(&mut g);
    passes(&mut g);
    assert_eq!(g.snapshot.damage.get(&ObjectId(3)), None);
    assert_eq!(g.snapshot.damage.get(&ObjectId(4)), Some(&3));
}
#[test]
fn divided_prompt_and_illegal_assignment_reject_before_payment() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        true,
        true,
    );
    assert_eq!(
        g.divided_damage_prompt(A, ObjectId(5)).unwrap().candidates,
        vec![ObjectId(4)]
    );
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::CastDividedDamage {
                spell: ObjectId(5),
                assignments: vec![
                    DamageAllocation {
                        target: ObjectId(3),
                        amount: 1
                    },
                    DamageAllocation {
                        target: ObjectId(4),
                        amount: 3
                    }
                ],
                payment: CastPayment::Mana([0, 1, 0, 0, 0, 0])
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot, before);
}
#[test]
fn fixed_grants_survive_control_change_but_not_new_objects() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        false,
        true,
    );
    let source_a = Source::card(&d, A, "blue");
    let source_b = Source::card(&d, B, "blue");
    assert!(!permits(
        &d,
        &g.snapshot,
        &source_a,
        Target::Object(ObjectId(3))
    ));
    control::gain(&mut g.snapshot, ObjectId(3), A);
    assert!(permits(
        &d,
        &g.snapshot,
        &source_a,
        Target::Object(ObjectId(3))
    ));
    assert!(!permits(
        &d,
        &g.snapshot,
        &source_b,
        Target::Object(ObjectId(3))
    ));
    let entrant = g
        .snapshot
        .state
        .insert("creature".into(), B, Zone::Battlefield)
        .unwrap();
    assert!(permits(&d, &g.snapshot, &source_a, Target::Object(entrant)));
    zones::move_object(&d, &mut g.snapshot, ObjectId(3), Zone::Hand).unwrap();
    let hand = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "creature" && o.zone == Zone::Hand)
        .unwrap()
        .id;
    zones::move_object(&d, &mut g.snapshot, hand, Zone::Battlefield).unwrap();
    let returned = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| {
            o.card == "creature"
                && o.zone == Zone::Battlefield
                && o.id != ObjectId(4)
                && o.id != entrant
        })
        .unwrap()
        .id;
    assert_ne!(returned, ObjectId(3));
    assert!(permits(
        &d,
        &g.snapshot,
        &source_a,
        Target::Object(returned)
    ));
}
#[test]
fn cleanup_expires_grants_and_observations_are_public() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        true,
        true,
    );
    assert_eq!(
        g.observe(A).targeting_restrictions,
        g.observe(B).targeting_restrictions
    );
    assert_eq!(g.observe(A).targeting_restrictions.len(), 2);
    g.snapshot.turn.as_mut().unwrap().step = Step::End;
    passes(&mut g);
    assert!(g.snapshot.targeting_grants.is_empty());
    assert!(g.observe(A).targeting_restrictions.is_empty());
}
#[test]
fn ability_uses_source_colors_and_ability_controller_even_when_source_is_gone() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::HexproofFromColors(BTreeSet::from([Color::Blue])),
        true,
        false,
    );
    let ability = Spell {
        cost_choice: None,
        object: ObjectId(99),
        controller: A,
        kind: SpellKind::TargetedAbility {
            source: ObjectId(1),
            source_card: "blue".into(),
            target: Target::Player(B),
            effect: Effect::Damage { amount: 1 },
        },
    };
    zones::move_object(&d, &mut g.snapshot, ObjectId(1), Zone::Graveyard).unwrap();
    assert!(!permits(
        &d,
        &g.snapshot,
        &Source::stack(&d, &g.snapshot, &ability),
        Target::Player(B)
    ));
    let mut own = ability.clone();
    own.controller = B;
    assert!(permits(
        &d,
        &g.snapshot,
        &Source::stack(&d, &g.snapshot, &own),
        Target::Player(B)
    ));
}
#[test]
fn bauble_invalid_target_prevents_look_and_delayed_draw() {
    let d = defs();
    let mut g = game(&d);
    g.act(
        A,
        &Action::ActivateArtifact {
            source: ObjectId(6),
            target: B,
        },
    )
    .unwrap();
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        true,
        false,
    );
    passes(&mut g);
    assert!(g.snapshot.delayed_triggers.is_empty());
    assert!(g.resolution_prompt(A).unwrap().is_none());
}
#[test]
fn printed_metadata_merges_serializes_and_clears_on_replacement() {
    let mut d = defs();
    d.set_targeting_restrictions("creature", vec![TargetingRestriction::Hexproof])
        .unwrap();
    let mut merged = Definitions::default();
    merged.extend_disjoint(&d).unwrap();
    assert_eq!(merged, d);
    assert_eq!(
        serde_json::from_slice::<Definitions>(&serde_json::to_vec(&d).unwrap()).unwrap(),
        d
    );
    let mut g = game(&d);
    assert!(
        !g.cast_prompt(A, ObjectId(1))
            .unwrap()
            .targets
            .contains(&Target::Object(ObjectId(3)))
    );
    assert!(
        g.cast_prompt(A, ObjectId(1))
            .unwrap()
            .targets
            .contains(&Target::Object(ObjectId(4)))
    );
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Shroud,
        true,
        false,
    );
    let replacement = d["creature"].clone();
    d.insert("creature".into(), replacement);
    assert!(d.targeting_restrictions("creature").is_empty());
}
#[test]
fn replicate_keeps_old_illegal_target_but_rejects_illegal_new_target_atomically() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        true,
        false,
    );
    let original = Spell {
        cost_choice: None,
        object: ObjectId(100),
        controller: A,
        kind: SpellKind::ReplicatedTargeted {
            target: Target::Player(B),
            effect: Effect::Damage { amount: 3 },
            replicate_count: 1,
        },
    };
    let before = g.snapshot.clone();
    assert_eq!(
        stack_copy::copy_single(
            &d,
            &mut g.snapshot,
            A,
            &original,
            "blue",
            Some(Target::Player(B))
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot, before);
    stack_copy::copy_single(&d, &mut g.snapshot, A, &original, "blue", None).unwrap();
    passes(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 20]);
}
#[test]
fn targeted_trigger_resolution_rechecks_hexproof_using_source_colors() {
    let d = defs();
    let mut g = game(&d);
    let trigger = Spell {
        cost_choice: None,
        object: ObjectId(100),
        controller: A,
        kind: SpellKind::TargetedTrigger {
            source: ObjectId(1),
            source_card: "blue".into(),
            target: Some(Target::Player(B)),
            effect: Effect::Damage { amount: 3 },
        },
    };
    g.snapshot.stack.push(trigger);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::HexproofFromColors(BTreeSet::from([Color::Blue])),
        true,
        false,
    );
    passes(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 20]);
}
#[test]
fn live_ability_source_control_change_does_not_change_ability_controller() {
    let mut d = defs();
    d.insert(
        "source".into(),
        Definition::Creature {
            cost: ManaCost {
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            additional_types: BTreeSet::new(),
            abilities: CreatureAbilities::default(),
            keywords: BTreeSet::new(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 8,
            },
        },
    );
    let mut g = game(&d);
    let source = g
        .snapshot
        .state
        .insert("source".into(), A, Zone::Battlefield)
        .unwrap();
    g.snapshot.stack.push(Spell {
        cost_choice: None,
        object: ObjectId(99),
        controller: A,
        kind: SpellKind::TargetedAbility {
            source,
            source_card: "source".into(),
            target: Target::Player(B),
            effect: Effect::Damage { amount: 3 },
        },
    });
    control::gain(&mut g.snapshot, source, B);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::HexproofFromColors(BTreeSet::from([Color::Blue])),
        true,
        false,
    );
    passes(&mut g);
    assert_eq!(g.snapshot.state.life, [20, 20]);
}
#[test]
fn pending_trigger_and_modal_prompts_share_restrictions_and_reject_atomically() {
    let mut d = defs();
    d.insert(
        "modal".into(),
        Definition::ModalSpell {
            cost: ManaCost {
                required: [0, 1, 0, 0, 0, 0],
                ..Default::default()
            },
            timing: SpellTiming::Instant,
            modes: vec![Effect::Damage { amount: 1 }],
        },
    );
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        true,
        true,
    );
    let spell = g
        .snapshot
        .state
        .insert("modal".into(), A, Zone::Hand)
        .unwrap();
    assert!(
        !g.mode_cast_prompt(A, spell, 0)
            .unwrap()
            .targets
            .contains(&Target::Object(ObjectId(3)))
    );
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::CastMode {
                spell,
                mode: 0,
                target: Target::Object(ObjectId(3)),
                payment: [0, 1, 0, 0, 0, 0]
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot, before);
    g.snapshot.ordered_triggers.push_back(Spell {
        cost_choice: None,
        object: ObjectId(100),
        controller: A,
        kind: SpellKind::PendingTargetedTrigger {
            source: ObjectId(1),
            source_card: "blue".into(),
            effect: Effect::Damage { amount: 1 },
        },
    });
    let prompt = g.trigger_target_prompt(A).unwrap().unwrap();
    assert!(!prompt.targets.contains(&Target::Player(B)));
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Player(B))
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot, before);
}
#[test]
fn shroud_blocks_targeted_equip_but_does_not_remove_existing_attachments() {
    let mut d = defs();
    d.insert(
        "equipment".into(),
        Definition::Equipment {
            cost: ManaCost::default(),
            equip_cost: ManaCost::default(),
            power: 1,
            toughness: 0,
            keywords: BTreeSet::new(),
            cast_triggers: vec![],
        },
    );
    let mut g = game(&d);
    let equipment = g
        .snapshot
        .state
        .insert("equipment".into(), A, Zone::Battlefield)
        .unwrap();
    attachments::attach(
        &d,
        &mut g.snapshot,
        equipment,
        ObjectId(4),
        attachments::Kind::Equipment,
    );
    grant(
        &mut g.snapshot,
        A,
        TargetingRestriction::Shroud,
        false,
        true,
    );
    assert_eq!(
        g.snapshot.state.objects[&equipment].attached_to,
        Some(ObjectId(4))
    );
    g.snapshot.turn.as_mut().unwrap().step = Step::PrecombatMain;
    assert!(g.equip_prompt(A, equipment).unwrap().targets.is_empty());
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::Equip {
                source: equipment,
                target: ObjectId(4),
                payment: [0; 6]
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot, before);
}
#[test]
fn activated_land_prompt_and_submission_enforce_current_target_controller() {
    let mut d = defs();
    d.mark_legendary("creature").unwrap();
    d.insert(
        "land".into(),
        Definition::ActivatedLand {
            cost: LandActivationCost::Tap,
            mana: Mana::Blue,
            effect: Effect::ReturnLegendaryCreature,
        },
    );
    let mut g = game(&d);
    let source = g
        .snapshot
        .state
        .insert("land".into(), A, Zone::Battlefield)
        .unwrap();
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        false,
        true,
    );
    let prompt = g.activation_prompt(A, source).unwrap();
    assert!(!prompt.targets.contains(&Target::Object(ObjectId(3))));
    assert!(prompt.targets.contains(&Target::Object(ObjectId(4))));
    let before = g.snapshot.clone();
    assert_eq!(
        g.act(
            A,
            &Action::ActivateLand {
                source,
                target: Target::Object(ObjectId(3))
            }
        ),
        Err(Error::Target)
    );
    assert_eq!(g.snapshot, before);
    control::gain(&mut g.snapshot, ObjectId(3), A);
    assert!(
        g.activation_prompt(A, source)
            .unwrap()
            .targets
            .contains(&Target::Object(ObjectId(3)))
    );
}
#[test]
fn all_divided_targets_illegal_leaves_every_assignment_unchanged() {
    let d = defs();
    let mut g = game(&d);
    g.act(
        A,
        &Action::CastDividedDamage {
            spell: ObjectId(5),
            assignments: vec![
                DamageAllocation {
                    target: ObjectId(3),
                    amount: 2,
                },
                DamageAllocation {
                    target: ObjectId(4),
                    amount: 2,
                },
            ],
            payment: CastPayment::Mana([0, 1, 0, 0, 0, 0]),
        },
    )
    .unwrap();
    grant(
        &mut g.snapshot,
        A,
        TargetingRestriction::Shroud,
        false,
        true,
    );
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Shroud,
        false,
        true,
    );
    passes(&mut g);
    assert!(g.snapshot.damage.is_empty());
    assert!(g.snapshot.stack.is_empty());
}
#[test]
fn zone_changed_target_is_not_replaced_by_a_returned_fresh_identity() {
    let d = defs();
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
    zones::move_object(&d, &mut g.snapshot, ObjectId(3), Zone::Hand).unwrap();
    let hand = g
        .snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == "creature" && o.zone == Zone::Hand)
        .unwrap()
        .id;
    zones::move_object(&d, &mut g.snapshot, hand, Zone::Battlefield).unwrap();
    passes(&mut g);
    assert!(g.snapshot.damage.is_empty());
}
#[test]
fn permanent_hexproof_does_not_protect_its_stack_ability_or_turn_it_into_a_spell() {
    let d = defs();
    let mut g = game(&d);
    grant(
        &mut g.snapshot,
        B,
        TargetingRestriction::Hexproof,
        false,
        true,
    );
    g.snapshot.stack.push(Spell {
        cost_choice: None,
        object: ObjectId(99),
        controller: B,
        kind: SpellKind::TargetedAbility {
            source: ObjectId(3),
            source_card: "creature".into(),
            target: Target::Player(A),
            effect: Effect::Damage { amount: 1 },
        },
    });
    let source = Source::card(&d, A, "blue");
    assert!(!spell_target(
        &d,
        &g.snapshot,
        &source,
        &Effect::DamageCreature { amount: 1 },
        Target::Object(ObjectId(3))
    ));
    assert!(spell_target(
        &d,
        &g.snapshot,
        &source,
        &Effect::CounterAbility,
        Target::Object(ObjectId(99))
    ));
    assert!(!spell_target(
        &d,
        &g.snapshot,
        &source,
        &Effect::Counter,
        Target::Object(ObjectId(99))
    ));
}

#[path = "targeting_shared_native_tests.rs"]
mod shared_native;

#[path = "targeting_tests/m04.rs"]
mod m04;
