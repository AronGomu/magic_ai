//! A tapped land and its independent graveyard-exile entry trigger.
use super::*;

const BOG: &str = "Bojuka Bog";

#[test]
fn bog_targets_either_graveyard_and_exiles_after_source_removal() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for target in [actor, opponent] {
            let mut game = Fixture::new(
                &defs,
                &format!("bojuka-bog-{actor:?}-{target:?}"),
                actor,
                [20; 2],
                vec![
                    object(BOG, actor, Hand),
                    object("Wasteland", opponent, Battlefield),
                    object("Ponder", actor, Graveyard),
                    object("Delver of Secrets", actor, Graveyard),
                    object("Lightning Bolt", opponent, Graveyard),
                    object("Baleful Strix", opponent, Graveyard),
                    object("Forest", actor, Library),
                    object("Forest", opponent, Library),
                ],
            );
            game.act(Action::PlayLand { land: Id(1) });
            let view = game.view(actor);
            let land = view
                .state
                .public_objects
                .iter()
                .find(|object| object.card == BOG && object.zone == Battlefield)
                .unwrap();
            assert!(land.tapped);
            assert_ne!(land.id, Id(1));
            let bog = land.id;
            let Some(Prompt::TriggerTarget(prompt)) = game.0.observe(actor).unwrap().prompt else {
                panic!("expected Bog's targeted entry trigger");
            };
            assert_eq!(
                prompt.targets,
                [Target::Player(Player::One), Target::Player(Player::Two)]
            );
            game.act(Action::ChooseTriggerTarget {
                ability: prompt.ability.object,
                target: Some(Target::Player(target)),
            });
            game.reject(
                actor,
                game.0.revision,
                Action::TapLand {
                    source: bog,
                    mana: Mana::Black,
                },
            );
            game.pass();
            game.act(Action::ActivateLand {
                source: Id(2),
                target: Target::Object(bog),
            });
            game.pair();
            assert!(!game.view(actor).characteristics.contains_key(&bog));
            game.pair();
            let view = game.view(actor);
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|object| object.owner == target && object.zone == Exile)
                    .count(),
                3
            );
            let bog_zone = if target == actor { Exile } else { Graveyard };
            assert!(view.state.public_objects.iter().any(|object| {
                object.card == BOG && object.zone == bog_zone && object.id != bog
            }));
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|object| object.owner == target.opponent()
                        && object.zone == Graveyard
                        && object.card != BOG
                        && object.card != "Wasteland")
                    .count(),
                2
            );
            game.replay_to("BOJUKA_BOG_EVIDENCE_DIR");
        }
    }
}
