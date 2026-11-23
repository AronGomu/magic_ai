use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{Action, AlternativePayment, AlternativePrompt, Game, Mana, Setup, SetupObject, Target},
};

#[test]
fn fireblast_pays_mana_or_sacrifices_two_distinct_mountains() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        for sacrifice in [false, true] {
            let opponent = caster.opponent();
            let setup = Setup {
                active: caster,
                life: [20, 20],
                objects: [
                    ("Fireblast", caster, Zone::Hand),
                    ("Volcanic Island", caster, Zone::Battlefield),
                    ("Mountain", caster, Zone::Battlefield),
                    ("Island", caster, Zone::Battlefield),
                    ("Mountain", opponent, Zone::Battlefield),
                    ("Mountain", caster, Zone::Battlefield),
                    ("Mountain", caster, Zone::Battlefield),
                    ("Mountain", caster, Zone::Battlefield),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            let mut game = Game::with_turns(&defs, &setup).unwrap();
            let target = Target::Player(opponent);
            let alternative = |lands| Action::CastAlternative {
                spell: Id(1),
                target,
                alternative: AlternativePayment::SacrificeLands { lands },
            };
            if sacrifice {
                game.act(
                    caster,
                    &Action::TapLand {
                        source: Id(2),
                        mana: Mana::Blue,
                    },
                )
                .unwrap();
                let prompt = game.cast_prompt(caster, Id(1)).unwrap();
                assert!(
                    matches!(prompt.alternative, Some(AlternativePrompt::SacrificeLands { count: 2, candidates, .. })
                    if candidates == [Id(2), Id(3), Id(6), Id(7), Id(8)])
                );
                let before = game.observe(caster);
                for invalid in [
                    vec![Id(2)],
                    vec![Id(2), Id(2)],
                    vec![Id(2), Id(4)],
                    vec![Id(2), Id(5)],
                ] {
                    assert!(game.act(caster, &alternative(invalid)).is_err());
                    assert_eq!(game.observe(caster), before);
                }
                game.act(caster, &alternative(vec![Id(2), Id(3)])).unwrap();
            } else {
                for source in [Id(2), Id(3), Id(4), Id(6), Id(7), Id(8)] {
                    game.act(
                        caster,
                        &Action::TapLand {
                            source,
                            mana: if source == Id(4) {
                                Mana::Blue
                            } else {
                                Mana::Red
                            },
                        },
                    )
                    .unwrap();
                }
                game.act(
                    caster,
                    &Action::Cast {
                        spell: Id(1),
                        target,
                        payment: [0, 1, 0, 5, 0, 0],
                    },
                )
                .unwrap();
            }
            let view = game.observe(caster);
            assert_eq!(view.stack.len(), 1);
            assert_eq!(view.state.life[opponent.index()], 20);
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.zone == Zone::Graveyard)
                    .count(),
                if sacrifice { 2 } else { 0 }
            );
            game.act(caster, &Action::Pass).unwrap();
            game.act(opponent, &Action::Pass).unwrap();
            assert_eq!(game.observe(caster).state.life[opponent.index()], 16);
        }
    }
}
