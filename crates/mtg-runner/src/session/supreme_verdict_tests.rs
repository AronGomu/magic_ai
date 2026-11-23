use super::*;

#[test]
fn supreme_verdict_survives_counterspell_and_destroys_creatures_in_both_seats() {
    let definitions = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut game = Fixture::new(
            &definitions,
            &format!("supreme-verdict-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object("Supreme Verdict", caster, Hand),
                object("Plains", caster, Battlefield),
                object("Plains", caster, Battlefield),
                object("Island", caster, Battlefield),
                object("Mountain", caster, Battlefield),
                object("Grizzly Bears", caster, Battlefield),
                object("Baleful Strix", opponent, Battlefield),
                object("Darksteel Gargoyle", opponent, Battlefield),
                object("Torpor Orb", opponent, Battlefield),
                object("Counterspell", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        game.act(staged(
            Action::CastSpell {
                spell: Id(1),
                payment: [2, 1, 0, 1, 0, 0],
            },
            vec![
                use_mana(2, Mana::White),
                use_mana(3, Mana::White),
                use_mana(4, Mana::Blue),
                use_mana(5, Mana::Red),
            ],
        ));
        let target = game.top(caster);
        assert!(game.view(caster).uncounterable_spells.contains(&target));
        game.pass();
        game.act(staged(
            cast(10, Target::Object(target), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(11, Mana::Blue), use_mana(12, Mana::Blue)],
        ));
        game.pair();
        assert_eq!(game.top(caster), target);
        game.pair();
        let view = game.view(caster);
        assert!(view.stack.is_empty());
        for name in [
            "Grizzly Bears",
            "Baleful Strix",
            "Supreme Verdict",
            "Counterspell",
        ] {
            assert_eq!(public(&view, name, Graveyard), 1);
        }
        for name in ["Darksteel Gargoyle", "Torpor Orb"] {
            assert_eq!(public(&view, name, Battlefield), 1);
        }
        game.replay_to("SUPREME_VERDICT_EVIDENCE_DIR");
    }
}
