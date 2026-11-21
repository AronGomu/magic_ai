use super::*;
use Player::{One as A, Two as B};

fn definitions() -> Definitions {
    let watcher = DrawWatcher {
        player: DrawPlayer::Opponent,
        except_first_in_own_draw_step: true,
        draw_number: None,
        ability: EntryTrigger::Targeted(Effect::Damage { amount: 1 }),
    };
    Definitions::from([
        (
            "watcher".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                keywords: [Keyword::Flash].into(),
                abilities: CreatureAbilities {
                    draw_watchers: vec![watcher],
                    ..Default::default()
                },
            },
        ),
        ("card".into(), Definition::BasicLand { mana: Mana::Blue }),
        (
            "draw".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Draw { count: 1 }],
            },
        ),
        (
            "draw two then look".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![
                    Instruction::Draw { count: 2 },
                    Instruction::Look {
                        count: 1,
                        choice: LookChoice::OrderTop,
                    },
                ],
            },
        ),
        (
            "take".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Look {
                    count: 1,
                    choice: LookChoice::Keep { count: 1 },
                }],
            },
        ),
    ])
}
fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(watcher_zone: Zone, spell: &str, library: usize) -> Setup {
    let mut objects = vec![
        object("watcher", A, watcher_zone),
        object(spell, B, Zone::Hand),
    ];
    objects.extend((0..library).map(|_| object("card", B, Zone::Library)));
    Setup {
        active: B,
        life: [20; 2],
        objects,
    }
}
fn pass(game: &mut Game<'_>) {
    let actor = game.snapshot.state.priority;
    game.act(actor, &Action::Pass).unwrap();
}
fn cast(game: &mut Game<'_>, spell: ObjectId) {
    game.act(
        B,
        &Action::CastSpell {
            spell,
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(game);
    pass(game);
}
fn target_and_resolve(game: &mut Game<'_>, actor: Player, target: Player) {
    let prompt = game.trigger_target_prompt(actor).unwrap().unwrap();
    game.act(
        actor,
        &Action::ChooseTriggerTarget {
            ability: prompt.ability.object,
            target: Some(Target::Player(target)),
        },
    )
    .unwrap();
    pass(game);
    pass(game);
}

#[test]
fn draw_step_history_precedes_watcher_entry_and_resets_at_step_end() {
    let defs = definitions();
    let mut game = Game::with_turns(&defs, &setup(Zone::Hand, "draw", 4)).unwrap();
    game.snapshot.turn.as_mut().unwrap().step = Step::Upkeep;
    game.snapshot.turn.as_mut().unwrap().number = 2;
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.observe(A).turn.unwrap().draws_this_draw_step, [0, 1]);
    // Flash the watcher in after the normal draw, then draw again this step.
    pass(&mut game);
    game.act(
        A,
        &Action::CastCreature {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut game);
    pass(&mut game);
    cast(&mut game, ObjectId(2));
    assert_eq!(game.observe(B).turn.unwrap().draws_this_draw_step, [0, 2]);
    target_and_resolve(&mut game, A, B);
    assert_eq!(game.observe(A).state.life, [20, 19]);
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.observe(A).turn.unwrap().step, Step::PrecombatMain);
    assert_eq!(game.observe(A).turn.unwrap().draws_this_draw_step, [0; 2]);
}

#[test]
fn upkeep_draw_triggers_without_consuming_the_draw_step_exemption() {
    let defs = definitions();
    let mut game = Game::with_turns(&defs, &setup(Zone::Battlefield, "draw", 4)).unwrap();
    game.snapshot.turn.as_mut().unwrap().step = Step::Upkeep;
    game.snapshot.turn.as_mut().unwrap().number = 2;
    cast(&mut game, ObjectId(2));
    assert_eq!(game.observe(A).turn.unwrap().draws_this_draw_step, [0; 2]);
    target_and_resolve(&mut game, A, B);
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.observe(B).turn.unwrap().draws_this_draw_step, [0, 1]);
    assert!(game.observe(A).stack.is_empty());
    assert_eq!(game.observe(A).state.life, [20, 19]);
}

#[test]
fn each_draw_waits_through_private_resolution_before_ordering_and_targeting() {
    let defs = definitions();
    let mut game =
        Game::with_turns(&defs, &setup(Zone::Battlefield, "draw two then look", 4)).unwrap();
    cast(&mut game, ObjectId(2));
    assert_eq!(game.snapshot.waiting_triggers.len(), 2);
    assert_eq!(game.decision_actor(), Some(B));
    assert!(game.priority_prompt(A).is_err());
    game.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::Order {
                cards: vec![ObjectId(5)],
            },
        },
    )
    .unwrap();
    let prompt = game.trigger_prompt(A).unwrap().unwrap();
    assert_eq!(prompt.abilities.len(), 2);
    game.act(
        A,
        &Action::OrderTriggers {
            abilities: prompt.abilities.iter().map(|s| s.object).collect(),
        },
    )
    .unwrap();
    // Both triggers must be targeted before either resolves.
    for _ in 0..2 {
        let prompt = game.trigger_target_prompt(A).unwrap().unwrap();
        game.act(
            A,
            &Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Player(B)),
            },
        )
        .unwrap();
    }
    for _ in 0..4 {
        pass(&mut game);
    }
    assert_eq!(game.observe(A).state.life, [20, 18]);
}

#[test]
fn putting_library_cards_in_hand_is_not_drawing() {
    let defs = definitions();
    let mut game = Game::with_turns(&defs, &setup(Zone::Battlefield, "take", 2)).unwrap();
    game.snapshot.turn.as_mut().unwrap().step = Step::Draw;
    cast(&mut game, ObjectId(2));
    game.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::Keep {
                hand: vec![ObjectId(3)],
                bottom: vec![],
            },
        },
    )
    .unwrap();
    assert_eq!(game.observe(A).state.hand_sizes, [0, 1]);
    assert_eq!(game.observe(B).turn.unwrap().draws_this_draw_step, [0; 2]);
    assert!(game.observe(A).stack.is_empty());
    assert!(game.snapshot.waiting_triggers.is_empty());
}

#[test]
fn matching_uses_current_controller_and_sources_are_captured_at_the_draw_event() {
    for filter in [DrawPlayer::Any, DrawPlayer::You, DrawPlayer::Opponent] {
        let mut defs = definitions();
        let Definition::Creature { abilities, .. } = defs.get_mut("watcher").unwrap() else {
            unreachable!()
        };
        abilities.draw_watchers[0].player = filter;
        let mut game = Game::with_turns(&defs, &setup(Zone::Battlefield, "draw", 2)).unwrap();
        game.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .controller = B;
        cast(&mut game, ObjectId(2));
        if filter == DrawPlayer::Opponent {
            assert!(game.observe(A).stack.is_empty());
            assert!(game.trigger_target_prompt(B).unwrap().is_none());
        } else {
            let prompt = game.trigger_target_prompt(B).unwrap().unwrap();
            assert_eq!(prompt.ability.controller, B);
            assert!(prompt.targets.contains(&Target::Player(A)));
            assert!(prompt.targets.contains(&Target::Player(B)));
            target_and_resolve(&mut game, B, A);
            assert_eq!(game.observe(B).state.life, [19, 20]);
        }
    }
    let defs = definitions();
    for remove_before in [false, true] {
        let mut game =
            Game::with_turns(&defs, &setup(Zone::Battlefield, "draw two then look", 4)).unwrap();
        if remove_before {
            game.snapshot
                .state
                .move_object(ObjectId(1), Zone::Graveyard)
                .unwrap();
        }
        cast(&mut game, ObjectId(2));
        assert_eq!(
            game.snapshot.waiting_triggers.len(),
            if remove_before { 0 } else { 2 }
        );
        if !remove_before {
            game.snapshot
                .state
                .move_object(ObjectId(1), Zone::Graveyard)
                .unwrap();
        }
        game.act(
            B,
            &Action::Resolve {
                choice: ResolutionChoice::Order {
                    cards: vec![ObjectId(5)],
                },
            },
        )
        .unwrap();
        if !remove_before {
            let prompt = game.trigger_prompt(A).unwrap().unwrap();
            assert_eq!(prompt.abilities.len(), 2);
            assert!(prompt.abilities.iter().all(|t| matches!(&t.kind, SpellKind::PendingTargetedTrigger { source, source_card, .. } if *source == ObjectId(1) && source_card == "watcher")));
            game.act(
                A,
                &Action::OrderTriggers {
                    abilities: prompt.abilities.iter().map(|s| s.object).collect(),
                },
            )
            .unwrap();
            for _ in 0..2 {
                let prompt = game.trigger_target_prompt(A).unwrap().unwrap();
                game.act(
                    A,
                    &Action::ChooseTriggerTarget {
                        ability: prompt.ability.object,
                        target: Some(Target::Player(B)),
                    },
                )
                .unwrap();
            }
            for _ in 0..4 {
                pass(&mut game);
            }
            assert_eq!(game.observe(A).state.life, [20, 18]);
        } else {
            assert!(game.observe(A).stack.is_empty());
        }
    }
}

#[test]
fn draw_during_another_players_draw_step_has_no_first_draw_exemption() {
    let defs = definitions();
    let mut setup = setup(Zone::Battlefield, "draw", 2);
    setup.objects[0].owner = B;
    for object in &mut setup.objects[1..] {
        object.owner = A;
    }
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    game.snapshot.turn.as_mut().unwrap().step = Step::Draw;
    pass(&mut game);
    game.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(2),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.observe(B).turn.unwrap().draws_this_draw_step, [1, 0]);
    target_and_resolve(&mut game, B, A);
    assert_eq!(game.observe(B).state.life, [19, 20]);
}

#[test]
fn failed_draw_does_not_emit_an_event_and_loss_precedes_waiting_triggers() {
    let mut defs = definitions();
    let Definition::Spell { instructions, .. } = defs.get_mut("draw").unwrap() else {
        unreachable!()
    };
    *instructions = vec![Instruction::Draw { count: 2 }];
    let mut game = Game::with_turns(&defs, &setup(Zone::Battlefield, "draw", 1)).unwrap();
    cast(&mut game, ObjectId(2));
    assert_eq!(game.snapshot.progress, Progress::Winner(A));
    assert_eq!(game.snapshot.waiting_triggers.len(), 1);
    assert!(game.snapshot.stack.is_empty());
    assert_eq!(game.observe(A).state.life, [20; 2]);
}

#[test]
fn count_or_trigger_identity_overflow_rolls_back_the_complete_resolution() {
    let defs = definitions();
    for history_overflow in [false, true] {
        let mut game = Game::with_turns(&defs, &setup(Zone::Battlefield, "draw", 2)).unwrap();
        game.act(
            B,
            &Action::CastSpell {
                spell: ObjectId(2),
                payment: [0; 6],
            },
        )
        .unwrap();
        pass(&mut game);
        if history_overflow {
            let turn = game.snapshot.turn.as_mut().unwrap();
            turn.step = Step::Draw;
            turn.draws_this_draw_step[B.index()] = u32::MAX;
        } else {
            game.snapshot.state.next_id = u64::MAX - 1;
        }
        let before = game.snapshot.clone();
        let actor = game.snapshot.state.priority;
        assert_eq!(game.act(actor, &Action::Pass), Err(Error::Capacity));
        assert_eq!(game.snapshot, before);
    }
}

#[test]
fn token_draw_watchers_use_apnap_order_and_instruction_effects() {
    let mut defs = definitions();
    defs.insert(
        "token watcher".into(),
        Definition::TokenCreature {
            additional_types: Default::default(),
            stats: Stats::Fixed {
                power: 1,
                toughness: 1,
            },
            colors: [Color::Black].into(),
            subtypes: ["Army".into()].into(),
            keywords: BTreeSet::new(),
            abilities: CreatureAbilities {
                draw_watchers: vec![DrawWatcher {
                    player: DrawPlayer::Any,
                    except_first_in_own_draw_step: false,
                    draw_number: None,
                    ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
                }],
                ..Default::default()
            },
        },
    );
    let mut setup = setup(Zone::Battlefield, "draw", 2);
    setup.objects[0].card = "token watcher".into();
    setup
        .objects
        .push(object("token watcher", B, Zone::Battlefield));
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    cast(&mut game, ObjectId(2));
    assert_eq!(
        game.observe(A)
            .stack
            .iter()
            .map(|s| s.controller)
            .collect::<Vec<_>>(),
        vec![B, A]
    );
    for _ in 0..4 {
        pass(&mut game);
    }
    assert_eq!(game.observe(A).state.life, [21; 2]);
}

#[test]
fn targeted_bounce_draw_also_emits_a_draw_event() {
    let mut defs = definitions();
    defs.insert(
        "bounce".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
        },
    );
    let mut setup = setup(Zone::Battlefield, "bounce", 2);
    setup.objects.push(object("watcher", B, Zone::Battlefield));
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    game.act(
        B,
        &Action::Cast {
            spell: ObjectId(2),
            target: Target::Object(ObjectId(5)),
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.observe(A).state.hand_sizes, [0, 2]);
    target_and_resolve(&mut game, A, B);
    assert_eq!(game.observe(A).state.life, [20, 19]);
}

#[test]
fn redirect_exempts_only_the_first_own_draw_step_draw_and_is_once_per_event() {
    let mut defs = definitions();
    let thief = Definition::Enchantment {
        cost: ManaCost::default(),
        static_abilities: [StaticAbility::ReplaceDraw {
            player: DrawPlayer::Opponent,
            replacement: DrawReplacement::DrawForController {
                except_first_in_own_draw_step: true,
            },
        }]
        .into(),
        enter_triggers: vec![],
        cast_triggers: vec![],
    };
    defs.insert("thief".into(), thief);
    for reciprocal in [false, true] {
        let mut setup = setup(Zone::Battlefield, "draw", 3);
        setup.objects.extend([
            object("thief", A, Zone::Battlefield),
            object("card", A, Zone::Library),
        ]);
        if reciprocal {
            setup.objects.push(object("thief", B, Zone::Battlefield));
        }
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        game.snapshot.turn.as_mut().unwrap().step = Step::Draw;
        let before = game.observe(B).state.hand_sizes;
        resolution::draw_cards(&defs, &mut game.snapshot, B, 2).unwrap();
        let view = game.observe(B);
        assert_eq!(
            view.state.hand_sizes,
            [
                before[0] + usize::from(!reciprocal),
                before[1] + 1 + usize::from(reciprocal)
            ]
        );
        assert_eq!(
            view.turn.unwrap().draws_this_draw_step,
            [u32::from(!reciprocal), 1 + u32::from(reciprocal)]
        );
        assert_eq!(
            game.snapshot.waiting_triggers.len(),
            usize::from(reciprocal)
        );
    }
}

#[test]
fn a_draw_limit_counts_draws_before_its_source_enters() {
    let mut defs = definitions();
    defs.insert(
        "limit".into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::LimitDrawsPerTurn {
                player: DrawPlayer::Any,
                max: 1,
            }]
            .into(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
    let mut setup = setup(Zone::Graveyard, "draw", 2);
    setup.objects.extend([
        object("limit", B, Zone::Hand),
        object("draw", B, Zone::Hand),
    ]);
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    cast(&mut game, ObjectId(2));
    cast(&mut game, ObjectId(5));
    cast(&mut game, ObjectId(6));
    let view = game.observe(B);
    assert_eq!(view.state.hand_sizes, [0, 1]);
    assert_eq!(view.state.library_sizes, [0, 1]);
    assert_eq!(view.progress, Progress::Active);
}
