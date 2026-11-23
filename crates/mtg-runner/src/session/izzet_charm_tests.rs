use super::*;

#[test]
fn izzet_charm_resolves_all_three_modes_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for mode in 0..3 {
            let mut game = Fixture::new(
                &defs,
                &format!("izzet-charm-{caster:?}-mode-{mode}"),
                opponent,
                [20; 2],
                vec![
                    object("Mountain", opponent, Battlefield),
                    object(BOLT, opponent, Hand),
                    object("Izzet Charm", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Grizzly Bears", opponent, Battlefield),
                    object("Island", caster, Library),
                    object("Mountain", caster, Library),
                ],
            );
            let targets = match mode {
                0 => vec![Target::Object(bolt(&mut game, opponent))],
                1 => vec![Target::Object(Id(6))],
                _ => vec![],
            };
            game.pass();
            game.act(staged(
                Action::CastModeWithTargets {
                    spell: Id(3),
                    mode,
                    targets,
                    payment: [0, 1, 0, 1, 0, 0],
                },
                vec![use_mana(4, Mana::Blue), use_mana(5, Mana::Red)],
            ));
            game.pair();
            match mode {
                0 => {
                    let Some(Prompt::Resolution(ResolutionPrompt::PayMana { actor, cost, .. })) =
                        game.0.observe(opponent).unwrap().prompt
                    else {
                        panic!("expected counterspell tax");
                    };
                    assert_eq!(actor, opponent);
                    assert_eq!(cost.generic, 2);
                    game.act(Action::Resolve {
                        choice: ResolutionChoice::PayMana { payment: None },
                    });
                    assert_eq!(public(&game.view(caster), BOLT, Graveyard), 1);
                    assert_eq!(game.view(caster).state.life[caster.index()], 20);
                }
                1 => assert_eq!(public(&game.view(caster), "Grizzly Bears", Graveyard), 1),
                _ => {
                    let Some(Prompt::Resolution(ResolutionPrompt::DiscardHand {
                        cards,
                        count,
                        ..
                    })) = game.0.observe(caster).unwrap().prompt
                    else {
                        panic!("expected discard after draw");
                    };
                    assert_eq!(count, 2);
                    assert_eq!(cards.len(), 2);
                    assert!(game.0.observe(opponent).unwrap().prompt.is_none());
                    game.act(Action::Resolve {
                        choice: ResolutionChoice::DiscardCards {
                            cards: cards.iter().map(|card| card.id).collect(),
                        },
                    });
                    assert_eq!(game.view(caster).state.library_sizes[caster.index()], 0);
                }
            }
            assert!(game.view(caster).stack.is_empty());
            game.replay_to("IZZET_CHARM_EVIDENCE_DIR");
        }
    }
}
