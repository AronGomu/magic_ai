use super::super::*;
use Player::{One as A, Two as B};

fn enchantment(abilities: BTreeSet<StaticAbility>) -> Definition {
    Definition::Enchantment {
        cost: ManaCost::default(),
        static_abilities: abilities,
        enter_triggers: vec![],
        cast_triggers: vec![],
    }
}
fn creature(types: BTreeSet<CardType>, keywords: BTreeSet<Keyword>) -> Definition {
    Definition::Creature {
        additional_types: types,
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 3,
            toughness: 3,
        },
        keywords,
        abilities: Default::default(),
    }
}
fn defs() -> Definitions {
    let mut defs = Definitions::from([
        (
            "gust".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::DestroyArtifactsAndEnchantments {
                    life_per_destroyed: 2,
                }],
            },
        ),
        (
            "mortal".into(),
            creature([CardType::Artifact].into(), BTreeSet::new()),
        ),
        (
            "steel".into(),
            creature(
                [CardType::Artifact].into(),
                [Keyword::Indestructible].into(),
            ),
        ),
        (
            "both".into(),
            creature(
                [CardType::Artifact, CardType::Enchantment].into(),
                BTreeSet::new(),
            ),
        ),
        ("bear".into(), creature(BTreeSet::new(), BTreeSet::new())),
        (
            "lock".into(),
            enchantment([StaticAbility::PlayersCantGainLife].into()),
        ),
        ("rip".into(), enchantment(BTreeSet::new())),
        ("leyline".into(), enchantment(BTreeSet::new())),
        (
            "token".into(),
            Definition::TokenCreature {
                additional_types: [CardType::Artifact].into(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: BTreeSet::new(),
                subtypes: BTreeSet::new(),
                keywords: BTreeSet::new(),
                abilities: Default::default(),
            },
        ),
    ]);
    defs.set_death_watchers(
        "mortal",
        vec![DeathWatcher {
            subject: DeathSubject::This,
            controller: EntryController::Any,
            nontoken: false,
            subtypes: BTreeSet::new(),
            ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 3 }]),
        }],
    )
    .unwrap();
    for (name, player, include_tokens) in [
        ("rip", ReplacementPlayer::Any, true),
        ("leyline", ReplacementPlayer::Opponent, false),
    ] {
        defs.set_graveyard_replacements(
            name,
            vec![GraveyardReplacement {
                counter: None,
                player,
                include_tokens,
            }],
        )
        .unwrap();
    }
    defs
}
fn setup(permanents: &[(&str, Player)]) -> Setup {
    Setup {
        active: A,
        life: [20; 2],
        objects: std::iter::once(SetupObject {
            card: "gust".into(),
            owner: A,
            zone: Zone::Hand,
        })
        .chain(permanents.iter().map(|(card, owner)| SetupObject {
            card: (*card).into(),
            owner: *owner,
            zone: Zone::Battlefield,
        }))
        .collect(),
    }
}
fn cast(g: &mut Game<'_>) {
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
}
fn resolve(g: &mut Game<'_>) {
    let actor = g.snapshot.state.priority;
    g.act(actor, &Action::Pass).unwrap();
    g.act(actor.opponent(), &Action::Pass).unwrap();
}
fn zone(g: &Game<'_>, card: &str) -> Option<Zone> {
    g.snapshot
        .state
        .objects
        .values()
        .find(|o| o.card == card)
        .map(|o| o.zone)
}

#[test]
fn destruction_life_loss_uses_the_targets_last_battlefield_mana_value() {
    let mut defs = defs();
    defs.insert(
        "removal".into(),
        Definition::TargetedSpell {
            cost: ManaCost::default(),
            timing: SpellTiming::Sorcery,
            effect: Effect::DestroyOpponentPermanentAndLoseLife {
                types: [CardType::Creature, CardType::Enchantment].into(),
            },
        },
    );
    defs.insert(
        "template".into(),
        Definition::Creature {
            cost: ManaCost {
                generic: 5,
                ..Default::default()
            },
            additional_types: BTreeSet::new(),
            stats: Stats::Fixed {
                power: 3,
                toughness: 3,
            },
            keywords: BTreeSet::new(),
            abilities: Default::default(),
        },
    );
    defs.insert(
        "payment lock".into(),
        enchantment([StaticAbility::PlayersCantPayLife].into()),
    );
    let mut setup = setup(&[("bear", B), ("template", A), ("payment lock", B)]);
    setup.objects[0].card = "removal".into();
    let mut g = Game::with_turns(&defs, &setup).unwrap();
    let target = ObjectId(2);
    g.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(target),
            payment: [0; 6],
        },
    )
    .unwrap();
    assert_eq!(
        g.snapshot
            .mana_value(&defs, &g.snapshot.state.objects[&target]),
        0
    );

    // Apply an intervening copy to the same battlefield object while removal is on the stack.
    permanent_copy::resolve(&defs, &mut g.snapshot, target, ObjectId(3), ObjectId(0)).unwrap();
    assert_eq!(
        g.snapshot
            .mana_value(&defs, &g.snapshot.state.objects[&target]),
        5
    );
    assert_eq!(life::payable(&defs, &g.snapshot, A), 0);
    assert_eq!(g.snapshot.state.life, [20, 20]);
    resolve(&mut g);

    assert_eq!(g.snapshot.state.life, [15, 20]);
    assert!(!g.snapshot.state.objects.contains_key(&target));
    assert_eq!(zone(&g, "bear"), Some(Zone::Graveyard));
    assert_eq!(zone(&g, "template"), Some(Zone::Battlefield));
    assert_eq!(zone(&g, "removal"), Some(Zone::Graveyard));
}

#[test]
fn targeted_artifact_or_enchantment_destruction_uses_current_types() {
    let mut defs = defs();
    defs.insert(
        "remove".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::DestroyArtifactOrEnchantment,
        },
    );
    defs.insert(
        "change".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: None,
                changes: vec![layers::Change::Types {
                    add: BTreeSet::new(),
                    remove: [CardType::Artifact].into(),
                }],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    let mut setup = setup(&[("mortal", B), ("lock", B), ("bear", B), ("both", B)]);
    setup.objects[0].card = "remove".into();
    setup.objects.push(SetupObject {
        card: "change".into(),
        owner: B,
        zone: Zone::Hand,
    });
    for (target, respond) in [
        (ObjectId(2), true),
        (ObjectId(3), false),
        (ObjectId(5), true),
    ] {
        let mut g = Game::with_turns(&defs, &setup).unwrap();
        assert_eq!(
            g.cast_prompt(A, ObjectId(1)).unwrap().targets,
            [ObjectId(2), ObjectId(3), ObjectId(5)].map(Target::Object),
        );
        let action = |spell, id| Action::Cast {
            spell: ObjectId(spell),
            target: Target::Object(id),
            payment: [0; 6],
        };
        assert_eq!(g.act(A, &action(1, ObjectId(4))), Err(Error::Target));
        g.act(A, &action(1, target)).unwrap();
        if respond {
            g.act(A, &Action::Pass).unwrap();
            g.act(B, &action(6, target)).unwrap();
            resolve(&mut g);
        }
        resolve(&mut g);
        assert_eq!(zone(&g, "remove"), Some(Zone::Graveyard));
        // A dual-type permanent remains legal after losing just one type.
        let expected = if target == ObjectId(2) {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(
            zone(&g, &setup.objects[target.0 as usize - 1].card),
            Some(expected)
        );
    }
}

#[test]
fn destruction_counts_each_success_once_and_life_gain_precedes_death_triggers() {
    let defs = defs();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[
            ("mortal", A),
            ("steel", B),
            ("lock", B),
            ("both", A),
            ("bear", B),
            ("token", A),
        ]),
    )
    .unwrap();
    cast(&mut g);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [28, 20]);
    for card in ["gust", "mortal", "lock", "both"] {
        assert_eq!(zone(&g, card), Some(Zone::Graveyard));
    }
    for card in ["steel", "bear"] {
        assert_eq!(zone(&g, card), Some(Zone::Battlefield));
    }
    assert_eq!(zone(&g, "token"), None);
    assert_eq!(g.snapshot.stack.len(), 1);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [31, 20]);
}

#[test]
fn departing_rip_replaces_itself_and_every_other_destruction_but_not_spell_cleanup() {
    let defs = defs();
    let mut g = Game::with_turns(&defs, &setup(&[("mortal", A), ("lock", B), ("rip", B)])).unwrap();
    cast(&mut g);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [26, 20]);
    for card in ["mortal", "lock", "rip"] {
        assert_eq!(zone(&g, card), Some(Zone::Exile));
    }
    assert_eq!(zone(&g, "gust"), Some(Zone::Graveyard));
    assert!(g.snapshot.stack.is_empty());
}

#[test]
fn overlapping_departing_replacements_keep_the_whole_batch_uncommitted_until_choices_finish() {
    let defs = defs();
    let mut g = Game::with_turns(
        &defs,
        &setup(&[("mortal", A), ("lock", B), ("rip", A), ("leyline", B)]),
    )
    .unwrap();
    cast(&mut g);
    resolve(&mut g);
    for expected in [ObjectId(2), ObjectId(4)] {
        let prompt = g.replacement_prompt(A).unwrap().unwrap();
        assert_eq!(prompt.actor, A);
        assert!(
            matches!(prompt.event, ReplacementEvent::Zone { object, .. } if object == expected)
        );
        assert_eq!(prompt.effects.len(), 2);
        assert_eq!(g.snapshot.state.life, [20; 2]);
        for card in ["mortal", "lock", "rip", "leyline"] {
            assert_eq!(zone(&g, card), Some(Zone::Battlefield));
        }
        let before = g.snapshot.clone();
        let effect = prompt.effects[1].id;
        assert!(g.act(B, &Action::ChooseReplacement { effect }).is_err());
        assert_eq!(g.snapshot, before);
        g.act(A, &Action::ChooseReplacement { effect }).unwrap();
    }
    assert!(g.replacement_prompt(A).unwrap().is_none());
    assert_eq!(g.snapshot.state.life, [28, 20]);
    for card in ["mortal", "lock", "rip", "leyline"] {
        assert_eq!(zone(&g, card), Some(Zone::Exile));
    }
    assert_eq!(zone(&g, "gust"), Some(Zone::Graveyard));
}

#[test]
fn capacity_failure_rolls_back_destruction_life_and_pending_triggers() {
    let defs = defs();
    let mut initial = setup(&[("mortal", A)]);
    initial.life[0] = i32::MAX;
    let mut g = Game::with_turns(&defs, &initial).unwrap();
    cast(&mut g);
    g.act(A, &Action::Pass).unwrap();
    let before = g.snapshot.clone();
    assert_eq!(g.act(B, &Action::Pass), Err(Error::Capacity));
    assert_eq!(g.snapshot, before);
}

#[test]
fn life_prohibition_applies_to_both_players_only_while_source_is_on_battlefield() {
    let defs = defs();
    let mut g = Game::with_turns(&defs, &setup(&[("lock", B)])).unwrap();
    for player in [A, B] {
        life::gain(&defs, &mut g.snapshot, player, u32::MAX).unwrap();
    }
    assert_eq!(g.snapshot.state.life, [20; 2]);
    zones::move_object(&defs, &mut g.snapshot, ObjectId(2), Zone::Graveyard).unwrap();
    life::gain(&defs, &mut g.snapshot, A, 3).unwrap();
    assert_eq!(g.snapshot.state.life, [23, 20]);
}

#[test]
fn surviving_indestructible_prohibition_blocks_gust_and_the_later_death_trigger() {
    let mut defs = defs();
    let mut lock = creature(
        [CardType::Artifact].into(),
        [Keyword::Indestructible].into(),
    );
    let Definition::Creature { abilities, .. } = &mut lock else {
        unreachable!()
    };
    abilities
        .static_abilities
        .insert(StaticAbility::PlayersCantGainLife);
    defs.insert("steel lock".into(), lock);
    let mut g = Game::with_turns(&defs, &setup(&[("mortal", A), ("steel lock", B)])).unwrap();
    cast(&mut g);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [20; 2]);
    assert_eq!(zone(&g, "steel lock"), Some(Zone::Battlefield));
    assert_eq!(g.snapshot.stack.len(), 1);
    resolve(&mut g);
    assert_eq!(g.snapshot.state.life, [20; 2]);
}

#[test]
fn combat_lifelink_uses_the_same_prohibition_as_spells_and_triggers() {
    let mut defs = defs();
    defs.insert(
        "vampire".into(),
        creature(BTreeSet::new(), [Keyword::Lifelink].into()),
    );
    for blocked in [false, true] {
        let mut initial = setup(&[("vampire", A)]);
        if blocked {
            initial.objects.push(SetupObject {
                card: "lock".into(),
                owner: B,
                zone: Zone::Battlefield,
            });
        }
        let mut g = Game::with_turns(&defs, &initial).unwrap();
        combat::declare_attackers(&defs, &mut g.snapshot, &[ObjectId(2)]).unwrap();
        combat::declare_blockers(&defs, &mut g.snapshot, &[]).unwrap();
        combat::begin_damage(&defs, &mut g.snapshot, false);
        combat::assign_damage(
            &defs,
            &mut g.snapshot,
            A,
            &[DamageAssignment {
                source: ObjectId(2),
                damage: vec![DamagePortion {
                    recipient: Target::Player(B),
                    amount: 3,
                }],
            }],
        )
        .unwrap();
        combat::assign_damage(&defs, &mut g.snapshot, B, &[]).unwrap();
        assert_eq!(g.snapshot.state.life, [if blocked { 20 } else { 23 }, 17]);
    }
}

#[test]
fn swords_uses_the_shared_life_rule_after_exiling_its_target() {
    let mut defs = defs();
    defs.insert(
        "swords".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ExileCreatureAndGainLife,
        },
    );
    let mut blocker = creature(BTreeSet::new(), BTreeSet::new());
    let Definition::Creature { abilities, .. } = &mut blocker else {
        unreachable!()
    };
    abilities
        .static_abilities
        .insert(StaticAbility::PlayersCantGainLife);
    defs.insert("blocker".into(), blocker);
    for (target, expected) in [(ObjectId(2), [20, 20]), (ObjectId(3), [20, 23])] {
        let mut initial = setup(&[("bear", A), ("blocker", B)]);
        initial.objects[0].card = "swords".into();
        let mut g = Game::with_turns(&defs, &initial).unwrap();
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Object(target),
                payment: [0; 6],
            },
        )
        .unwrap();
        resolve(&mut g);
        assert_eq!(g.snapshot.state.life, expected);
    }
}

#[test]
fn regeneration_shield_does_not_replace_zero_toughness_or_survive_cleanup() {
    let mut defs = defs();
    let mut warded = creature(BTreeSet::new(), BTreeSet::new());
    let Definition::Creature { abilities, .. } = &mut warded else {
        unreachable!()
    };
    abilities
        .enter_triggers
        .push(EntryTrigger::Instructions(vec![
            Instruction::RegenerateSource,
        ]));
    defs.insert("warded".into(), warded);
    // Setup orders the original hand objects first and allocates a fresh
    // identity for the cast, the entrant, and then the entry trigger.
    let initial = Setup {
        active: A,
        life: [20; 2],
        objects: ["warded", "shrink"]
            .into_iter()
            .map(|card| SetupObject {
                card: card.into(),
                owner: A,
                zone: Zone::Hand,
            })
            .collect(),
    };
    defs.insert(
        "shrink".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![Instruction::ContinuousEffect {
                selection: continuous::Selection::Object(ObjectId(4)),
                changes: vec![layers::Change::BaseStats(0, 0)],
                duration: continuous::Duration::UntilCleanup,
            }],
        },
    );
    for shrink in [true, false] {
        let mut g = Game::with_turns(&defs, &initial).unwrap();
        g.act(
            A,
            &Action::CastCreature {
                spell: ObjectId(1),
                payment: [0; 6],
            },
        )
        .unwrap();
        resolve(&mut g);
        resolve(&mut g);
        assert_eq!(g.snapshot.regeneration_shields[0].target, ObjectId(4));
        if shrink {
            g.act(
                A,
                &Action::CastSpell {
                    spell: ObjectId(2),
                    payment: [0; 6],
                },
            )
            .unwrap();
        } else {
            g.snapshot.turn.as_mut().unwrap().step = Step::End;
        }
        resolve(&mut g);
        assert!(g.snapshot.regeneration_shields.is_empty());
        assert_eq!(
            zone(&g, "warded"),
            Some(if shrink {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            })
        );
    }
}

#[test]
fn conditional_enchantment_life_loss_uses_current_types_and_actual_destruction() {
    let mut defs = defs();
    defs.insert(
        "technique".into(),
        Definition::TargetedSpell {
            cost: ManaCost::default(),
            timing: SpellTiming::Sorcery,
            effect: Effect::DestroyCreatureOrEnchantment {
                life_if_enchantment: 2,
            },
        },
    );
    defs.insert(
        "indestructible enchantment creature".into(),
        creature(
            [CardType::Enchantment].into(),
            [Keyword::Indestructible].into(),
        ),
    );
    defs.insert(
        "regenerate".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::RegeneratePermanent,
        },
    );
    defs.insert(
        "make enchantment".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: None,
                changes: vec![layers::Change::Types {
                    add: [CardType::Enchantment].into(),
                    remove: BTreeSet::new(),
                }],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    for (name, response, final_zone, life) in [
        ("both", None, Zone::Graveyard, 18),
        (
            "indestructible enchantment creature",
            None,
            Zone::Battlefield,
            20,
        ),
        ("both", Some("regenerate"), Zone::Battlefield, 20),
        ("bear", Some("make enchantment"), Zone::Graveyard, 18),
    ] {
        let mut setup = setup(&[(name, B)]);
        setup.objects[0].card = "technique".into();
        if let Some(response) = response {
            setup.objects.push(SetupObject {
                card: response.into(),
                owner: B,
                zone: Zone::Hand,
            });
        }
        let mut g = Game::with_turns(&defs, &setup).unwrap();
        let cast = |spell| Action::Cast {
            spell: ObjectId(spell),
            target: Target::Object(ObjectId(2)),
            payment: [0; 6],
        };
        g.act(A, &cast(1)).unwrap();
        if response.is_some() {
            g.act(A, &Action::Pass).unwrap();
            g.act(B, &cast(3)).unwrap();
            resolve(&mut g);
        }
        resolve(&mut g);
        assert_eq!(zone(&g, name), Some(final_zone), "{name}: {response:?}");
        assert_eq!(g.snapshot.state.life, [life, 20], "{name}: {response:?}");
        assert_eq!(zone(&g, "technique"), Some(Zone::Graveyard));
    }
}

#[test]
fn colored_removal_checks_current_color_and_uses_the_liliana_subtype_and_controller() {
    let mut defs = defs();
    let cost = ManaCost {
        required: [0, 0, 1, 0, 0, 0],
        ..Default::default()
    };
    defs.insert(
        "defeat".into(),
        Definition::TargetedSpell {
            cost: ManaCost::default(),
            timing: SpellTiming::Sorcery,
            effect: Effect::DestroyColoredCreatureOrPlaneswalker {
                color: Color::Black,
                life_loss_for_planeswalker_subtype: "Liliana".into(),
                life_loss: 3,
            },
        },
    );
    for (name, subtype, cost) in [
        ("walker", "Liliana", cost.clone()),
        ("Liliana in name only", "Ashiok", cost),
        ("off-color", "Liliana", ManaCost::default()),
    ] {
        defs.insert(
            name.into(),
            Definition::Planeswalker {
                subtype: Some(subtype.into()),
                cost,
                loyalty: 3,
                static_abilities: Default::default(),
            },
        );
    }
    defs.insert(
        "recolor".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ChangeCharacteristics {
                target_type: Some(CardType::Planeswalker),
                changes: vec![layers::Change::Colors([Color::Blue].into())],
                duration: continuous::Duration::UntilCleanup,
            },
        },
    );
    for (card, controller, recolor, expected_life) in [
        ("walker", B, false, [20, 17]),
        ("walker", A, false, [17, 20]),
        ("Liliana in name only", B, false, [20, 20]),
        ("walker", B, true, [20, 20]),
    ] {
        let mut setup = setup(&[(card, controller), ("off-color", B)]);
        setup.objects[0].card = "defeat".into();
        setup.objects.push(SetupObject {
            card: "recolor".into(),
            owner: B,
            zone: Zone::Hand,
        });
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let cast = |spell, target| Action::Cast {
            spell: ObjectId(spell),
            target: Target::Object(ObjectId(target)),
            payment: [0; 6],
        };
        assert_eq!(
            game.cast_prompt(A, ObjectId(1)).unwrap().targets,
            [Target::Object(ObjectId(2))]
        );
        assert_eq!(game.act(A, &cast(1, 3)), Err(Error::Target));
        game.act(A, &cast(1, 2)).unwrap();
        if recolor {
            game.act(A, &Action::Pass).unwrap();
            game.act(B, &cast(4, 2)).unwrap();
            resolve(&mut game);
        }
        resolve(&mut game);
        assert_eq!(game.snapshot.state.life, expected_life);
        let expected_zone = if recolor {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(zone(&game, card), Some(expected_zone));
        assert_eq!(zone(&game, "off-color"), Some(Zone::Battlefield));
    }
}
