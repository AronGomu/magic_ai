use super::*;

#[test]
fn abrupt_decay_rejects_lands_and_expensive_permanents_and_survives_counterspell() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("abrupt-decay-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object("Abrupt Decay", caster, Hand),
                object("Swamp", caster, Battlefield),
                object("Forest", caster, Battlefield),
                object("Blood Moon", opponent, Battlefield),
                object("Dryad Arbor", opponent, Battlefield),
                object("Hooting Mandrills", opponent, Battlefield),
                object("Counterspell", opponent, Hand),
                object("Island", opponent, Battlefield),
                object("Island", opponent, Battlefield),
            ],
        );
        assert_eq!(
            game.query_cast(caster, Id(1)).targets,
            [Target::Object(Id(4))]
        );
        let announce = |target| {
            staged(
                cast(1, Target::Object(target), [0, 0, 1, 0, 1, 0]),
                vec![use_mana(2, Mana::Black), use_mana(3, Mana::Green)],
            )
        };
        for illegal in [Id(5), Id(6)] {
            game.reject(caster, game.0.revision, announce(illegal));
        }
        game.act(announce(Id(4)));
        let target = game.top(caster);
        assert!(game.view(caster).uncounterable_spells.contains(&target));
        game.pass();
        game.act(staged(
            cast(7, Target::Object(target), [0, 2, 0, 0, 0, 0]),
            vec![use_mana(8, Mana::Blue), use_mana(9, Mana::Blue)],
        ));
        game.pair();
        assert_eq!(game.top(caster), target);
        game.pair();
        let view = game.view(caster);
        assert!(view.stack.is_empty());
        assert_eq!(public(&view, "Blood Moon", Graveyard), 1);
        assert_eq!(public(&view, "Dryad Arbor", Battlefield), 1);
        assert_eq!(public(&view, "Hooting Mandrills", Battlefield), 1);
        game.replay_to("ABRUPT_DECAY_EVIDENCE_DIR");
    }
}
