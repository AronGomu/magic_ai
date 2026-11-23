use super::*;

#[test]
fn rip_apart_modes_enforce_distinct_target_domains_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (mode, target, removed) in [
            (0, Id(4), "Grizzly Bears"),
            (1, Id(5), "Torpor Orb"),
            (1, Id(6), "Blood Moon"),
        ] {
            let mut game = Fixture::new(
                &defs,
                &format!("rip-apart-{actor:?}-{}", target.0),
                actor,
                [20; 2],
                vec![
                    object("Rip Apart", actor, Hand),
                    object("Plains", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Grizzly Bears", opponent, Battlefield),
                    object("Torpor Orb", opponent, Battlefield),
                    object("Blood Moon", opponent, Battlefield),
                ],
            );
            let announce = |mode, target| {
                staged(
                    Action::CastMode {
                        spell: Id(1),
                        mode,
                        target,
                        payment: [1, 0, 0, 1, 0, 0],
                    },
                    vec![use_mana(2, Mana::White), use_mana(3, Mana::Red)],
                )
            };
            game.reject(
                actor,
                game.0.revision,
                announce(1 - mode, Target::Object(target)),
            );
            game.reject(
                actor,
                game.0.revision,
                announce(mode, Target::Player(opponent)),
            );
            game.act(announce(mode, Target::Object(target)));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, "Rip Apart", Graveyard), 1);
            assert_eq!(public(&view, removed, Graveyard), 1);
            for other in ["Grizzly Bears", "Torpor Orb", "Blood Moon"] {
                assert_eq!(
                    public(&view, other, Battlefield),
                    usize::from(other != removed)
                );
            }
            game.replay_to("RIP_APART_EVIDENCE_DIR");
        }
    }
}
