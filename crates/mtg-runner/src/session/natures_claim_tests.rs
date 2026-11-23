use super::*;

#[test]
fn natures_claim_grants_life_even_when_the_target_is_indestructible() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (target, name, survives) in [
            (Id(3), "Torpor Orb", false),
            (Id(4), "Blood Moon", false),
            (Id(5), "Darksteel Gargoyle", true),
        ] {
            let mut game = Fixture::new(
                &defs,
                &format!("natures-claim-{actor:?}-{}", target.0),
                actor,
                [20; 2],
                vec![
                    object("Nature's Claim", actor, Hand),
                    object("Forest", actor, Battlefield),
                    object("Torpor Orb", opponent, Battlefield),
                    object("Blood Moon", opponent, Battlefield),
                    object("Darksteel Gargoyle", opponent, Battlefield),
                ],
            );
            game.act(staged(
                cast(1, Target::Object(target), [0, 0, 0, 0, 1, 0]),
                vec![use_mana(2, Mana::Green)],
            ));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(view.state.life[actor.index()], 20);
            assert_eq!(view.state.life[opponent.index()], 24);
            assert_eq!(
                public(&view, name, if survives { Battlefield } else { Graveyard }),
                1
            );
            game.replay_to("NATURES_CLAIM_EVIDENCE_DIR");
        }
    }
}
