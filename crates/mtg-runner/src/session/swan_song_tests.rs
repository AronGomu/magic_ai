//! Swan Song creates a Bird for a legal spell's controller even if the counter fails.
use super::*;

#[test]
fn swan_song_replays_ordinary_and_uncounterable_targets_in_both_seats() {
    let definitions = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for protected in [false, true] {
            let mut game = Fixture::new(
                &definitions,
                &format!("swan-song-{caster:?}-protected-{protected}"),
                opponent,
                [20; 2],
                vec![
                    object("Mountain", opponent, Battlefield),
                    object(BOLT, opponent, Hand),
                    object("Swan Song", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Forest", opponent, Battlefield),
                    object("Veil of Summer", opponent, Hand),
                    object("Mountain", opponent, Library),
                ],
            );
            let target = bolt(&mut game, opponent);
            if protected {
                game.act(staged(
                    Action::CastSpell {
                        spell: Id(6),
                        payment: [0, 0, 0, 0, 1, 0],
                    },
                    vec![use_mana(5, Mana::Green)],
                ));
                game.pair();
            }
            game.pass();
            assert_eq!(
                game.query_cast(caster, Id(3)).targets,
                [Target::Object(target)]
            );
            game.act(staged(
                cast(3, Target::Object(target), [0, 1, 0, 0, 0, 0]),
                vec![use_mana(4, Mana::Blue)],
            ));
            game.pair();
            let view = game.view(caster);
            assert_eq!(view.stack.len(), usize::from(protected));
            let bird = view
                .state
                .public_objects
                .iter()
                .find(|entry| entry.card == "Bird Token" && entry.zone == Battlefield)
                .expect("Swan Song creates a Bird");
            assert_eq!(bird.owner, opponent);
            assert_eq!(bird.controller, opponent);
            if protected {
                game.pair();
            }
            game.replay_to("SWAN_SONG_EVIDENCE_DIR");
        }
    }
}

#[test]
fn swan_song_creates_no_bird_if_its_target_leaves_the_stack() {
    let definitions = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut game = Fixture::new(
            &definitions,
            &format!("swan-song-missing-target-{caster:?}"),
            opponent,
            [20; 2],
            vec![
                object("Mountain", opponent, Battlefield),
                object(BOLT, opponent, Hand),
                object("Swan Song", caster, Hand),
                object("Island", caster, Battlefield),
                object("Counterspell", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        let target = bolt(&mut game, opponent);
        game.pass();
        game.act(staged(
            cast(3, Target::Object(target), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(4, Mana::Blue)],
        ));
        game.pass();
        game.act(staged(
            cast(5, Target::Object(target), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(6, Mana::Blue), use_mana(7, Mana::Blue)],
        ));
        game.pair();
        let view = game.view(caster);
        assert_eq!(view.stack.len(), 1);
        assert_eq!(public(&view, BOLT, Graveyard), 1);
        game.pair();
        let view = game.view(caster);
        assert!(view.stack.is_empty());
        assert_eq!(public(&view, "Swan Song", Graveyard), 1);
        assert_eq!(public(&view, "Bird Token", Battlefield), 0);
        game.replay_to("SWAN_SONG_EVIDENCE_DIR");
    }
}
