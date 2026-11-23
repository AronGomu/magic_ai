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
