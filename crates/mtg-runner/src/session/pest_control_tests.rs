use super::*;

#[test]
fn pest_control_sweeps_low_mana_value_nonlands_or_cycles_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for cycle in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("pest-control-{actor:?}-cycle-{cycle}"),
                actor,
                [20; 2],
                vec![
                    object("Pest Control", actor, Hand),
                    object("Plains", actor, Battlefield),
                    object("Swamp", actor, Battlefield),
                    object("Mishra's Bauble", actor, Battlefield),
                    object("Soul-Guide Lantern", opponent, Battlefield),
                    object("Torpor Orb", opponent, Battlefield),
                    object("Dryad Arbor", opponent, Battlefield),
                    object("Island", actor, Library),
                ],
            );
            let action = if cycle {
                Action::ActivateChannel {
                    source: Id(1),
                    target: None,
                    payment: [1, 0, 1, 0, 0, 0],
                }
            } else {
                Action::CastSpell {
                    spell: Id(1),
                    payment: [1, 0, 1, 0, 0, 0],
                }
            };
            game.act(staged(
                action,
                vec![use_mana(2, Mana::White), use_mana(3, Mana::Black)],
            ));
            let view = game.view(actor);
            assert_eq!(view.stack[0].kind.is_ability(), cycle);
            assert_eq!(public(&view, "Pest Control", Graveyard), usize::from(cycle));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, "Pest Control", Graveyard), 1);
            assert_eq!(view.state.library_sizes[actor.index()], usize::from(!cycle));
            for name in ["Mishra's Bauble", "Soul-Guide Lantern"] {
                assert_eq!(
                    public(&view, name, if cycle { Battlefield } else { Graveyard }),
                    1
                );
            }
            for name in ["Torpor Orb", "Dryad Arbor"] {
                assert_eq!(public(&view, name, Battlefield), 1);
            }
            game.replay_to("PEST_CONTROL_EVIDENCE_DIR");
        }
    }
}
