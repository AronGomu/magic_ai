use super::*;

#[test]
fn artifact_spell_taxes_stack_for_noncreatures_and_only_sphere_taxes_creatures() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for creature in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("artifact-spell-taxes-{actor:?}-creature-{creature}"),
                actor,
                [20; 2],
                vec![
                    object("Sphere of Resistance", actor, Battlefield),
                    object("Thorn of Amethyst", opponent, Battlefield),
                    object("Forest", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object(if creature { "Grizzly Bears" } else { BOLT }, actor, Hand),
                ],
            );
            let announce = |payment, abilities| {
                staged(
                    if creature {
                        Action::CastCreature {
                            spell: Id(6),
                            payment,
                        }
                    } else {
                        cast(6, Target::Player(opponent), payment)
                    },
                    abilities,
                )
            };
            game.reject(
                actor,
                game.0.revision,
                announce(
                    if creature { [0, 0, 0, 1, 1, 0] } else { RED },
                    if creature {
                        vec![use_mana(3, Mana::Green), use_mana(4, Mana::Red)]
                    } else {
                        vec![use_mana(4, Mana::Red)]
                    },
                ),
            );
            game.act(announce(
                [0, 0, 0, 2, 1, 0],
                vec![
                    use_mana(3, Mana::Green),
                    use_mana(4, Mana::Red),
                    use_mana(5, Mana::Red),
                ],
            ));
            game.pair();
            let view = game.view(actor);
            assert_eq!(
                view.state.life[opponent.index()],
                if creature { 20 } else { 17 }
            );
            assert_eq!(
                public(&view, "Grizzly Bears", Battlefield),
                usize::from(creature)
            );
            game.replay_to("ARTIFACT_SPELL_TAXES_EVIDENCE_DIR");
        }
    }
}

#[test]
fn defense_grid_taxes_only_the_nonactive_player_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for off_turn in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("defense-grid-{actor:?}-off-turn-{off_turn}"),
                if off_turn { opponent } else { actor },
                [20; 2],
                vec![
                    object("Defense Grid", actor, Battlefield),
                    object(BOLT, actor, Hand),
                    object("Mountain", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                ],
            );
            if off_turn {
                game.pass();
            }
            let amount = if off_turn { 4 } else { 1 };
            assert_eq!(game.query_cast(actor, Id(2)).cost.generic, amount - 1);
            let announce = |amount| {
                staged(
                    cast(2, Target::Player(opponent), [0, 0, 0, amount, 0, 0]),
                    (3..3 + u64::from(amount))
                        .map(|id| use_mana(id, Mana::Red))
                        .collect(),
                )
            };
            if off_turn {
                game.reject(actor, game.0.revision, announce(1));
            }
            game.act(announce(amount));
            game.pair();
            assert_eq!(game.view(actor).state.life[opponent.index()], 17);
            game.replay_to("DEFENSE_GRID_EVIDENCE_DIR");
        }
    }
}
