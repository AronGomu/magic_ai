//! Thought Scour mills the target and draws for the resolving controller.
use super::*;

#[test]
fn thought_scour_resolves_in_order_and_skips_draw_if_the_target_is_lost() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for (label, target, protected, drawn) in [
            ("self", caster, false, Some("Ponder")),
            ("short-opponent", opponent, false, Some("Forest")),
            ("protected", opponent, true, None),
        ] {
            let mut session = Fixture::new(
                &defs,
                &format!("thought-scour-{caster:?}-{label}"),
                caster,
                [20; 2],
                vec![
                    object("Thought Scour", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Forest", caster, Library),
                    object("Swamp", caster, Library),
                    object("Ponder", caster, Library),
                    object("Mountain", opponent, Library),
                    object("Lazotep Plating", opponent, Hand),
                    object("Island", opponent, Battlefield),
                    object("Island", opponent, Battlefield),
                ],
            );
            session.act(staged(
                cast(1, Target::Player(target), [0, 1, 0, 0, 0, 0]),
                vec![use_mana(2, Mana::Blue)],
            ));
            if protected {
                session.pass();
                session.act(staged(
                    Action::CastSpell {
                        spell: Id(7),
                        payment: [0, 2, 0, 0, 0, 0],
                    },
                    vec![use_mana(8, Mana::Blue), use_mana(9, Mana::Blue)],
                ));
                session.pair();
            }
            session.pair();
            let view = session.view(caster);
            assert!(view.stack.is_empty());
            assert_eq!(
                view.state.own_hand.first().map(|card| card.card.as_str()),
                drawn
            );
            assert_eq!(
                view.state.library_sizes[caster.index()],
                if protected {
                    3
                } else if target == caster {
                    0
                } else {
                    2
                }
            );
            assert_eq!(
                view.state.library_sizes[opponent.index()],
                usize::from(protected || target == caster)
            );
            for (name, milled) in [
                ("Forest", target == caster),
                ("Swamp", target == caster),
                ("Mountain", target == opponent && !protected),
            ] {
                assert_eq!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|card| card.card == name && card.zone == Graveyard),
                    milled
                );
            }
            session.replay_to("THOUGHT_SCOUR_EVIDENCE_DIR");
        }
    }
}
