use super::*;

#[test]
fn ashes_to_ashes_exiles_remaining_legal_targets_and_damages_its_caster() {
    let definitions = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for respond in [false, true] {
            let mut game = Fixture::new(
                &definitions,
                &format!("ashes-to-ashes-{caster:?}-response-{respond}"),
                caster,
                [20; 2],
                vec![
                    object("Ashes to Ashes", caster, Hand),
                    object("Swamp", caster, Battlefield),
                    object("Swamp", caster, Battlefield),
                    object("Swamp", caster, Battlefield),
                    object("Grizzly Bears", caster, Battlefield),
                    object("Grizzly Bears", opponent, Battlefield),
                    object(BOLT, opponent, Hand),
                    object("Mountain", opponent, Battlefield),
                ],
            );
            let announce = |targets| {
                staged(
                    Action::CastModeWithTargets {
                        spell: Id(1),
                        mode: 0,
                        targets,
                        payment: [0, 0, 3, 0, 0, 0],
                    },
                    (2..=4).map(|id| use_mana(id, Mana::Black)).collect(),
                )
            };
            let first = Target::Object(Id(5));
            let second = Target::Object(Id(6));
            game.reject(caster, game.0.revision, announce(vec![first]));
            game.reject(caster, game.0.revision, announce(vec![first, first]));
            game.act(announce(vec![first, second]));
            if respond {
                game.pass();
                game.act(staged(cast(7, first, RED), vec![use_mana(8, Mana::Red)]));
                game.pair();
            }
            game.pair();
            let view = game.view(caster);
            assert!(view.stack.is_empty());
            assert_eq!(view.state.life[caster.index()], 15);
            assert_eq!(view.state.life[opponent.index()], 20);
            assert_eq!(
                public(&view, "Grizzly Bears", Exile),
                if respond { 1 } else { 2 }
            );
            assert_eq!(
                public(&view, "Grizzly Bears", Graveyard),
                usize::from(respond)
            );
            game.replay_to("ASHES_TO_ASHES_EVIDENCE_DIR");
        }
    }
}
