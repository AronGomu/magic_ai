use super::*;
use Player::{One as A, Two as B};

fn creature() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 1,
        },
        keywords: BTreeSet::new(),
        abilities: CreatureAbilities::default(),
    }
}
fn setup(objects: &[(&str, Player, Zone)]) -> Setup {
    Setup {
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
    }
}
fn rule(player: ReplacementPlayer, include_tokens: bool) -> GraveyardReplacement {
    GraveyardReplacement {
        counter: None,
        player,
        include_tokens,
    }
}
fn definitions() -> Definitions {
    let mut defs = Definitions::from([
        ("source".into(), creature()),
        (
            "hit both".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Sorcery,
                instructions: vec![
                    Instruction::Damage {
                        target: Target::Object(ObjectId(1)),
                        amount: 1,
                    },
                    Instruction::Damage {
                        target: Target::Object(ObjectId(2)),
                        amount: 1,
                    },
                ],
            },
        ),
    ]);
    defs.set_graveyard_replacements("source", vec![rule(ReplacementPlayer::Any, true)])
        .unwrap();
    defs
}

#[test]
fn simultaneous_dying_sources_choose_apnap_and_remain_applicable_until_commit() {
    let defs = definitions();
    let mut game = Game::with_turns(
        &defs,
        &setup(&[
            ("source", A, Zone::Battlefield),
            ("source", B, Zone::Battlefield),
            ("hit both", A, Zone::Hand),
        ]),
    )
    .unwrap();
    game.act(
        A,
        &Action::CastSpell {
            spell: ObjectId(3),
            payment: [0; 6],
        },
    )
    .unwrap();
    game.act(A, &Action::Pass).unwrap();
    game.act(B, &Action::Pass).unwrap();
    // Finishing the spell is its own event, before the simultaneous lethal SBAs.
    for (actor, object, selected) in [
        (A, ObjectId(4), ObjectId(1)),
        (A, ObjectId(1), ObjectId(2)),
        (B, ObjectId(2), ObjectId(1)),
    ] {
        let prompt = game.replacement_prompt(actor).unwrap().unwrap();
        assert_eq!(game.decision_actor(), Some(actor));
        assert!(
            matches!(prompt.event, ReplacementEvent::Zone { object: moved, .. } if moved == object)
        );
        assert_eq!(prompt.effects.len(), 2);
        assert_eq!(
            game.replacement_prompt(actor.opponent()),
            Err(Error::Priority)
        );
        assert_eq!(game.priority_prompt(actor), Err(Error::PendingDecision));
        assert!(game.resolution_prompt(actor).unwrap().is_none());
        let before = game.snapshot.clone();
        assert_eq!(game.act(actor, &Action::Pass), Err(Error::PendingDecision));
        assert_eq!(game.snapshot, before);
        let effect = ReplacementId {
            source: selected,
            ability: 0,
            temporary: false,
        };
        assert_eq!(
            game.act(actor.opponent(), &Action::ChooseReplacement { effect }),
            Err(Error::Priority)
        );
        assert_eq!(game.snapshot, before);
        assert_eq!(
            game.act(
                actor,
                &Action::ChooseReplacement {
                    effect: ReplacementId {
                        source: ObjectId(999),
                        ability: 0,
                        temporary: false,
                    }
                }
            ),
            Err(Error::Choice)
        );
        assert_eq!(game.snapshot, before);
        // Canonical suspension survives serialization; the private transaction
        // base and prior choices are not inferred from observer-visible state.
        let snapshot: Snapshot =
            serde_json::from_slice(&serde_json::to_vec(&game.snapshot).unwrap()).unwrap();
        assert_eq!(snapshot, game.snapshot);
        let mut restored = Game {
            definitions: &defs,
            snapshot,
        };
        restored
            .act(actor, &Action::ChooseReplacement { effect })
            .unwrap();
        game.act(actor, &Action::ChooseReplacement { effect })
            .unwrap();
        assert_eq!(game.snapshot, restored.snapshot);
        if object != ObjectId(2) {
            assert_eq!(
                game.snapshot
                    .state
                    .objects
                    .values()
                    .filter(|o| o.zone == Zone::Battlefield)
                    .count(),
                2
            );
        }
    }
    assert!(game.snapshot.replacement.is_none());
    assert!(game.snapshot.zone_decisions.is_empty());
    assert_eq!(
        game.snapshot
            .state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Exile)
            .count(),
        3
    );
    assert!(game.observe(A).creatures.is_empty());
    assert_eq!(
        game.observe(A).permanent_left_battlefield_this_turn,
        [true, true]
    );
}

#[test]
fn applicability_uses_source_zone_controller_and_destination_owner_not_token_controller() {
    for source_zone in [Zone::Battlefield, Zone::Hand, Zone::Graveyard, Zone::Exile] {
        for source_controller in [A, B] {
            for owner in [A, B] {
                for token in [false, true] {
                    for include_tokens in [false, true] {
                        let mut defs = definitions();
                        defs.insert("victim".into(), creature());
                        defs.set_graveyard_replacements(
                            "source",
                            vec![rule(ReplacementPlayer::Opponent, include_tokens)],
                        )
                        .unwrap();
                        let mut game = Game::with_turns(
                            &defs,
                            &setup(&[
                                ("source", A, source_zone),
                                ("victim", owner, Zone::Battlefield),
                            ]),
                        )
                        .unwrap();
                        game.snapshot
                            .state
                            .objects
                            .get_mut(&ObjectId(1))
                            .unwrap()
                            .controller = source_controller;
                        let victim = game.snapshot.state.objects.get_mut(&ObjectId(2)).unwrap();
                        victim.controller = owner.opponent();
                        victim.token = token;
                        let new =
                            move_object(&defs, &mut game.snapshot, ObjectId(2), Zone::Graveyard)
                                .unwrap();
                        let replaced = source_zone == Zone::Battlefield
                            && owner != source_controller
                            && (!token || include_tokens);
                        assert_eq!(
                            game.snapshot.state.objects[&new].zone,
                            if replaced {
                                Zone::Exile
                            } else {
                                Zone::Graveyard
                            }
                        );
                        assert_eq!(game.snapshot.state.objects[&new].owner, owner);
                        assert_eq!(game.snapshot.state.objects[&new].controller, owner);
                    }
                }
            }
        }
    }
}

#[test]
fn invalid_batch_and_capacity_failure_do_not_commit_partial_moves() {
    let defs = definitions();
    let mut game = Game::with_turns(
        &defs,
        &setup(&[("source", A, Zone::Hand), ("source", B, Zone::Hand)]),
    )
    .unwrap();
    let before = game.snapshot.clone();
    assert_eq!(
        move_batch(
            &defs,
            &mut game.snapshot,
            &[ObjectId(1), ObjectId(1)],
            Zone::Graveyard
        ),
        Err(Error::Choice)
    );
    assert_eq!(game.snapshot, before);
    game.snapshot.state.next_id = u64::MAX - 1;
    let before = game.snapshot.clone();
    assert_eq!(
        move_batch(
            &defs,
            &mut game.snapshot,
            &[ObjectId(1), ObjectId(2)],
            Zone::Graveyard
        ),
        Err(Error::Capacity)
    );
    assert_eq!(game.snapshot, before);
}

#[test]
fn replacement_metadata_is_content_and_is_cleared_when_definitions_are_removed() {
    let mut defs = definitions();
    let baseline = serde_json::to_vec(&defs).unwrap();
    let round_trip: Definitions = serde_json::from_slice(&baseline).unwrap();
    assert_eq!(round_trip, defs);
    assert!(!defs.graveyard_replacements("source").is_empty());
    defs.insert("source".into(), creature());
    assert!(defs.graveyard_replacements("source").is_empty());
    defs.set_graveyard_replacements("source", vec![rule(ReplacementPlayer::Any, true)])
        .unwrap();
    defs.remove("source");
    assert!(defs.graveyard_replacements("source").is_empty());
    assert!(
        defs.set_graveyard_replacements("hit both", vec![rule(ReplacementPlayer::Any, true)])
            .is_err()
    );
}
