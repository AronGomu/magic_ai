//! Ordinary land play, the separately queued trigger, and its consumers.
use super::*;

const FALLS: &str = "Thundering Falls";
const ORB: &str = "Torpor Orb";
const CONSIGN: &str = "Consign to Memory";
const CHANNELER: &str = "Dragon's Rage Channeler";
const TOP: &str = "Gilded Drake";
const BLUE: [u16; 6] = [0, 1, 0, 0, 0, 0];

fn public_card(g: &Fixture<'_>, card: &str, zone: Zone) -> Option<mtg_core::PublicObject> {
    let find = |actor| {
        g.view(actor)
            .state
            .public_objects
            .into_iter()
            .find(|o| o.card == card && o.zone == zone)
    };
    let first = find(Player::One);
    assert_eq!(first, find(Player::Two));
    first
}

fn priority(g: &Fixture<'_>, actor: Player) -> PriorityPrompt {
    let Some(Prompt::Priority(prompt)) = g.0.observe(actor).unwrap().prompt else {
        panic!("missing priority prompt for {actor:?}");
    };
    prompt
}

fn assert_channeler(g: &Fixture<'_>, power: i32) {
    for observer in [Player::One, Player::Two] {
        assert!(
            g.view(observer)
                .creatures
                .iter()
                .any(|c| { c.object == Id(2) && c.power == power && c.toughness == power })
        );
    }
}

fn advance_to_next_main(g: &mut Fixture<'_>, actor: Player) {
    let defs = g.0.definitions;
    for _ in 0..60 {
        let turn = g.view(actor).turn.unwrap();
        if turn.active == actor && turn.number > 1 && turn.step == Step::PrecombatMain {
            assert_eq!(turn.lands_played, 0);
            return;
        }
        let decider = g.game().decision_actor().unwrap();
        match g.0.observe(decider).unwrap().prompt {
            Some(Prompt::Turn(_)) => {
                let decision = crate::choose_decision(
                    g.game(),
                    &mut GeneralistPolicy::new(defs),
                    &mut WorkBudget { remaining: 10000 },
                )
                .unwrap();
                g.act(decision.action);
            }
            Some(Prompt::Priority(_)) => g.pass(),
            prompt => panic!("unexpected decision while advancing: {prompt:?}"),
        }
    }
    panic!("next main phase for {actor:?} was not reached");
}

#[test]
fn ordinary_falls_play_and_independent_surveil_replay_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        for branch in ["keep", "mill", "source-loss", "consign"] {
            let (mill, destroyed, countered) = (
                matches!(branch, "mill" | "source-loss"),
                branch == "source-loss",
                branch == "consign",
            );
            let mut objects = vec![
                object(FALLS, actor, Hand),
                object(CHANNELER, actor, Battlefield),
                object(ORB, other, Battlefield),
                object("Wasteland", other, Battlefield),
                object(CONSIGN, other, Hand),
                object("Island", other, Battlefield),
                object(TOP, actor, Library),
                object("Mountain", actor, Library),
                object("Mountain", other, Library),
                object("Mishra's Bauble", actor, Graveyard),
                object("Ponder", actor, Graveyard),
                object("Mountain", actor, Hand),
            ];
            // Source loss supplies the third type on that branch. Mill is
            // still required to cross the four-type boundary.
            if !destroyed {
                objects.push(object(BOLT, actor, Graveyard));
            }
            let mut g = Fixture::with_source(
                &defs,
                actor,
                [20; 2],
                objects,
                rules::Source {
                    engine: "project-original".into(),
                    revision: "Q02 CARD28 ordinary play v1".into(),
                    file: file!().into(),
                    method: format!("falls-{branch}-{actor:?}"),
                    license: "project".into(),
                },
            );
            assert_eq!(priority(&g, actor).lands, [Id(1), Id(12)]);
            let play = Action::PlayLand { land: Id(1) };
            g.reject(other, g.0.revision, play.clone());
            if branch == "mill" {
                g.bot(&play);
            } else {
                g.act(play);
            }
            let land = public_card(&g, FALLS, Battlefield).unwrap();
            assert_ne!(land.id, Id(1));
            assert_eq!(
                (land.owner, land.controller, land.tapped),
                (actor, actor, true)
            );
            let trigger = g.top(actor);
            for observer in [actor, other] {
                let view = g.view(observer);
                assert_eq!(view.state.priority, actor);
                assert_eq!(view.turn.unwrap().lands_played, 1);
                assert_eq!(view.stack.len(), 1);
                assert_eq!(view.stack[0].controller, actor);
                assert!(matches!(
                    &view.stack[0].kind,
                    SpellKind::TriggeredAbility { source, source_card, .. }
                        if *source == land.id && source_card == FALLS
                ));
                let current = &view.characteristics[&land.id];
                assert_eq!(current.types, [CardType::Land].into());
                assert_eq!(
                    current.subtypes,
                    ["Island".into(), "Mountain".into()].into()
                );
                assert!(!current.supertypes.contains("Basic"));
                assert_no_private_id(&g.view(observer), Id(7));
            }
            assert!(priority(&g, actor).lands.is_empty());
            assert!(!priority(&g, actor).mana_sources.contains(&land.id));
            g.reject(actor, g.0.revision, Action::PlayLand { land: Id(12) });
            g.reject(
                actor,
                g.0.revision,
                Action::TapLand {
                    source: land.id,
                    mana: Mana::Blue,
                },
            );
            assert_channeler(&g, 1);

            if destroyed || countered {
                g.pass();
                if destroyed {
                    let target = Target::Object(land.id);
                    let Prompt::Activation(prompt) =
                        g.0.query(g.0.revision, other, Query::Activation(Id(4)))
                            .unwrap()
                    else {
                        panic!("missing Wasteland targets");
                    };
                    assert!(prompt.targets.contains(&target));
                    assert!(!prompt.targets.contains(&Target::Object(Id(6))));
                    g.act(Action::ActivateLand {
                        source: Id(4),
                        target,
                    });
                } else {
                    assert_eq!(
                        g.query_cast(other, Id(5)).targets,
                        [Target::Object(trigger)]
                    );
                    let answer = |target| Action::CastReplicate {
                        spell: Id(5),
                        target: Target::Object(target),
                        times: 0,
                        payment: BLUE,
                    };
                    let mana = vec![use_mana(6, Mana::Blue)];
                    g.reject(other, g.0.revision, staged(answer(land.id), mana.clone()));
                    g.act(staged(answer(trigger), mana));
                }
                assert_eq!(g.view(actor).stack.len(), 2);
                g.pair();
                if destroyed {
                    assert!(public_card(&g, FALLS, Battlefield).is_none());
                    let dead = public_card(&g, FALLS, Graveyard).unwrap();
                    assert_ne!(dead.id, land.id);
                    assert_eq!(dead.owner, actor);
                    assert_eq!(g.top(actor), trigger);
                    assert_eq!(g.view(other).stack.len(), 1);
                    assert_channeler(&g, 1);
                } else {
                    assert!(g.view(actor).stack.is_empty());
                    assert!(g.view(actor).resolving.is_none());
                    assert_eq!(public_card(&g, FALLS, Battlefield), Some(land.clone()));
                    assert!(public_card(&g, CONSIGN, Graveyard).is_some());
                }
            }

            if !countered {
                g.pair();
                let Some(Prompt::Resolution(ResolutionPrompt::Surveil {
                    actor: decider,
                    cards,
                    ..
                })) = g.0.observe(actor).unwrap().prompt
                else {
                    panic!("Falls trigger lost its surveil decision");
                };
                assert_eq!(decider, actor);
                assert_eq!(g.view(actor).resolving.unwrap().object, trigger);
                assert_eq!(cards.len(), 1);
                let card = &cards[0];
                assert_eq!((card.id, card.card.as_str()), (Id(7), TOP));
                assert!(g.0.observe(other).unwrap().prompt.is_none());
                assert_no_private_id(&g.view(other), card.id);
                assert!(public_card(&g, TOP, Graveyard).is_none());
                let choose = |graveyard, top| Action::Resolve {
                    choice: ResolutionChoice::Surveil { graveyard, top },
                };
                let valid = if mill {
                    choose(vec![card.id], vec![])
                } else {
                    choose(vec![], vec![card.id])
                };
                let revision = g.0.revision;
                g.reject(actor, revision, choose(vec![Id(8)], vec![]));
                g.reject(actor, revision, choose(vec![card.id], vec![card.id]));
                g.reject(actor, revision, choose(vec![], vec![]));
                g.reject(other, revision, valid.clone());
                g.reject(actor, revision - 1, valid.clone());
                if branch == "mill" {
                    g.bot(&valid);
                } else {
                    g.act(valid);
                }
            }

            assert!(g.view(actor).stack.is_empty());
            assert!(g.view(actor).resolving.is_none());
            assert!(priority(&g, actor).lands.is_empty());
            g.reject(actor, g.0.revision, Action::PlayLand { land: Id(12) });
            assert_channeler(&g, if mill { 3 } else { 1 });
            assert_eq!(
                g.view(actor).state.library_sizes[actor.index()],
                if mill { 1 } else { 2 }
            );
            if mill {
                let card = public_card(&g, TOP, Graveyard).unwrap();
                assert_ne!(card.id, Id(7));
                assert_eq!(card.owner, actor);
            } else {
                assert!(public_card(&g, TOP, Graveyard).is_none());
                assert_no_private_id(&g.view(other), Id(7));
            }
            assert_eq!(public_card(&g, ORB, Battlefield).unwrap().id, Id(3));

            // Advance through ordinary turn decisions to our next main.
            // The draw witnesses the exact top, and untap enables both colors.
            advance_to_next_main(&mut g, actor);
            let view = g.view(actor);
            let drawn = view.state.own_hand.iter().find(|o| o.id != Id(12)).unwrap();
            assert_eq!(drawn.card, if mill { "Mountain" } else { TOP });
            assert_no_private_id(&g.view(other), drawn.id);
            if !destroyed {
                let current = public_card(&g, FALLS, Battlefield).unwrap();
                assert_eq!((current.id, current.tapped), (land.id, false));
                assert!(priority(&g, actor).mana_sources.contains(&land.id));
                let Prompt::Mana(prompt) =
                    g.0.query(g.0.revision, actor, Query::Mana(land.id))
                        .unwrap()
                else {
                    panic!("missing Falls mana choices");
                };
                assert_eq!(prompt.choices, [Mana::Blue, Mana::Red]);
                let mana = if mill { Mana::Red } else { Mana::Blue };
                g.reject(
                    actor,
                    g.0.revision,
                    Action::TapLand {
                        source: land.id,
                        mana: Mana::Green,
                    },
                );
                tap(&mut g, land.id.0, mana);
                for observer in [actor, other] {
                    let view = g.view(observer);
                    assert_eq!(view.mana[actor.index()][mana.index()], 1);
                    assert_eq!(view.mana[actor.index()].iter().sum::<u16>(), 1);
                    assert_eq!(view.state.priority, actor);
                    assert!(view.stack.is_empty());
                }
                assert!(public_card(&g, FALLS, Battlefield).unwrap().tapped);
                g.reject(
                    actor,
                    g.0.revision,
                    Action::TapLand {
                        source: land.id,
                        mana,
                    },
                );
            }
            g.replay_to("Q02_FALLS_EVIDENCE_DIR");
        }
    }
}

#[test]
fn falls_surveil_changes_heat_damage_paid_by_the_same_land() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        for mill in [false, true] {
            let mut g = Fixture::with_source(
                &defs,
                actor,
                [20; 2],
                vec![
                    object(FALLS, actor, Hand),
                    object(CHANNELER, other, Battlefield),
                    object("Unholy Heat", actor, Hand),
                    object(TOP, actor, Library),
                    object("Mountain", actor, Library),
                    object("Mountain", other, Library),
                    object("Mishra's Bauble", actor, Graveyard),
                    object("Ponder", actor, Graveyard),
                    object(BOLT, actor, Graveyard),
                    object("Mishra's Bauble", other, Graveyard),
                    object("Ponder", other, Graveyard),
                    object(BOLT, other, Graveyard),
                    object("Island", other, Graveyard),
                ],
                rules::Source {
                    engine: "project-original".into(),
                    revision: "Q02 CARD28 Heat payoff v1".into(),
                    file: file!().into(),
                    method: format!(
                        "falls-heat-{}-{actor:?}",
                        if mill { "mill" } else { "keep" }
                    ),
                    license: "project".into(),
                },
            );
            g.act(Action::PlayLand { land: Id(1) });
            let land = public_card(&g, FALLS, Battlefield).unwrap();
            assert!(land.tapped);
            g.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::Surveil { cards, .. })) =
                g.0.observe(actor).unwrap().prompt
            else {
                panic!("missing Falls surveil");
            };
            assert_eq!((cards[0].id, cards[0].card.as_str()), (Id(4), TOP));
            g.act(Action::Resolve {
                choice: ResolutionChoice::Surveil {
                    graveyard: if mill { vec![Id(4)] } else { vec![] },
                    top: if mill { vec![] } else { vec![Id(4)] },
                },
            });
            // The defending Channeler is required to attack on the intervening turn.
            // Its graveyard is held fixed, so its 3 toughness is identical here.
            advance_to_next_main(&mut g, actor);
            assert_channeler(&g, 3);
            let target = Target::Object(Id(2));
            assert_eq!(g.query_cast(actor, Id(3)).targets, [target]);
            let heat = cast(3, target, RED);
            let red = vec![use_mana(land.id.0, Mana::Red)];
            let Prompt::ManaPayment(prompt) =
                g.0.query(
                    g.0.revision,
                    actor,
                    Query::ManaPayment {
                        action: Box::new(heat.clone()),
                        abilities: red.clone(),
                    },
                )
                .unwrap()
            else {
                panic!("Heat must offer staged red payment");
            };
            assert_eq!(prompt.available, RED);
            g.act(staged(heat, red));
            assert!(public_card(&g, FALLS, Battlefield).unwrap().tapped);
            assert!(public_card(&g, "Unholy Heat", Graveyard).is_none());
            assert_eq!(g.view(actor).stack.len(), 1);
            g.pair();
            assert!(g.view(actor).stack.is_empty());
            assert!(public_card(&g, "Unholy Heat", Graveyard).is_some());
            if mill {
                assert!(public_card(&g, CHANNELER, Battlefield).is_none());
                let dead = public_card(&g, CHANNELER, Graveyard).unwrap();
                assert_eq!(dead.owner, other);
                assert_ne!(dead.id, Id(2));
            } else {
                for observer in [actor, other] {
                    let live = g
                        .view(observer)
                        .creatures
                        .into_iter()
                        .find(|c| c.object == Id(2))
                        .unwrap();
                    assert_eq!((live.toughness, live.damage), (3, 2));
                }
            }
            g.replay_to("Q02_FALLS_EVIDENCE_DIR");
        }
    }
}
