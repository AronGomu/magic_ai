use super::*;

#[test]
fn ruination_destroys_nonbasic_lands_under_blood_moon_in_both_seats() {
    let definitions = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut game = Fixture::new(
            &definitions,
            &format!("ruination-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object("Ruination", caster, Hand),
                object("Mountain", caster, Battlefield),
                object("Volcanic Island", caster, Battlefield),
                object("Island", caster, Battlefield),
                object("Snow-Covered Mountain", caster, Battlefield),
                object("Thundering Falls", opponent, Battlefield),
                object("Blood Moon", opponent, Battlefield),
                object("Grizzly Bears", opponent, Battlefield),
                object("Dryad Arbor", opponent, Battlefield),
            ],
        );
        game.act(staged(
            Action::CastSpell {
                spell: Id(1),
                payment: [0, 1, 0, 3, 0, 0],
            },
            vec![
                use_mana(2, Mana::Red),
                use_mana(3, Mana::Red),
                use_mana(4, Mana::Blue),
                use_mana(5, Mana::Red),
            ],
        ));
        game.pair();
        let view = game.view(caster);
        assert!(view.stack.is_empty());
        for name in [
            "Volcanic Island",
            "Thundering Falls",
            "Dryad Arbor",
            "Ruination",
        ] {
            assert_eq!(public(&view, name, Graveyard), 1, "{name}");
        }
        for name in [
            "Mountain",
            "Island",
            "Snow-Covered Mountain",
            "Blood Moon",
            "Grizzly Bears",
        ] {
            assert_eq!(public(&view, name, Battlefield), 1, "{name}");
        }
        game.replay_to("RUINATION_EVIDENCE_DIR");
    }
}
