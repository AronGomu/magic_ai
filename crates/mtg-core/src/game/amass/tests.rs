use super::*;
use Player::{One as A, Two as B};

fn definition() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 1,
        },
        keywords: BTreeSet::new(),
        abilities: Default::default(),
    }
}
fn definitions() -> Definitions {
    let mut defs = Definitions::from([
        ("Zombie".into(), definition()),
        ("Elf".into(), definition()),
        (
            "Orc Army Token".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 0,
                    toughness: 0,
                },
                colors: [Color::Black].into(),
                subtypes: ["Orc".into(), "Army".into()].into(),
                keywords: BTreeSet::new(),
                abilities: Default::default(),
            },
        ),
        (
            "amass".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Amass {
                    subtype: "Orc".into(),
                    amount: 1,
                    token: "Orc Army Token".into(),
                }],
            },
        ),
        (
            "damage then amass".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::DamageThen {
                    amount: 1,
                    instructions: vec![Instruction::Amass {
                        subtype: "Orc".into(),
                        amount: 1,
                        token: "Orc Army Token".into(),
                    }],
                },
            },
        ),
    ]);
    defs.set_creature_subtypes("Zombie", ["Zombie".into(), "Army".into()])
        .unwrap();
    defs.set_creature_subtypes("Elf", ["Elf".into()]).unwrap();
    defs
}
fn setup(spell: &str, permanents: &[(&str, Player)]) -> Setup {
    let mut objects = vec![SetupObject {
        card: spell.into(),
        owner: A,
        zone: Zone::Hand,
    }];
    objects.extend(permanents.iter().map(|(name, owner)| SetupObject {
        card: (*name).into(),
        owner: *owner,
        zone: Zone::Battlefield,
    }));
    Setup {
        active: A,
        life: [20; 2],
        objects,
    }
}
fn pass(game: &mut Game<'_>) {
    game.act(game.snapshot.state.priority, &Action::Pass)
        .unwrap();
}
fn cast(game: &mut Game<'_>) {
    game.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(game);
    pass(game);
}

#[test]
fn no_army_creates_zero_zero_then_grows_it_before_state_actions() {
    let defs = definitions();
    let mut game = Game::with_turns(&defs, &setup("amass", &[("Elf", A), ("Zombie", B)])).unwrap();
    cast(&mut game);
    let view = game.observe(A);
    let token = view.state.public_objects.iter().find(|o| o.token).unwrap();
    assert_eq!(token.controller, A);
    assert_eq!(token.card, "Orc Army Token");
    assert_eq!(token.counters[&crate::CounterKind::PlusOnePlusOne], 1);
    assert_eq!(
        creature_stats(&defs, &game.snapshot.state, token.id),
        Some((1, 1))
    );
    assert!(game.resolution_prompt(A).unwrap().is_none());
}

#[test]
fn damaged_existing_army_grows_before_lethal_damage_is_checked() {
    let defs = definitions();
    let mut game = Game::with_turns(&defs, &setup("damage then amass", &[("Zombie", A)])).unwrap();
    game.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(ObjectId(2)),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut game);
    pass(&mut game);
    assert_eq!(
        game.observe(A).creatures,
        vec![CreatureState {
            object: ObjectId(2),
            power: 2,
            toughness: 2,
            damage: 1
        }]
    );
    assert_eq!(
        characteristics::creature_subtypes(&defs, &game.snapshot.state, ObjectId(2)).unwrap(),
        ["Army".into(), "Zombie".into(), "Orc".into()].into()
    );
    assert!(!game.observe(A).state.public_objects.iter().any(|o| o.token));
}

#[test]
fn multiple_armies_require_a_non_target_choice_without_intermediate_sbas() {
    let defs = definitions();
    let mut game = Game::with_turns(
        &defs,
        &setup(
            "damage then amass",
            &[("Zombie", A), ("Zombie", A), ("Zombie", B), ("Elf", A)],
        ),
    )
    .unwrap();
    game.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(ObjectId(2)),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut game);
    pass(&mut game);
    let prompt = game.resolution_prompt(A).unwrap().unwrap();
    assert_eq!(
        prompt,
        ResolutionPrompt::Amass {
            actor: A,
            subtype: "Orc".into(),
            amount: 1,
            armies: vec![ObjectId(2), ObjectId(3)]
        }
    );
    assert_eq!(game.observe(A).stack.len(), 1);
    assert!(game.snapshot.state.objects.contains_key(&ObjectId(2)));
    assert_eq!(game.snapshot.damage[&ObjectId(2)], 1);
    let before = game.snapshot.clone();
    for (actor, army) in [(B, 2), (A, 4), (A, 5), (A, 99)] {
        assert!(
            game.act(
                actor,
                &Action::Resolve {
                    choice: ResolutionChoice::Amass {
                        army: ObjectId(army)
                    }
                }
            )
            .is_err()
        );
        assert_eq!(game.snapshot, before);
    }
    assert!(game.act(A, &Action::Pass).is_err());
    assert_eq!(game.snapshot, before);
    game.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Amass { army: ObjectId(3) },
        },
    )
    .unwrap();
    assert!(!game.snapshot.state.objects.contains_key(&ObjectId(2)));
    assert_eq!(
        creature_stats(&defs, &game.snapshot.state, ObjectId(3)),
        Some((2, 2))
    );
    assert_eq!(
        creature_stats(&defs, &game.snapshot.state, ObjectId(4)),
        Some((1, 1))
    );
    assert!(game.observe(A).stack.is_empty());
}

#[test]
fn zero_amass_still_adds_subtype_and_new_zero_token_enters_before_it_dies() {
    let mut defs = definitions();
    let Definition::Spell { instructions, .. } = defs.get_mut("amass").unwrap() else {
        unreachable!()
    };
    *instructions = vec![Instruction::Amass {
        subtype: "Orc".into(),
        amount: 0,
        token: "Orc Army Token".into(),
    }];
    let mut game = Game::with_turns(&defs, &setup("amass", &[("Zombie", A)])).unwrap();
    cast(&mut game);
    assert!(
        game.snapshot.state.objects[&ObjectId(2)]
            .counters
            .is_empty()
    );
    assert_eq!(
        game.snapshot.state.objects[&ObjectId(2)].added_subtypes,
        ["Orc".into()].into()
    );
    let Definition::Creature { abilities, .. } = defs.get_mut("Elf").unwrap() else {
        unreachable!()
    };
    abilities.entry_watchers = vec![EntryWatcher {
        types: [CardType::Creature].into(),
        controller: EntryController::Any,
        another: false,
        ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
    }];
    let mut game = Game::with_turns(&defs, &setup("amass", &[("Elf", A)])).unwrap();
    cast(&mut game);
    assert!(!game.observe(A).state.public_objects.iter().any(|o| o.token));
    assert_eq!(game.observe(A).stack.len(), 1);
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.observe(A).state.life, [21, 20]);
}

#[test]
fn additions_survive_control_changes_but_do_not_follow_new_zone_identities() {
    let defs = definitions();
    let mut game = Game::with_turns(&defs, &setup("amass", &[("Zombie", A)])).unwrap();
    cast(&mut game);
    game.snapshot
        .state
        .objects
        .get_mut(&ObjectId(2))
        .unwrap()
        .controller = B;
    assert_eq!(
        characteristics::creature_subtypes(&defs, &game.snapshot.state, ObjectId(2)).unwrap(),
        ["Army".into(), "Zombie".into(), "Orc".into()].into()
    );
    for actor in [A, B] {
        assert!(
            game.observe(actor)
                .state
                .public_objects
                .iter()
                .find(|o| o.id == ObjectId(2))
                .unwrap()
                .added_subtypes
                .contains("Orc")
        );
    }
    let before = game.snapshot.clone();
    assert!(
        game.snapshot
            .state
            .move_object(ObjectId(2), Zone::Battlefield)
            .is_err()
    );
    assert_eq!(game.snapshot, before);
    let hand = game
        .snapshot
        .state
        .move_object(ObjectId(2), Zone::Hand)
        .unwrap();
    assert!(game.snapshot.state.objects[&hand].added_subtypes.is_empty());
    let returned = game
        .snapshot
        .state
        .move_object(hand, Zone::Battlefield)
        .unwrap();
    assert_eq!(
        characteristics::creature_subtypes(&defs, &game.snapshot.state, returned).unwrap(),
        ["Army".into(), "Zombie".into()].into()
    );
    assert!(game.snapshot.state.objects[&returned].counters.is_empty());
}

#[test]
fn token_or_counter_capacity_failure_rolls_back_damage_and_resolution() {
    let defs = definitions();
    for existing in [false, true] {
        let permanents = if existing {
            vec![("Zombie", A)]
        } else {
            vec![]
        };
        let mut game = Game::with_turns(&defs, &setup("damage then amass", &permanents)).unwrap();
        if existing {
            game.snapshot
                .state
                .add_permanent_counters(ObjectId(2), crate::CounterKind::PlusOnePlusOne, u16::MAX)
                .unwrap();
        }
        game.act(
            A,
            &Action::Cast {
                spell: ObjectId(1),
                target: Target::Player(B),
                payment: [0; 6],
            },
        )
        .unwrap();
        pass(&mut game);
        if !existing {
            game.snapshot.state.next_id = u64::MAX;
        }
        let before = game.snapshot.clone();
        assert_eq!(game.act(B, &Action::Pass), Err(Error::Capacity));
        assert_eq!(game.snapshot, before);
    }
}

#[test]
fn illegal_damage_target_fizzles_the_following_amass_instruction() {
    let defs = definitions();
    let mut game = Game::with_turns(&defs, &setup("damage then amass", &[("Elf", B)])).unwrap();
    game.act(
        A,
        &Action::Cast {
            spell: ObjectId(1),
            target: Target::Object(ObjectId(2)),
            payment: [0; 6],
        },
    )
    .unwrap();
    game.snapshot
        .state
        .move_object(ObjectId(2), Zone::Hand)
        .unwrap();
    pass(&mut game);
    pass(&mut game);
    assert!(game.observe(A).creatures.is_empty());
    assert!(game.resolution_prompt(A).unwrap().is_none());
}

#[test]
fn amass_finishes_if_the_created_army_enters_under_the_opponents_control() {
    let mut defs = definitions();
    defs.insert(
        "Taker".into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::ControlOpponentCreatureEntry].into(),
            cast_triggers: vec![],
            enter_triggers: vec![],
        },
    );
    let mut game = Game::with_turns(&defs, &setup("amass", &[("Taker", B)])).unwrap();
    cast(&mut game);
    let view = game.observe(A);
    assert!(view.state.public_objects.iter().all(|o| !o.token));
    assert!(game.resolution_prompt(A).unwrap().is_none());
    assert_eq!(view.stack.len(), 0);
}

#[test]
fn doubled_amass_chooses_an_army_before_the_other_token_ceases_to_exist() {
    let mut defs = definitions();
    defs.insert(
        "Echo Weave".into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::ReplaceTokenCreation {
                controller: EntryController::You,
                replacement: TokenCreationReplacement::Double,
            }]
            .into(),
            cast_triggers: vec![],
            enter_triggers: vec![],
        },
    );
    let mut game = Game::with_turns(&defs, &setup("amass", &[("Echo Weave", A)])).unwrap();
    cast(&mut game);
    let Some(ResolutionPrompt::Amass { armies, .. }) = game.resolution_prompt(A).unwrap() else {
        panic!("expected both created Armies before state-based actions");
    };
    assert_eq!(armies.len(), 2);
    assert_eq!(game.observe(A).creatures.len(), 2);
    game.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Amass { army: armies[1] },
        },
    )
    .unwrap();
    let view = game.observe(A);
    assert_eq!(view.creatures.len(), 1);
    assert_eq!(view.creatures[0].object, armies[1]);
    assert_eq!(view.creatures[0].toughness, 1);
    assert!(
        !view
            .state
            .public_objects
            .iter()
            .any(|o| o.id == armies[0] || (o.token && o.zone != Zone::Battlefield))
    );
}
