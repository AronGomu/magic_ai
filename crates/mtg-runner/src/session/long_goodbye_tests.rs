//! Printed uncounterability is shared by Ward and direct counters.
use super::*;

#[test]
fn long_goodbye_destroys_a_legal_target_through_counterspell_and_ward() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for target in [Id(4), Id(5)] {
            let mut game = Fixture::new(
                &defs,
                &format!("long-goodbye-{actor:?}-{}", target.0),
                actor,
                [20; 2],
                vec![
                    object("Long Goodbye", actor, Hand),
                    object("Swamp", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Hexing Squelcher", opponent, Battlefield),
                    object("Chandra, Chill of Compliance", opponent, Battlefield),
                    object("Hogaak, Arisen Necropolis", opponent, Battlefield),
                    object("Mishra's Bauble", opponent, Battlefield),
                    object("Counterspell", opponent, Hand),
                    object("Island", opponent, Battlefield),
                    object("Island", opponent, Battlefield),
                ],
            );
            assert_eq!(
                game.query_cast(actor, Id(1)).targets,
                [Target::Object(Id(4)), Target::Object(Id(5))]
            );
            let announce = |id| {
                staged(
                    cast(1, Target::Object(id), [0, 0, 1, 1, 0, 0]),
                    vec![use_mana(2, Mana::Black), use_mana(3, Mana::Red)],
                )
            };
            game.reject(actor, game.0.revision, announce(Id(6)));
            game.act(announce(target));
            let view = game.view(actor);
            let spell = view.stack[0].object;
            assert!(view.spell_is_uncounterable(spell));
            assert_eq!(view.stack.len(), if target == Id(4) { 2 } else { 1 });

            game.pass();
            game.act(staged(
                cast(8, Target::Object(spell), [0, 2, 0, 0, 0, 0]),
                vec![use_mana(9, Mana::Blue), use_mana(10, Mana::Blue)],
            ));
            game.pair();
            assert_eq!(game.view(actor).stack[0].object, spell);
            if target == Id(4) {
                game.pair();
                game.act(Action::Resolve {
                    choice: ResolutionChoice::PayLife { pay: false },
                });
                assert_eq!(game.view(actor).state.life[actor.index()], 20);
                assert_eq!(game.view(actor).stack[0].object, spell);
            }
            game.pair();

            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert!(!view.characteristics.contains_key(&target));
            assert!(view.characteristics.contains_key(&Id(6)));
            assert!(view.characteristics.contains_key(&Id(7)));
            game.replay_to("LONG_GOODBYE_EVIDENCE_DIR");
        }
    }
}
