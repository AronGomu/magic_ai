use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
use mtg_replay::rules::{self, Case, Decision, Expected, Flow, Source};

fn definitions() -> Definitions {
    let lamp = |static_abilities| Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        ability: None,
        static_abilities,
    };
    let gain = |amount| EntryTrigger::Instructions(vec![Instruction::GainLife { amount }]);
    let mut defs = Definitions::from([
        ("Counting Lamp".into(), lamp(Default::default())),
        (
            "Quiet Bell".into(),
            lamp([StaticAbility::SuppressCreatureEntryTriggers].into()),
        ),
        (
            "Bramble Curtain".into(),
            Definition::Enchantment {
                cost: ManaCost::default(),
                static_abilities: Default::default(),
                enter_triggers: vec![],
                cast_triggers: vec![],
            },
        ),
        (
            "Threadling".into(),
            Definition::TokenCreature {
                additional_types: Default::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 1,
                },
                colors: Default::default(),
                subtypes: Default::default(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        ),
        (
            "Unspool".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![
                    Instruction::CreateTokens {
                        token: "Threadling".into(),
                        count: 2,
                    },
                    Instruction::Draw { count: 2 },
                ],
            },
        ),
        (
            "Cut Echo".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::CounterAbility,
            },
        ),
        (
            "Lantern Yard".into(),
            Definition::BasicLand { mana: Mana::White },
        ),
    ]);
    defs.set_battlefield_watchers(
        "Counting Lamp",
        BattlefieldWatchers {
            entry: vec![EntryWatcher {
                types: [CardType::Creature, CardType::Land].into(),
                controller: EntryController::You,
                another: true,
                ability: gain(1),
            }],
            draw: vec![DrawWatcher {
                player: DrawPlayer::You,
                except_first_in_own_draw_step: true,
                draw_number: None,
                ability: gain(2),
            }],
            ..Default::default()
        },
    )
    .unwrap();
    defs.set_battlefield_watchers(
        "Bramble Curtain",
        BattlefieldWatchers {
            entry: vec![EntryWatcher {
                types: [CardType::Creature].into(),
                controller: EntryController::Opponent,
                another: true,
                ability: EntryTrigger::Targeted(Effect::Damage { amount: 1 }),
            }],
            ..Default::default()
        },
    )
    .unwrap();
    defs
}

fn apply(game: &mut Game<'_>, decisions: &mut Vec<Decision>, action: Action) {
    let actor = game.decision_actor().unwrap();
    game.act(actor, &action).unwrap();
    decisions.push(Decision { actor, action });
}

fn pass_pair(game: &mut Game<'_>, decisions: &mut Vec<Decision>) {
    apply(game, decisions, Action::Pass);
    apply(game, decisions, Action::Pass);
}

#[test]
fn noncreature_watchers_share_apnap_suppression_and_replay() {
    let defs = definitions();
    let serialized_defs = serde_json::to_vec(&defs).unwrap();
    let defs: Definitions = serde_json::from_slice(&serialized_defs).unwrap();
    for suppressed in [false, true] {
        let setup = Setup {
            active: A,
            life: [20, 20],
            objects: [
                ("Counting Lamp", A, Zone::Battlefield),
                ("Bramble Curtain", B, Zone::Battlefield),
                ("Unspool", A, Zone::Hand),
                ("Cut Echo", A, Zone::Hand),
                ("Lantern Yard", A, Zone::Library),
                ("Lantern Yard", A, Zone::Library),
                (
                    "Quiet Bell",
                    B,
                    if suppressed {
                        Zone::Battlefield
                    } else {
                        Zone::Hand
                    },
                ),
            ]
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut decisions = vec![];
        apply(
            &mut game,
            &mut decisions,
            Action::CastSpell {
                spell: Id(3),
                payment: [0; 6],
            },
        );
        pass_pair(&mut game, &mut decisions);
        let entry_checkpoint = decisions.len();
        let a = game.trigger_prompt(A).unwrap().unwrap();
        let a_order: Vec<_> = a.abilities.iter().rev().map(|t| t.object).collect();
        let amounts: Vec<_> = a
            .abilities
            .iter()
            .map(|t| match &t.kind {
                SpellKind::TriggeredAbility {
                    source: Id(1),
                    source_card,
                    instructions,
                } if source_card == "Counting Lamp" => match instructions.as_slice() {
                    [Instruction::GainLife { amount }] => *amount,
                    _ => panic!("unexpected Lamp instructions"),
                },
                _ => panic!("unexpected Lamp trigger: {t:?}"),
            })
            .collect();
        assert_eq!(
            amounts,
            if suppressed {
                vec![2, 2]
            } else {
                vec![1, 1, 2, 2]
            }
        );
        apply(
            &mut game,
            &mut decisions,
            Action::OrderTriggers {
                abilities: a_order.clone(),
            },
        );
        let mut stack_order = a_order;
        if !suppressed {
            let b = game.trigger_prompt(B).unwrap().unwrap();
            assert_eq!(b.abilities.len(), 2);
            let b_order: Vec<_> = b.abilities.iter().rev().map(|t| t.object).collect();
            assert_ne!(b_order[0], b_order[1]);
            apply(
                &mut game,
                &mut decisions,
                Action::OrderTriggers {
                    abilities: b_order.clone(),
                },
            );
            for (ability, player) in b_order.iter().copied().zip([B, A]) {
                let prompt = game.trigger_target_prompt(B).unwrap().unwrap();
                assert_eq!(prompt.ability.object, ability);
                assert!(matches!(
                    prompt.ability.kind,
                    SpellKind::PendingTargetedTrigger { source: Id(2), ref source_card, .. }
                    if source_card == "Bramble Curtain"
                ));
                let target = Target::Player(player);
                assert!(prompt.targets.contains(&target));
                apply(
                    &mut game,
                    &mut decisions,
                    Action::ChooseTriggerTarget {
                        ability,
                        target: Some(target),
                    },
                );
            }
            stack_order.extend(&b_order);
            for viewer in [A, B] {
                assert_eq!(
                    game.observe(viewer)
                        .stack
                        .iter()
                        .map(|t| t.object)
                        .collect::<Vec<_>>(),
                    stack_order,
                );
            }
            apply(
                &mut game,
                &mut decisions,
                Action::Cast {
                    spell: Id(4),
                    payment: [0; 6],
                    target: Target::Object(b_order[1]),
                },
            );
            pass_pair(&mut game, &mut decisions);
            stack_order.pop();
        }
        for viewer in [A, B] {
            assert_eq!(
                game.observe(viewer)
                    .stack
                    .iter()
                    .map(|t| t.object)
                    .collect::<Vec<_>>(),
                stack_order,
            );
        }
        for _ in stack_order {
            pass_pair(&mut game, &mut decisions);
        }
        let land = game
            .observe(A)
            .state
            .own_hand
            .iter()
            .find(|o| o.card == "Lantern Yard")
            .unwrap()
            .id;
        apply(&mut game, &mut decisions, Action::PlayLand { land });
        pass_pair(&mut game, &mut decisions);
        let case = Case {
            schema: 5,
            flow: Flow::Turns,
            name: if suppressed {
                "watchers-suppressed"
            } else {
                "watchers-open"
            }
            .into(),
            source: Source {
                engine: "project".into(),
                revision: "m08-watchers-v1".into(),
                file: "crates/mtg-runner/tests/m08_watchers.rs".into(),
                method: "scripted public engine actions".into(),
                license: "project".into(),
            },
            setup: Some(setup),
            opening: None,
            random_outcomes: vec![],
            assertions: vec![Expected {
                checkpoint: decisions.len(),
                life: if suppressed { [25, 20] } else { [27, 19] },
                stack_size: 0,
                progress: Progress::Active,
                step: Some(Step::PrecombatMain),
                creatures: None,
                hand_sizes: Some([if suppressed { 2 } else { 1 }, usize::from(!suppressed)]),
                library_sizes: Some([0, 0]),
            }],
            decisions,
        };
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record.engine_source_hash, rules::engine_source_hash());
        assert_eq!(record.content_hash, mtg_replay::hash(&defs).unwrap());
        assert_eq!(
            record.checkpoints.last().unwrap().observations,
            [game.observe(A), game.observe(B)]
        );
        let [view_a, view_b] = &record.checkpoints[entry_checkpoint].observations;
        assert_eq!(view_a.state.public_objects, view_b.state.public_objects);
        assert_eq!(view_a.creatures, view_b.creatures);
        assert_eq!(view_a.creatures.len(), 2);
        assert!(
            view_a
                .state
                .public_objects
                .iter()
                .filter(|o| o.card == "Threadling")
                .all(|o| o.token)
        );
        assert_eq!(
            view_a
                .state
                .own_hand
                .iter()
                .filter(|o| o.card == "Lantern Yard")
                .count(),
            2
        );
        assert!(
            view_b
                .state
                .own_hand
                .iter()
                .all(|o| o.card != "Lantern Yard")
        );
        let mut altered = record.clone();
        altered.engine_source_hash.clear();
        assert!(rules::verify(&altered, &defs).is_err());
        let mut without_watchers = defs.clone();
        without_watchers
            .set_battlefield_watchers("Counting Lamp", Default::default())
            .unwrap();
        assert!(rules::verify(&record, &without_watchers).is_err());

        if let Some(dir) = std::env::var_os("MTG_M08_WATCHER_EVIDENCE") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join("watcher-definitions.json"), &serialized_defs).unwrap();
            std::fs::write(
                dir.join(format!("{}.json", case.name)),
                serde_json::to_vec(&record).unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn extra_entry_triggers_follow_journaled_entry_and_keep_independent_identities() {
    let mut defs = definitions();
    for (name, rule) in [
        (
            "Echo Loom",
            StaticAbility::AdditionalEntryTrigger {
                entrant_type: Some(CardType::Creature),
                controller: EntryController::You,
            },
        ),
        (
            "Glass Frame",
            StaticAbility::MayCopyPermanentEntry {
                entrant_type: CardType::Creature,
                template_type: CardType::Creature,
                controller: EntryController::You,
            },
        ),
    ] {
        defs.insert(
            name.into(),
            Definition::Artifact {
                cost: ManaCost::default(),
                mana_ability: None,
                enter_triggers: vec![],
                ability: None,
                static_abilities: [rule].into(),
            },
        );
    }
    defs.insert(
        "Moss Pattern".into(),
        Definition::Creature {
            additional_types: Default::default(),
            cost: ManaCost::default(),
            stats: Stats::Fixed {
                power: 2,
                toughness: 2,
            },
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    let serialized_defs = serde_json::to_vec(&defs).unwrap();
    let defs: Definitions = serde_json::from_slice(&serialized_defs).unwrap();
    let setup = Setup {
        active: A,
        life: [20, 20],
        objects: [
            ("Counting Lamp", A, Zone::Battlefield),
            ("Bramble Curtain", B, Zone::Battlefield),
            ("Unspool", A, Zone::Hand),
            ("Cut Echo", A, Zone::Hand),
            ("Lantern Yard", A, Zone::Library),
            ("Lantern Yard", A, Zone::Library),
            ("Echo Loom", B, Zone::Battlefield),
            ("Echo Loom", B, Zone::Battlefield),
            ("Glass Frame", A, Zone::Battlefield),
            ("Moss Pattern", A, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect(),
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    let mut decisions = vec![];
    apply(
        &mut game,
        &mut decisions,
        Action::CastSpell {
            spell: Id(3),
            payment: [0; 6],
        },
    );
    pass_pair(&mut game, &mut decisions);
    for (entry_index, template) in [Some(Id(10)), None].into_iter().enumerate() {
        assert_eq!(
            game.replacement_prompt(A).unwrap().unwrap().event,
            ReplacementEvent::EntryCopy {
                entry_copy: vec![Id(10)],
                entry_object: None,
                entry_index,
                maximum_mana_value: None,
            },
        );
        assert!(game.trigger_prompt(A).unwrap().is_none());
        for viewer in [A, B] {
            assert_eq!(game.observe(viewer).creatures.len(), 1);
        }
        apply(
            &mut game,
            &mut decisions,
            Action::ChooseEntryCopy { template },
        );
    }
    let committed = decisions.len();
    let [a_view, b_view] = [game.observe(A), game.observe(B)];
    assert_eq!(a_view.state.public_objects, b_view.state.public_objects);
    assert_eq!(
        a_view
            .state
            .public_objects
            .iter()
            .filter(|o| o.token)
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>(),
        ["Moss Pattern", "Threadling"]
    );
    let mut ordered = vec![];
    for (player, count) in [(A, 4), (B, 6)] {
        assert_eq!(game.decision_actor(), Some(player));
        let prompt = game.trigger_prompt(player).unwrap().unwrap();
        assert_eq!(prompt.abilities.len(), count);
        let order: Vec<_> = prompt.abilities.iter().rev().map(|t| t.object).collect();
        apply(
            &mut game,
            &mut decisions,
            Action::OrderTriggers {
                abilities: order.clone(),
            },
        );
        if player == B {
            for (&ability, player) in order.iter().zip([B, A].into_iter().cycle()) {
                let prompt = game.trigger_target_prompt(B).unwrap().unwrap();
                assert_eq!(prompt.ability.object, ability);
                assert!(matches!(
                    prompt.ability.kind,
                    SpellKind::PendingTargetedTrigger { source: Id(2), ref source_card, .. }
                        if source_card == "Bramble Curtain"
                ));
                apply(
                    &mut game,
                    &mut decisions,
                    Action::ChooseTriggerTarget {
                        ability,
                        target: Some(Target::Player(player)),
                    },
                );
            }
        }
        ordered.extend(order);
    }
    assert_eq!(
        ordered
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        10
    );
    let stack_ids = |game: &Game<'_>, viewer| {
        game.observe(viewer)
            .stack
            .iter()
            .map(|spell| spell.object)
            .collect::<Vec<_>>()
    };
    for viewer in [A, B] {
        assert_eq!(stack_ids(&game, viewer), ordered);
    }
    let countered = ordered.pop().unwrap();
    apply(
        &mut game,
        &mut decisions,
        Action::Cast {
            spell: Id(4),
            payment: [0; 6],
            target: Target::Object(countered),
        },
    );
    pass_pair(&mut game, &mut decisions);
    for viewer in [A, B] {
        assert_eq!(stack_ids(&game, viewer), ordered);
    }
    for _ in ordered {
        pass_pair(&mut game, &mut decisions);
    }
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: "additive-entry-triggers".into(),
        source: Source {
            engine: "project".into(),
            revision: "m08-entry-multiplicity-v1".into(),
            file: "crates/mtg-runner/tests/m08_watchers.rs".into(),
            method: "scripted public engine actions".into(),
            license: "project".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        assertions: vec![Expected {
            checkpoint: decisions.len(),
            life: [24, 17],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: Some([2, 0]),
            library_sizes: Some([0, 0]),
        }],
        decisions,
    };
    let record = rules::execute(&case, &defs).unwrap();
    rules::verify(&record, &defs).unwrap();
    assert_eq!(record.engine_source_hash, rules::engine_source_hash());
    assert_eq!(record.content_hash, mtg_replay::hash(&defs).unwrap());
    assert_eq!(record.checkpoints[committed].observations, [a_view, b_view]);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        [game.observe(A), game.observe(B)],
    );
    let mut unrelated_definitions = defs.clone();
    unrelated_definitions.remove("Echo Loom");
    assert!(rules::verify(&record, &unrelated_definitions).is_err());

    if let Some(dir) = std::env::var_os("MTG_M08_MULTIPLICITY_EVIDENCE") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("definitions.json"), serialized_defs).unwrap();
        std::fs::write(
            dir.join("additive-entry-triggers.json"),
            serde_json::to_vec_pretty(&record).unwrap(),
        )
        .unwrap();
    }
}

fn replacement_rule(
    controller: EntryController,
    replacement: TokenCreationReplacement,
) -> StaticAbility {
    StaticAbility::ReplaceTokenCreation {
        controller,
        replacement,
    }
}

fn artifact(static_abilities: impl IntoIterator<Item = StaticAbility>) -> Definition {
    Definition::Artifact {
        cost: ManaCost::default(),
        mana_ability: None,
        enter_triggers: vec![],
        ability: None,
        static_abilities: static_abilities.into_iter().collect(),
    }
}

fn setup_objects<const N: usize>(objects: [(&str, mtg_core::Player, Zone); N]) -> Setup {
    Setup {
        active: B,
        life: [20; 2],
        objects: objects
            .into_iter()
            .map(|(card, owner, zone)| SetupObject {
                card: card.into(),
                owner,
                zone,
            })
            .collect(),
    }
}

fn token_creation_case(setup: Setup, name: &str, decisions: Vec<Decision>, life: [i32; 2]) -> Case {
    Case {
        schema: 5,
        flow: Flow::Turns,
        name: name.into(),
        source: Source {
            engine: "project".into(),
            revision: "m08-token-creation-v1".into(),
            file: "crates/mtg-runner/tests/m08_watchers.rs".into(),
            method: "scripted public engine actions".into(),
            license: "project-original".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        assertions: vec![Expected {
            checkpoint: decisions.len(),
            life,
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: None,
            hand_sizes: None,
            library_sizes: None,
        }],
        decisions,
    }
}

fn token_creation_record(case: &Case, defs: &Definitions, game: &Game<'_>) -> rules::Recording {
    let record = rules::execute(case, defs).unwrap();
    let bytes = serde_json::to_vec_pretty(&record).unwrap();
    let decoded = serde_json::from_slice(&bytes).unwrap();
    rules::verify(&decoded, defs).unwrap();
    assert_eq!(record, decoded);
    assert_eq!(
        record.checkpoints.last().unwrap().observations,
        [game.observe(A), game.observe(B)],
    );
    if let Some(dir) = std::env::var_os("MTG_M08_TOKEN_CREATION_EVIDENCE") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join(format!("{}.json", case.name)), bytes).unwrap();
        std::fs::write(
            dir.join(format!("{}-definitions.json", case.name)),
            serde_json::to_vec_pretty(defs).unwrap(),
        )
        .unwrap();
    }
    record
}

#[test]
fn creation_order_changes_batch_size_before_entry_control_and_triggers() {
    use EntryController::You;
    use TokenCreationReplacement::{Add, Double};

    for (name, addition_first, suppressed, total) in [
        ("token-creation-double-first", false, false, 9usize),
        ("token-creation-add-first", true, false, 12),
        ("token-creation-suppressed", true, true, 12),
    ] {
        let mut defs = definitions();
        defs.insert("Spindle".into(), artifact([replacement_rule(You, Double)]));
        defs.insert(
            "Spindle and Bobbin".into(),
            artifact([
                replacement_rule(You, Double),
                replacement_rule(You, Add { count: 1 }),
            ]),
        );
        defs.insert(
            "Claim and Echo".into(),
            artifact([
                replacement_rule(You, Double),
                StaticAbility::ControlOpponentCreatureEntry,
                StaticAbility::AdditionalEntryTrigger {
                    entrant_type: Some(CardType::Creature),
                    controller: You,
                },
                StaticAbility::MayCopyPermanentEntry {
                    entrant_type: CardType::Creature,
                    template_type: CardType::Artifact,
                    controller: You,
                },
            ]),
        );
        defs.insert(
            "Watch Them Enter".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::CreateTokens {
                    token: "Threadling".into(),
                    count: 2,
                }],
            },
        );
        if suppressed {
            let mut token = defs["Threadling"].clone();
            let Definition::TokenCreature { abilities, .. } = &mut token else {
                unreachable!()
            };
            abilities
                .static_abilities
                .insert(StaticAbility::SuppressCreatureEntryTriggers);
            defs.insert("Threadling".into(), token);
        }
        let setup = setup_objects([
            ("Spindle", A, Zone::Battlefield),
            ("Spindle and Bobbin", A, Zone::Battlefield),
            ("Claim and Echo", B, Zone::Battlefield),
            ("Counting Lamp", B, Zone::Battlefield),
            ("Watch Them Enter", A, Zone::Hand),
        ]);
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut decisions = vec![];
        apply(&mut game, &mut decisions, Action::Pass);
        apply(
            &mut game,
            &mut decisions,
            Action::CastSpell {
                spell: Id(5),
                payment: [0; 6],
            },
        );
        pass_pair(&mut game, &mut decisions);

        let prompt = game.replacement_prompt(A).unwrap().unwrap();
        assert_eq!(game.replacement_prompt(B), Err(Error::Priority));
        assert_eq!(prompt.actor, A);
        assert_eq!(
            prompt.event,
            ReplacementEvent::TokenCreation {
                token_creation: "Threadling".into(),
                count: 2,
            }
        );
        let [spindle, other_spindle, bobbin] = prompt.effects.as_slice() else {
            panic!("expected two doubling effects and one addition")
        };
        assert_eq!(
            [spindle.id.source, other_spindle.id.source, bobbin.id.source],
            [Id(1), Id(2), Id(2)]
        );
        assert_ne!(other_spindle.id.ability, bobbin.id.ability);
        let (first, second, intermediate) = if addition_first {
            (bobbin.id, other_spindle.id, 3)
        } else {
            (spindle.id, other_spindle.id, 4)
        };
        apply(
            &mut game,
            &mut decisions,
            Action::ChooseReplacement { effect: first },
        );
        let prompt = game.replacement_prompt(A).unwrap().unwrap();
        assert_eq!(
            prompt.event,
            ReplacementEvent::TokenCreation {
                token_creation: "Threadling".into(),
                count: intermediate,
            }
        );
        assert_eq!(prompt.effects.len(), 2);
        assert!(!prompt.effects.iter().any(|option| option.id == first));
        assert!(prompt.effects.iter().any(|option| option.id == second));
        let before = game.snapshot().clone();
        for (actor, effect, error) in [(A, first, Error::Choice), (B, second, Error::Priority)] {
            assert_eq!(
                game.act(actor, &Action::ChooseReplacement { effect }),
                Err(error)
            );
        }
        assert_eq!(game.snapshot(), &before);
        apply(
            &mut game,
            &mut decisions,
            Action::ChooseReplacement { effect: second },
        );

        for entry_index in 0..total {
            let prompt = game.replacement_prompt(B).unwrap().unwrap();
            assert_eq!(prompt.actor, B);
            assert_eq!(
                prompt.event,
                ReplacementEvent::EntryCopy {
                    entry_copy: vec![Id(1), Id(2), Id(3), Id(4)],
                    entry_object: None,
                    entry_index,
                    maximum_mana_value: None,
                }
            );
            assert_eq!(game.replacement_prompt(A), Err(Error::Priority));
            for seat in [A, B] {
                assert!(game.observe(seat).creatures.is_empty());
            }
            apply(
                &mut game,
                &mut decisions,
                Action::ChooseEntryCopy { template: None },
            );
        }
        let committed = decisions.len();
        let committed_views = [game.observe(A), game.observe(B)];
        assert_eq!(
            committed_views[0].state.public_objects,
            committed_views[1].state.public_objects
        );
        let tokens: Vec<_> = committed_views[0]
            .state
            .public_objects
            .iter()
            .filter(|o| o.token)
            .collect();
        assert_eq!(tokens.len(), total);
        assert!(
            tokens
                .iter()
                .all(|o| o.owner == A && o.controller == B && o.card == "Threadling")
        );

        let mut life = [20, 20];
        if suppressed {
            assert!(game.trigger_prompt(B).unwrap().is_none());
            assert!(game.observe(B).stack.is_empty());
        } else {
            let trigger = game.trigger_prompt(B).unwrap().unwrap();
            assert_eq!(trigger.abilities.len(), total * 2);
            let abilities: Vec<_> = trigger.abilities.iter().rev().map(|t| t.object).collect();
            assert_eq!(
                abilities
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                total * 2
            );
            apply(
                &mut game,
                &mut decisions,
                Action::OrderTriggers { abilities },
            );
            for _ in 0..total * 2 {
                pass_pair(&mut game, &mut decisions);
                life[B.index()] += 1;
            }
        }
        let case = token_creation_case(setup, name, decisions, life);
        let record = token_creation_record(&case, &defs, &game);
        assert_eq!(record.checkpoints[committed].observations, committed_views);
        let mut tampered = record.clone();
        let checkpoint = tampered
            .checkpoints
            .iter_mut()
            .find_map(|c| c.replacement_prompt.as_mut())
            .unwrap();
        let ReplacementEvent::TokenCreation { count, .. } = &mut checkpoint.event else {
            panic!("expected creation before entry")
        };
        *count += 1;
        assert!(rules::verify(&tampered, &defs).is_err());
        let mut stale = record;
        stale.schema = 53;
        assert!(rules::verify(&stale, &defs).unwrap_err().contains("schema"));
    }
}

#[test]
fn a_single_token_instruction_can_attach_to_any_eligible_result_or_decline() {
    use TokenCreationReplacement::{Double, Skip};

    for (name, replacement, attach) in [
        ("token-creation-attach", Double, true),
        ("token-creation-decline", Double, false),
        ("token-creation-skip", Skip, false),
    ] {
        let mut defs = definitions();
        defs.insert(
            "Spindle".into(),
            artifact([replacement_rule(EntryController::You, replacement)]),
        );
        defs.insert(
            "Thread Hook".into(),
            Definition::Equipment {
                cost: ManaCost::default(),
                equip_cost: ManaCost::default(),
                power: 1,
                toughness: 1,
                keywords: Default::default(),
                cast_triggers: vec![CastTrigger {
                    filter: CastFilter::SecondSpell,
                    ability: CastAbility::Instructions {
                        instructions: vec![Instruction::CreateToken {
                            token: "Threadling".into(),
                            may_attach_source: true,
                        }],
                    },
                }],
            },
        );
        defs.insert(
            "Faint Pulse".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::GainLife { amount: 1 }],
            },
        );
        let setup = setup_objects([
            ("Spindle", B, Zone::Battlefield),
            ("Thread Hook", B, Zone::Battlefield),
            ("Counting Lamp", B, Zone::Battlefield),
            ("Faint Pulse", B, Zone::Hand),
            ("Faint Pulse", B, Zone::Hand),
        ]);
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        let mut decisions = vec![];
        for spell in [Id(4), Id(5)] {
            apply(
                &mut game,
                &mut decisions,
                Action::CastSpell {
                    spell,
                    payment: [0; 6],
                },
            );
            pass_pair(&mut game, &mut decisions);
        }
        let mut chosen = None;
        let mut life = [20, 22];
        if replacement == Double {
            let Some(ResolutionPrompt::AttachCreatedToken {
                actor,
                equipment,
                creatures,
            }) = game.resolution_prompt(B).unwrap()
            else {
                panic!("expected the attachment choice")
            };
            assert_eq!((actor, equipment), (B, Id(2)));
            assert_eq!(creatures.len(), 2);
            assert_eq!(game.trigger_prompt(B).unwrap(), None);
            let before = game.snapshot().clone();
            assert_eq!(
                game.act(
                    B,
                    &Action::Resolve {
                        choice: ResolutionChoice::AttachCreatedToken {
                            creature: Some(Id(3))
                        },
                    }
                ),
                Err(Error::Choice),
            );
            assert_eq!(game.snapshot(), &before);
            chosen = attach.then_some(creatures[1]);
            apply(
                &mut game,
                &mut decisions,
                Action::Resolve {
                    choice: ResolutionChoice::AttachCreatedToken { creature: chosen },
                },
            );
            let abilities = game
                .trigger_prompt(B)
                .unwrap()
                .unwrap()
                .abilities
                .iter()
                .map(|t| t.object)
                .collect::<Vec<_>>();
            assert_eq!(abilities.len(), 2);
            apply(
                &mut game,
                &mut decisions,
                Action::OrderTriggers { abilities },
            );
            pass_pair(&mut game, &mut decisions);
            pass_pair(&mut game, &mut decisions);
            life[B.index()] += 2;
        } else {
            assert_eq!(game.resolution_prompt(B).unwrap(), None);
            assert_eq!(game.trigger_prompt(B).unwrap(), None);
            assert!(game.observe(B).creatures.is_empty());
        }
        pass_pair(&mut game, &mut decisions);
        for observer in [A, B] {
            let view = game.observe(observer);
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .find(|o| o.id == Id(2))
                    .unwrap()
                    .attached_to,
                chosen
            );
            assert_eq!(
                view.creatures.len(),
                if replacement == Double { 2 } else { 0 }
            );
        }
        let case = token_creation_case(setup, name, decisions, life);
        token_creation_record(&case, &defs, &game);
    }
}
