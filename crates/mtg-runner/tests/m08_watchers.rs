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
                ability: gain(2),
            }],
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
