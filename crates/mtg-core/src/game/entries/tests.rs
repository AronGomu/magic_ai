use super::*;
use Player::{One as A, Two as B};

fn watcher(types: BTreeSet<CardType>, controller: EntryController, another: bool) -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 1,
        },
        keywords: BTreeSet::new(),
        abilities: CreatureAbilities {
            draw_watchers: vec![],
            entry_watchers: vec![EntryWatcher {
                types,
                controller,
                another,
                ability: EntryTrigger::Instructions(vec![Instruction::GainLife { amount: 1 }]),
            }],
            ..Default::default()
        },
    }
}
fn game<'a>(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
            active: A,
            life: [20, 20],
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

#[test]
fn simultaneous_newcomers_see_one_another_and_a_new_suppressor_sees_the_whole_batch() {
    let defs = Definitions::from([
        (
            "watcher".into(),
            watcher([CardType::Creature].into(), EntryController::Any, true),
        ),
        (
            "suppressor".into(),
            Definition::Creature {
                additional_types: Default::default(),
                cost: ManaCost::default(),
                stats: Stats::Fixed {
                    power: 1,
                    toughness: 2,
                },
                keywords: BTreeSet::new(),
                abilities: CreatureAbilities {
                    static_abilities: [StaticAbility::SuppressCreatureEntryTriggers].into(),
                    ..Default::default()
                },
            },
        ),
    ]);
    for order in [
        [ObjectId(1), ObjectId(2), ObjectId(3)],
        [ObjectId(3), ObjectId(2), ObjectId(1)],
    ] {
        for suppress in [false, true] {
            let mut g = game(
                &defs,
                &[
                    ("watcher", A, Zone::Hand),
                    ("watcher", B, Zone::Hand),
                    (
                        if suppress { "suppressor" } else { "watcher" },
                        A,
                        Zone::Hand,
                    ),
                ],
            );
            enter_batch(&defs, &mut g.snapshot, &order).unwrap();
            let triggers = &g.snapshot.waiting_triggers;
            assert_eq!(triggers.len(), if suppress { 0 } else { 6 });
            if !suppress {
                assert_eq!(triggers.iter().filter(|t| t.controller == A).count(), 4);
                assert_eq!(triggers.iter().filter(|t| t.controller == B).count(), 2);
                for o in g.snapshot.state.objects.values() {
                    assert_eq!(
                        triggers
                            .iter()
                            .filter(|t| t.kind.source() == Some(o.id))
                            .count(),
                        2
                    );
                }
            }
        }
    }
}

#[test]
fn suppression_uses_event_type_and_watchers_filter_current_controller() {
    for filter in [
        EntryController::Any,
        EntryController::You,
        EntryController::Opponent,
    ] {
        for event_controller in [A, B] {
            for kind in [CardType::Land, CardType::Artifact, CardType::Creature] {
                for suppressor in [
                    StaticAbility::SuppressCreatureEntryTriggers,
                    StaticAbility::SuppressArtifactAndCreatureEntryTriggers,
                ] {
                    let entering = match kind {
                        CardType::Land => Definition::BasicLand { mana: Mana::Green },
                        CardType::Artifact => Definition::Artifact {
                            mana_ability: None,
                            cost: ManaCost::default(),
                            static_abilities: BTreeSet::new(),
                            enter_triggers: vec![],
                            ability: None,
                        },
                        _ => Definition::Creature {
                            additional_types: Default::default(),
                            cost: ManaCost::default(),
                            stats: Stats::Fixed {
                                power: 1,
                                toughness: 1,
                            },
                            keywords: BTreeSet::new(),
                            abilities: Default::default(),
                        },
                    };
                    let defs = Definitions::from([
                        ("watcher".into(), watcher([kind].into(), filter, true)),
                        ("entering".into(), entering),
                        (
                            "suppressor".into(),
                            Definition::Artifact {
                                mana_ability: None,
                                cost: ManaCost::default(),
                                static_abilities: [suppressor].into(),
                                enter_triggers: vec![],
                                ability: None,
                            },
                        ),
                    ]);
                    let mut g = game(
                        &defs,
                        &[
                            ("watcher", A, Zone::Battlefield),
                            ("entering", event_controller, Zone::Hand),
                            ("suppressor", B, Zone::Battlefield),
                        ],
                    );
                    // Controller is deliberately different from owner.
                    g.snapshot
                        .state
                        .objects
                        .get_mut(&ObjectId(1))
                        .unwrap()
                        .controller = B;
                    enter_battlefield(&defs, &mut g.snapshot, ObjectId(2)).unwrap();
                    let suppressed = kind == CardType::Creature
                        || (kind == CardType::Artifact
                            && suppressor
                                == StaticAbility::SuppressArtifactAndCreatureEntryTriggers);
                    let matches = match filter {
                        EntryController::Any => true,
                        EntryController::You => event_controller == B,
                        EntryController::Opponent => event_controller != B,
                    };
                    assert_eq!(
                        g.snapshot.waiting_triggers.len(),
                        usize::from(matches && !suppressed)
                    );
                    assert!(
                        g.snapshot
                            .waiting_triggers
                            .iter()
                            .all(|t| t.controller == B)
                    );
                }
            }
        }
    }
}

#[test]
fn life_gain_overflow_rejects_the_whole_resolving_action() {
    let defs = Definitions::from([(
        "gain".into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions: vec![
                Instruction::GainLife { amount: 1 },
                Instruction::GainLife { amount: 1 },
            ],
        },
    )]);
    let mut g = game(&defs, &[("gain", A, Zone::Hand)]);
    g.snapshot.state.life[0] = i32::MAX - 1;
    g.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(1),
            payment: [0; 6],
        },
    )
    .unwrap();
    g.act(A, &Action::Pass).unwrap();
    let before = g.snapshot.clone();
    assert_eq!(g.act(B, &Action::Pass), Err(Error::Capacity));
    assert_eq!(g.snapshot, before);
}
