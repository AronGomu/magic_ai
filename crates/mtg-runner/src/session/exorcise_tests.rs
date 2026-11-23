use super::*;

#[test]
fn exorcise_checks_each_target_domain_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (target, name) in [
            (Id(4), "Darksteel Gargoyle"),
            (Id(5), "Blood Moon"),
            (Id(6), "Hogaak, Arisen Necropolis"),
        ] {
            let mut game = Fixture::new(
                &defs,
                &format!("exorcise-{actor:?}-{}", target.0),
                actor,
                [20; 2],
                vec![
                    object("Exorcise", actor, Hand),
                    object("Plains", actor, Battlefield),
                    object("Plains", actor, Battlefield),
                    object("Darksteel Gargoyle", opponent, Battlefield),
                    object("Blood Moon", opponent, Battlefield),
                    object("Hogaak, Arisen Necropolis", opponent, Battlefield),
                    object("Grizzly Bears", opponent, Battlefield),
                ],
            );
            assert_eq!(
                game.query_cast(actor, Id(1)).targets,
                [Id(4), Id(5), Id(6)].map(Target::Object),
            );
            let announce = |id| {
                staged(
                    cast(1, Target::Object(id), [2, 0, 0, 0, 0, 0]),
                    vec![use_mana(2, Mana::White), use_mana(3, Mana::White)],
                )
            };
            game.reject(actor, game.0.revision, announce(Id(7)));
            game.act(announce(target));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, name, Exile), 1);
            assert_eq!(public(&view, "Exorcise", Graveyard), 1);
            game.replay_to("EXORCISE_EVIDENCE_DIR");
        }
    }
}
