use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{
        Action, AlternativePayment, AlternativePrompt, CastPayment, DamageAllocation, Game, Mana,
        Setup, SetupObject, SpellKind, Target,
    },
};

#[test]
fn fury_casts_for_mana_or_evoke_and_respects_entry_suppression() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (evoke, suppressed, sacrifice_first) in [
            (false, false, false),
            (true, false, false),
            (true, false, true),
            (true, true, false),
        ] {
            let mut setup = Setup {
                active: actor,
                life: [20, 20],
                objects: [
                    ("Fury", actor, Zone::Hand),
                    ("Lightning Bolt", actor, Zone::Hand),
                    ("Ponder", actor, Zone::Hand),
                    ("Grizzly Bears", opponent, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            if suppressed {
                setup.objects.push(SetupObject {
                    card: "Torpor Orb".into(),
                    owner: opponent,
                    zone: Zone::Battlefield,
                });
            }
            if !evoke {
                setup.objects.extend((0..5).map(|_| SetupObject {
                    card: "Mountain".into(),
                    owner: actor,
                    zone: Zone::Battlefield,
                }));
            }
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            let resolve = |game: &mut Game<'_>| {
                game.act(actor, &Action::Pass).unwrap();
                game.act(opponent, &Action::Pass).unwrap();
            };
            if evoke {
                let offer = game.creature_cast_prompt(actor, Id(1)).unwrap();
                assert!(matches!(offer.alternative.unwrap().choice,
                    AlternativePrompt::ExileCard { life: 0, candidates } if candidates == [Id(2)]));
                assert!(
                    game.priority_prompt(actor)
                        .unwrap()
                        .creature_spells
                        .contains(&Id(1))
                );
                let cast = |card| Action::CastSpellPaid {
                    spell: Id(1),
                    payment: CastPayment::Alternative(AlternativePayment::ExileCard { card }),
                };
                let before = game.observe(actor);
                assert!(game.act(actor, &cast(Id(3))).is_err());
                assert_eq!(game.observe(actor), before);
                game.act(actor, &cast(Id(2))).unwrap();
                assert!(
                    game.observe(actor)
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Lightning Bolt" && o.zone == Zone::Exile)
                );
            } else {
                for source in (5..10).map(Id) {
                    game.act(
                        actor,
                        &Action::TapLand {
                            source,
                            mana: Mana::Red,
                        },
                    )
                    .unwrap();
                }
                game.act(
                    actor,
                    &Action::CastCreature {
                        spell: Id(1),
                        payment: [0, 0, 0, 5, 0, 0],
                    },
                )
                .unwrap();
            }
            assert_eq!(game.observe(actor).stack.len(), 1);
            resolve(&mut game);
            if suppressed {
                assert!(game.observe(actor).stack.is_empty());
                assert!(game.trigger_target_prompt(actor).unwrap().is_none());
            } else {
                if evoke {
                    let prompt = game.trigger_prompt(actor).unwrap().unwrap();
                    assert_eq!(prompt.abilities.len(), 2);
                    let mut order = prompt.abilities;
                    order.sort_by_key(|item| {
                        matches!(item.kind, SpellKind::PendingTargetedTrigger { .. })
                            != sacrifice_first
                    });
                    game.act(
                        actor,
                        &Action::OrderTriggers {
                            abilities: order.iter().map(|item| item.object).collect(),
                        },
                    )
                    .unwrap();
                }
                let prompt = game.trigger_target_prompt(actor).unwrap().unwrap();
                assert_eq!(prompt.divided_damage, Some(4));
                assert!(prompt.targets.contains(&Target::Object(Id(4))));
                game.act(
                    actor,
                    &Action::ChooseTriggerDamage {
                        ability: prompt.ability.object,
                        assignments: vec![DamageAllocation {
                            target: Id(4),
                            amount: 4,
                        }],
                    },
                )
                .unwrap();
                assert_eq!(game.observe(actor).stack.len(), if evoke { 2 } else { 1 });
                if sacrifice_first {
                    resolve(&mut game);
                    let view = game.observe(actor);
                    assert!(
                        view.state
                            .public_objects
                            .iter()
                            .any(|o| o.card == "Fury" && o.zone == Zone::Graveyard)
                    );
                    assert!(
                        view.state
                            .public_objects
                            .iter()
                            .any(|o| o.id == Id(4) && o.zone == Zone::Battlefield)
                    );
                }
                resolve(&mut game);
                assert!(
                    game.observe(actor)
                        .state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Grizzly Bears" && o.zone == Zone::Graveyard)
                );
                if evoke && !sacrifice_first {
                    resolve(&mut game);
                }
            }
            let end = game.observe(actor);
            assert!(end.stack.is_empty());
            assert!(end.state.public_objects.iter().any(|o| o.card == "Fury"
                && o.zone
                    == if evoke && !suppressed {
                        Zone::Graveyard
                    } else {
                        Zone::Battlefield
                    }));
        }
    }
}
