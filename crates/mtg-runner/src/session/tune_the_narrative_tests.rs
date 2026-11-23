use super::*;
use mtg_core::PlayerCounterKind::Energy;

#[test]
fn tune_the_narrative_draws_and_grants_energy_to_its_caster_off_turn() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("tune-the-narrative-{actor:?}"),
            opponent,
            [20; 2],
            vec![
                object("Tune the Narrative", actor, Hand),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Library),
                object("Forest", opponent, Library),
            ],
        );
        game.pass();
        game.act(staged(
            Action::CastSpell {
                spell: Id(1),
                payment: [0, 1, 0, 0, 0, 0],
            },
            vec![use_mana(2, Mana::Blue)],
        ));
        assert!(game.view(actor).state.player_counters[actor.index()].is_empty());
        game.pair();
        let view = game.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(
            view.state.player_counters[actor.index()].get(&Energy),
            Some(&2)
        );
        assert!(!view.state.player_counters[opponent.index()].contains_key(&Energy));
        assert_eq!(view.state.library_sizes[actor.index()], 0);
        assert_eq!(view.state.library_sizes[opponent.index()], 1);
        assert!(
            view.state
                .own_hand
                .iter()
                .any(|card| card.card == "Mountain")
        );
        game.replay_to("TUNE_THE_NARRATIVE_EVIDENCE_DIR");
    }
}

#[test]
fn infernal_contract_draws_four_and_rounds_life_loss_up() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        for starting_life in [19, 20] {
            let mut life = [20; 2];
            life[actor.index()] = starting_life;
            let mut objects = vec![object("Infernal Contract", actor, Hand)];
            objects.extend((0..3).map(|_| object("Swamp", actor, Battlefield)));
            objects.extend((0..4).map(|_| object("Island", actor, Library)));
            let mut game = Fixture::new(
                &defs,
                &format!("infernal-contract-{actor:?}-{starting_life}"),
                actor,
                life,
                objects,
            );
            game.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 0, 3, 0, 0, 0],
                },
                (2..=4).map(|id| use_mana(id, Mana::Black)).collect(),
            ));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(view.state.life[actor.index()], starting_life / 2);
            assert_eq!(view.state.life[actor.opponent().index()], 20);
            assert_eq!(view.state.library_sizes[actor.index()], 0);
            assert_eq!(view.state.own_hand.len(), 4);
            game.replay_to("INFERNAL_CONTRACT_EVIDENCE_DIR");
        }
    }
}

#[test]
fn weather_the_storm_copies_once_for_each_prior_cast_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("weather-the-storm-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object("Weather the Storm", actor, Hand),
                object("Forest", actor, Battlefield),
                object("Forest", actor, Battlefield),
                object(BOLT, actor, Hand),
                object("Mountain", actor, Battlefield),
                object(BOLT, opponent, Hand),
                object("Mountain", opponent, Battlefield),
            ],
        );
        game.act(staged(
            cast(4, Target::Player(opponent), RED),
            vec![use_mana(5, Mana::Red)],
        ));
        game.pair();
        game.pass();
        game.act(staged(
            cast(6, Target::Player(actor), RED),
            vec![use_mana(7, Mana::Red)],
        ));
        game.pair();
        game.act(staged(
            Action::CastSpell {
                spell: Id(1),
                payment: [0, 0, 0, 0, 2, 0],
            },
            vec![use_mana(2, Mana::Green), use_mana(3, Mana::Green)],
        ));
        assert_eq!(game.view(actor).stack.len(), 2);
        assert!(game.view(actor).stack[1].kind.is_ability());
        game.pair();
        assert_eq!(game.view(actor).stack.len(), 3);
        for expected in [20, 23, 26] {
            game.pair();
            assert_eq!(game.view(actor).state.life[actor.index()], expected);
        }
        let view = game.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(view.state.life[opponent.index()], 17);
        assert_eq!(public(&view, "Weather the Storm", Graveyard), 1);
        game.replay_to("WEATHER_THE_STORM_EVIDENCE_DIR");
    }
}

#[test]
fn red_storm_spells_copy_tokens_or_retarget_damage_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for token_spell in [false, true] {
            let name = if token_spell {
                "Empty the Warrens"
            } else {
                "Grapeshot"
            };
            let mut objects = vec![object(name, caster, Hand), object(BOLT, caster, Hand)];
            objects.extend((0..5).map(|_| object("Mountain", caster, Battlefield)));
            let mut game = Fixture::new(
                &defs,
                &format!("red-storm-{caster:?}-tokens-{token_spell}"),
                caster,
                [20; 2],
                objects,
            );
            game.act(staged(
                cast(2, Target::Player(opponent), RED),
                vec![use_mana(3, Mana::Red)],
            ));
            game.pair();
            let amount = if token_spell { 4 } else { 2 };
            let payment = [0, 0, 0, amount, 0, 0];
            let cast = if token_spell {
                Action::CastSpell {
                    spell: Id(1),
                    payment,
                }
            } else {
                cast(1, Target::Player(opponent), payment)
            };
            game.act(staged(
                cast,
                (4..4 + u64::from(amount))
                    .map(|id| use_mana(id, Mana::Red))
                    .collect(),
            ));
            assert!(game.view(caster).stack[1].kind.is_ability());
            game.pair();
            if !token_spell {
                assert!(matches!(
                    game.0.observe(caster).unwrap().prompt,
                    Some(Prompt::Resolution(ResolutionPrompt::CopyTarget { .. }))
                ));
                game.act(Action::Resolve {
                    choice: ResolutionChoice::CopyTarget {
                        target: Some(Target::Player(caster)),
                    },
                });
            }
            assert_eq!(game.view(caster).stack.len(), 2);
            game.pair();
            assert_eq!(
                public(&game.view(caster), "Goblin Token", Battlefield),
                if token_spell { 2 } else { 0 }
            );
            game.pair();
            let view = game.view(caster);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, name, Graveyard), 1);
            assert_eq!(
                public(&view, "Goblin Token", Battlefield),
                if token_spell { 4 } else { 0 }
            );
            assert_eq!(
                view.state.life[caster.index()],
                if token_spell { 20 } else { 19 }
            );
            assert_eq!(
                view.state.life[opponent.index()],
                if token_spell { 17 } else { 16 }
            );
            game.replay_to("RED_STORM_EVIDENCE_DIR");
        }
    }
}

#[test]
fn tendrils_of_agony_retargets_a_copy_and_drains_life_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("tendrils-of-agony-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object("Tendrils of Agony", caster, Hand),
                object(BOLT, caster, Hand),
                object("Mountain", caster, Battlefield),
                object("Swamp", caster, Battlefield),
                object("Swamp", caster, Battlefield),
                object("Swamp", caster, Battlefield),
                object("Swamp", caster, Battlefield),
            ],
        );
        game.act(staged(
            cast(2, Target::Player(opponent), RED),
            vec![use_mana(3, Mana::Red)],
        ));
        game.pair();
        assert_eq!(
            game.query_cast(caster, Id(1)).targets,
            [Target::Player(Player::One), Target::Player(Player::Two)]
        );
        game.act(staged(
            cast(1, Target::Player(opponent), [0, 0, 4, 0, 0, 0]),
            (4..=7).map(|id| use_mana(id, Mana::Black)).collect(),
        ));
        game.pair();
        game.act(Action::Resolve {
            choice: ResolutionChoice::CopyTarget {
                target: Some(Target::Player(caster)),
            },
        });
        assert_eq!(game.view(caster).stack.len(), 2);
        game.pair();
        let view = game.view(caster);
        assert_eq!(view.state.life[caster.index()], 20);
        assert_eq!(view.state.life[opponent.index()], 17);
        game.pair();
        let view = game.view(caster);
        assert!(view.stack.is_empty());
        assert_eq!(view.state.life[caster.index()], 22);
        assert_eq!(view.state.life[opponent.index()], 15);
        assert_eq!(public(&view, "Tendrils of Agony", Graveyard), 1);
        game.replay_to("TENDRILS_EVIDENCE_DIR");
    }
}

#[test]
fn elemental_eruption_creates_dragon_elementals_with_prowess_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut objects = vec![
            object("Elemental Eruption", caster, Hand),
            object(BOLT, caster, Hand),
            object(BOLT, caster, Hand),
        ];
        objects.extend((0..8).map(|_| object("Mountain", caster, Battlefield)));
        let mut game = Fixture::new(
            &defs,
            &format!("elemental-eruption-{caster:?}"),
            caster,
            [20; 2],
            objects,
        );
        game.act(staged(
            cast(2, Target::Player(opponent), RED),
            vec![use_mana(4, Mana::Red)],
        ));
        game.pair();
        game.act(staged(
            Action::CastSpell {
                spell: Id(1),
                payment: [0, 0, 0, 6, 0, 0],
            },
            (5..=10).map(|id| use_mana(id, Mana::Red)).collect(),
        ));
        game.pair();
        assert_eq!(game.view(caster).stack.len(), 2);
        game.pair();
        game.pair();
        let view = game.view(caster);
        let dragons = view
            .state
            .public_objects
            .iter()
            .filter(|o| o.card == "Dragon Elemental" && o.zone == Battlefield)
            .map(|o| o.id)
            .collect::<Vec<_>>();
        assert_eq!(dragons.len(), 2);
        for id in &dragons {
            let c = &view.characteristics[id];
            assert_eq!(c.stats, Some((4, 4)));
            assert_eq!(c.subtypes, ["Dragon".into(), "Elemental".into()].into());
            assert!(c.abilities.contains("Flying"));
        }
        game.act(staged(
            cast(3, Target::Player(opponent), RED),
            vec![use_mana(11, Mana::Red)],
        ));
        let order = game
            .game()
            .trigger_prompt(caster)
            .unwrap()
            .expect("order both prowess triggers");
        assert_eq!(order.abilities.len(), 2);
        game.act(Action::OrderTriggers {
            abilities: order
                .abilities
                .iter()
                .map(|ability| ability.object)
                .collect(),
        });
        assert_eq!(game.view(caster).stack.len(), 3);
        game.pair();
        game.pair();
        for id in dragons {
            assert_eq!(game.view(caster).characteristics[&id].stats, Some((5, 5)));
        }
        game.pair();
        game.replay_to("ELEMENTAL_ERUPTION_EVIDENCE_DIR");
    }
}
