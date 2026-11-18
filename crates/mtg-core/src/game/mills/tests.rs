use super::*;
use Player::{One as A, Two as B};

fn creature() -> Definition {
    Definition::Creature {
        additional_types: Default::default(),
        cost: ManaCost::default(),
        stats: Stats::Fixed {
            power: 1,
            toughness: 2,
        },
        keywords: BTreeSet::new(),
        abilities: Default::default(),
    }
}
fn watcher(zone: MillSourceZone, player: MillPlayer, ability: MillAbility) -> MillWatcher {
    MillWatcher {
        player,
        source_zone: zone,
        nonland: true,
        ability,
    }
}
fn gain() -> MillAbility {
    MillAbility::Instructions(vec![Instruction::GainLife { amount: 1 }])
}
fn defs(w: MillWatcher) -> Definitions {
    let mut defs = Definitions::from([
        ("watcher".into(), creature()),
        ("nonland".into(), creature()),
        ("land".into(), Definition::BasicLand { mana: Mana::Green }),
        (
            "mill".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::Mill { count: 3 }],
            },
        ),
    ]);
    defs.set_mill_watchers("watcher", vec![w]).unwrap();
    defs
}
fn game<'a>(defs: &'a Definitions, objects: &[(&str, Player, Zone)]) -> Game<'a> {
    Game::with_turns(
        defs,
        &Setup {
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
        },
    )
    .unwrap()
}
fn pass(g: &mut Game<'_>) {
    g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
}
fn order(g: &mut Game<'_>) {
    for actor in [A, B] {
        if let Ok(Some(p)) = g.trigger_prompt(actor) {
            g.act(
                actor,
                &Action::OrderTriggers {
                    abilities: p.abilities.iter().map(|a| a.object).collect(),
                },
            )
            .unwrap();
        }
    }
}
fn cast_mill(g: &mut Game<'_>) {
    let spell = g
        .observe(A)
        .state
        .own_hand
        .iter()
        .find(|o| o.card == "mill")
        .unwrap()
        .id;
    g.act(
        A,
        &Action::CastSpell {
            spell,
            payment: [0; 6],
        },
    )
    .unwrap();
    pass(g);
    pass(g);
}
fn choose(g: &mut Game<'_>, actor: Player, return_card: bool) {
    g.act(
        actor,
        &Action::Resolve {
            choice: ResolutionChoice::ReturnSourceToHand { return_card },
        },
    )
    .unwrap();
}

#[test]
fn each_nonland_mill_queues_after_batch_and_preserves_apnap() {
    let defs = defs(watcher(
        MillSourceZone::Battlefield,
        MillPlayer::Any,
        gain(),
    ));
    let mut g = game(
        &defs,
        &[
            ("watcher", A, Zone::Battlefield),
            ("watcher", B, Zone::Battlefield),
            ("mill", A, Zone::Hand),
            ("nonland", A, Zone::Library),
            ("land", A, Zone::Library),
            ("nonland", A, Zone::Library),
        ],
    );
    cast_mill(&mut g);
    assert_eq!(g.snapshot.waiting_triggers.len(), 4);
    assert_eq!(g.snapshot.state.life, [20; 2]);
    assert!(g.snapshot.turn.as_ref().unwrap().libraries[0].is_empty());
    order(&mut g);
    assert_eq!(
        g.observe(A)
            .stack
            .iter()
            .map(|s| s.controller)
            .collect::<Vec<_>>(),
        vec![A, A, B, B]
    );
    for _ in 0..4 {
        pass(&mut g);
        pass(&mut g);
    }
    assert_eq!(g.snapshot.state.life, [22; 2]);
}

#[test]
fn filters_source_zone_player_and_land_using_event_time_state() {
    for zone in [Zone::Battlefield, Zone::Graveyard, Zone::Hand, Zone::Exile] {
        for source_zone in [MillSourceZone::Battlefield, MillSourceZone::Graveyard] {
            for player in [A, B] {
                for filter in [MillPlayer::Any, MillPlayer::You, MillPlayer::Opponent] {
                    let defs = defs(watcher(source_zone, filter, gain()));
                    let mut g = game(
                        &defs,
                        &[
                            ("watcher", A, zone),
                            ("land", player, Zone::Library),
                            ("nonland", player, Zone::Library),
                        ],
                    );
                    let events = mill(&defs, &mut g.snapshot, player, 99).unwrap();
                    assert_eq!(events.len(), 2);
                    assert_eq!(events.iter().filter(|e| e.nonland).count(), 1);
                    assert!(
                        events
                            .iter()
                            .all(|e| g.snapshot.state.objects[&e.object].zone == Zone::Graveyard)
                    );
                    let matches = zone == source_zone.zone()
                        && match filter {
                            MillPlayer::Any => true,
                            MillPlayer::You => player == A,
                            MillPlayer::Opponent => player != A,
                        };
                    assert_eq!(g.snapshot.waiting_triggers.len(), usize::from(matches));
                    assert_eq!(g.snapshot.failed_draw, [false; 2]);
                }
            }
        }
    }
}

#[test]
fn graveyard_owner_and_battlefield_controller_determine_opponents() {
    for zone in [MillSourceZone::Battlefield, MillSourceZone::Graveyard] {
        let defs = defs(watcher(zone, MillPlayer::Opponent, gain()));
        let mut g = game(
            &defs,
            &[("watcher", A, zone.zone()), ("nonland", A, Zone::Library)],
        );
        g.snapshot
            .state
            .objects
            .get_mut(&ObjectId(1))
            .unwrap()
            .controller = B;
        mill(&defs, &mut g.snapshot, A, 1).unwrap();
        assert_eq!(
            g.snapshot.waiting_triggers.len(),
            usize::from(zone == MillSourceZone::Battlefield)
        );
        if zone == MillSourceZone::Battlefield {
            assert_eq!(g.snapshot.waiting_triggers[0].controller, B);
        }
    }
}

#[test]
fn empty_short_and_zero_mills_do_not_draw_or_invent_events() {
    let defs = defs(watcher(
        MillSourceZone::Battlefield,
        MillPlayer::Any,
        gain(),
    ));
    let mut g = game(
        &defs,
        &[
            ("watcher", A, Zone::Battlefield),
            ("nonland", A, Zone::Library),
        ],
    );
    assert!(mill(&defs, &mut g.snapshot, A, 0).unwrap().is_empty());
    assert_eq!(mill(&defs, &mut g.snapshot, A, 3).unwrap().len(), 1);
    assert!(mill(&defs, &mut g.snapshot, A, 3).unwrap().is_empty());
    assert_eq!(g.snapshot.waiting_triggers.len(), 1);
    assert_eq!(g.snapshot.failed_draw, [false; 2]);
}

#[test]
fn non_mill_library_moves_do_not_trigger() {
    let defs = defs(watcher(
        MillSourceZone::Battlefield,
        MillPlayer::Any,
        gain(),
    ));
    let mut g = game(
        &defs,
        &[
            ("watcher", A, Zone::Battlefield),
            ("nonland", A, Zone::Library),
            ("nonland", A, Zone::Library),
        ],
    );
    resolution::draw_cards(&defs, &mut g.snapshot, A, 1).unwrap();
    let id = g.snapshot.turn.as_ref().unwrap().libraries[0][0];
    zones::move_object(&defs, &mut g.snapshot, id, Zone::Graveyard).unwrap();
    g.snapshot.turn.as_mut().unwrap().libraries[0].clear();
    assert!(g.snapshot.waiting_triggers.is_empty());
}

#[test]
fn competing_replacements_commit_mill_events_exactly_once() {
    let mut defs = defs(watcher(
        MillSourceZone::Battlefield,
        MillPlayer::Any,
        gain(),
    ));
    for card in ["replacement-one", "replacement-two"] {
        defs.insert(card.into(), creature());
        defs.set_graveyard_replacements(
            card,
            vec![GraveyardReplacement {
                player: ReplacementPlayer::Any,
                include_tokens: true,
                counter: None,
            }],
        )
        .unwrap();
    }
    let mut g = game(
        &defs,
        &[
            ("watcher", A, Zone::Battlefield),
            ("mill", A, Zone::Hand),
            ("nonland", A, Zone::Library),
            ("nonland", A, Zone::Library),
            ("replacement-one", B, Zone::Battlefield),
            ("replacement-two", B, Zone::Battlefield),
        ],
    );
    cast_mill(&mut g);
    for index in 0..3 {
        let prompt = g.replacement_prompt(A).unwrap().unwrap();
        // The first two choices belong to the mill batch; the third is the spell's own move.
        let expected = if index < 2 {
            Zone::Library
        } else {
            Zone::Stack
        };
        assert!(matches!(prompt.event, ReplacementEvent::Zone { from, .. } if from == expected));
        assert_eq!(
            g.snapshot.waiting_triggers.len(),
            if index < 2 { 0 } else { 2 }
        );
        let before = g.snapshot.clone();
        assert!(
            g.act(
                B,
                &Action::ChooseReplacement {
                    effect: prompt.effects[0].id
                }
            )
            .is_err()
        );
        assert_eq!(before, g.snapshot);
        g.act(
            A,
            &Action::ChooseReplacement {
                effect: prompt.effects[index % 2].id,
            },
        )
        .unwrap();
    }
    assert!(g.snapshot.replacement.is_none());
    assert_eq!(g.snapshot.waiting_triggers.len(), 2);
    order(&mut g);
    for _ in 0..2 {
        pass(&mut g);
        pass(&mut g);
    }
    assert_eq!(g.snapshot.state.life, [22, 20]);
    assert_eq!(
        g.snapshot
            .state
            .objects
            .values()
            .filter(|o| o.card == "nonland" && o.zone == Zone::Exile)
            .count(),
        2
    );
}

#[test]
fn optional_return_accept_decline_and_duplicate_trigger_identity() {
    for first_accepts in [false, true] {
        let defs = defs(watcher(
            MillSourceZone::Graveyard,
            MillPlayer::Opponent,
            MillAbility::MayReturnSourceToHand,
        ));
        let mut g = game(
            &defs,
            &[
                ("watcher", B, Zone::Graveyard),
                ("mill", A, Zone::Hand),
                ("nonland", A, Zone::Library),
                ("nonland", A, Zone::Library),
            ],
        );
        cast_mill(&mut g);
        order(&mut g);
        pass(&mut g);
        pass(&mut g);
        assert_eq!(
            g.resolution_prompt(B).unwrap(),
            Some(ResolutionPrompt::ReturnSourceToHand {
                actor: B,
                source: ObjectId(1)
            })
        );
        let before = g.snapshot.clone();
        assert_eq!(
            g.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::ReturnSourceToHand { return_card: true }
                }
            ),
            Err(Error::Priority)
        );
        assert_eq!(g.act(B, &Action::Pass), Err(Error::PendingDecision));
        assert_eq!(before, g.snapshot);
        choose(&mut g, B, first_accepts);
        pass(&mut g);
        pass(&mut g);
        if first_accepts {
            assert!(g.resolution_prompt(B).unwrap().is_none());
        } else {
            assert!(g.resolution_prompt(B).unwrap().is_some());
            choose(&mut g, B, true);
        }
        let hand = g.observe(B).state.own_hand;
        assert_eq!(hand.len(), 1);
        assert_eq!(hand[0].card, "watcher");
        assert_ne!(hand[0].id, ObjectId(1));
        assert!(g.observe(A).stack.is_empty());
    }
}

#[test]
fn source_departure_and_return_as_new_identity_do_not_reenable_old_trigger() {
    for return_to_graveyard in [false, true] {
        let defs = defs(watcher(
            MillSourceZone::Graveyard,
            MillPlayer::Opponent,
            MillAbility::MayReturnSourceToHand,
        ));
        let mut g = game(
            &defs,
            &[
                ("watcher", B, Zone::Graveyard),
                ("mill", A, Zone::Hand),
                ("nonland", A, Zone::Library),
            ],
        );
        cast_mill(&mut g);
        let fresh = zones::move_object(&defs, &mut g.snapshot, ObjectId(1), Zone::Exile).unwrap();
        if return_to_graveyard {
            zones::move_object(&defs, &mut g.snapshot, fresh, Zone::Graveyard).unwrap();
        }
        pass(&mut g);
        pass(&mut g);
        assert!(g.resolution_prompt(B).unwrap().is_none());
        assert!(g.observe(B).state.own_hand.is_empty());
    }
}

#[test]
fn source_milled_in_batch_is_visible_to_committed_events() {
    let defs = defs(watcher(MillSourceZone::Graveyard, MillPlayer::Any, gain()));
    let mut g = game(
        &defs,
        &[("watcher", A, Zone::Library), ("nonland", A, Zone::Library)],
    );
    let events = mill(&defs, &mut g.snapshot, A, 2).unwrap();
    assert_eq!(g.snapshot.waiting_triggers.len(), 2);
    assert!(
        g.snapshot
            .waiting_triggers
            .iter()
            .all(|t| t.kind.source() == Some(events[0].object))
    );
}

#[test]
fn definition_metadata_is_removed_with_replaced_removed_or_retained_cards() {
    for operation in 0..3 {
        let mut defs = defs(watcher(
            MillSourceZone::Graveyard,
            MillPlayer::Opponent,
            MillAbility::MayReturnSourceToHand,
        ));
        match operation {
            0 => {
                defs.insert("watcher".into(), creature());
            }
            1 => {
                defs.remove("watcher");
            }
            _ => defs.retain(|n, _| n != "watcher"),
        }
        assert!(defs.mill_watchers("watcher").is_empty());
        assert!(
            !serde_json::to_string(&defs)
                .unwrap()
                .contains("mill_watchers")
        );
    }
    let mut defs = defs(watcher(
        MillSourceZone::Graveyard,
        MillPlayer::Opponent,
        MillAbility::MayReturnSourceToHand,
    ));
    assert!(
        defs.set_mill_watchers(
            "watcher",
            vec![watcher(
                MillSourceZone::Battlefield,
                MillPlayer::Any,
                MillAbility::MayReturnSourceToHand
            )]
        )
        .is_err()
    );
}
