use super::*;

#[test]
fn witch_enchanter_can_cast_its_front_or_play_its_land_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        for land in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("witch-enchanter-{actor:?}-land-{land}"),
                actor,
                [20; 2],
                vec![
                    object("Witch Enchanter", actor, Hand),
                    object("Plains", actor, Battlefield),
                    object("Plains", actor, Battlefield),
                    object("Plains", actor, Battlefield),
                    object("Plains", actor, Battlefield),
                    object("Mishra's Bauble", actor, Battlefield),
                    object("Grafdigger's Cage", actor.opponent(), Battlefield),
                ],
            );
            if land {
                game.act(Action::PlayLand { land: Id(1) });
                let Some(Prompt::Replacement(prompt)) = game.0.observe(actor).unwrap().prompt
                else {
                    panic!("expected Meadow's entry payment");
                };
                game.act(Action::ConfirmReplacement {
                    effect: prompt.effects[0].id,
                    accept: true,
                });
                let view = game.view(actor);
                assert_eq!(view.state.life[actor.index()], 17);
                let meadow = view
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.card == "Witch-Blessed Meadow")
                    .unwrap();
                assert!(!meadow.tapped);
                tap(&mut game, meadow.id.0, Mana::White);
            } else {
                game.act(staged(
                    Action::CastCreature {
                        spell: Id(1),
                        payment: [4, 0, 0, 0, 0, 0],
                    },
                    (2..=5).map(|id| use_mana(id, Mana::White)).collect(),
                ));
                game.pair();
                let Some(Prompt::TriggerTarget(prompt)) = game.0.observe(actor).unwrap().prompt
                else {
                    panic!("expected Witch's entry trigger");
                };
                assert_eq!(prompt.targets, [Target::Object(Id(7))]);
                game.act(Action::ChooseTriggerTarget {
                    ability: prompt.ability.object,
                    target: Some(Target::Object(Id(7))),
                });
                game.pair();
                let view = game.view(actor);
                assert_eq!(public(&view, "Witch Enchanter", Battlefield), 1);
                assert_eq!(public(&view, "Grafdigger's Cage", Graveyard), 1);
                assert_eq!(public(&view, "Mishra's Bauble", Battlefield), 1);
            }
            game.replay_to("WITCH_ENCHANTER_EVIDENCE_DIR");
        }
    }
}

#[test]
fn boggart_trawler_exiles_either_graveyard_or_plays_its_land_face() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for exile in [Some(actor), Some(opponent), None] {
            let mut game = Fixture::new(
                &defs,
                &format!("boggart-trawler-{actor:?}-{exile:?}"),
                actor,
                [20; 2],
                vec![
                    object("Boggart Trawler", actor, Hand),
                    object("Swamp", actor, Battlefield),
                    object("Swamp", actor, Battlefield),
                    object("Swamp", actor, Battlefield),
                    object("Ponder", actor, Graveyard),
                    object(BOLT, opponent, Graveyard),
                ],
            );
            if let Some(player) = exile {
                game.act(staged(
                    Action::CastCreature {
                        spell: Id(1),
                        payment: [0, 0, 3, 0, 0, 0],
                    },
                    (2..=4).map(|id| use_mana(id, Mana::Black)).collect(),
                ));
                game.pair();
                let Some(Prompt::TriggerTarget(prompt)) = game.0.observe(actor).unwrap().prompt
                else {
                    panic!("expected Trawler's entry trigger");
                };
                assert_eq!(
                    prompt.targets,
                    [Target::Player(Player::One), Target::Player(Player::Two)]
                );
                game.act(Action::ChooseTriggerTarget {
                    ability: prompt.ability.object,
                    target: Some(Target::Player(player)),
                });
                game.pair();
                let view = game.view(actor);
                assert_eq!(public(&view, "Ponder", Exile), usize::from(player == actor));
                assert_eq!(public(&view, BOLT, Exile), usize::from(player == opponent));
            } else {
                game.act(Action::PlayLand { land: Id(1) });
                let Some(Prompt::Replacement(prompt)) = game.0.observe(actor).unwrap().prompt
                else {
                    panic!("expected Bog's entry payment");
                };
                game.act(Action::ConfirmReplacement {
                    effect: prompt.effects[0].id,
                    accept: false,
                });
                let view = game.view(actor);
                assert_eq!(view.state.life[actor.index()], 20);
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|o| o.card == "Boggart Bog" && o.zone == Battlefield && o.tapped)
                );
                assert!(view.stack.is_empty());
            }
            game.replay_to("BOGGART_TRAWLER_EVIDENCE_DIR");
        }
    }
}
