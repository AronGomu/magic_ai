//! Dark Ritual resolves as an instant and adds unrestricted mana.
use super::*;

#[test]
fn dark_ritual_uses_the_stack_and_funds_creatures_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for countered in [false, true] {
            let mut session = Fixture::new(
                &defs,
                &format!("dark-ritual-{caster:?}-countered-{countered}"),
                caster,
                [20; 2],
                vec![
                    object("Dark Ritual", caster, Hand),
                    object("Swamp", caster, Battlefield),
                    object("Nethergoyf", caster, Hand),
                    object("Counterspell", opponent, Hand),
                    object("Island", opponent, Battlefield),
                    object("Island", opponent, Battlefield),
                ],
            );
            session.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 0, 1, 0, 0, 0],
                },
                vec![use_mana(2, Mana::Black)],
            ));
            let ritual = session.top(caster);
            assert_eq!(session.view(caster).mana[caster.index()], [0; 6]);
            if countered {
                session.pass();
                session.act(staged(
                    cast(4, Target::Object(ritual), [0, 2, 0, 0, 0, 0]),
                    vec![use_mana(5, Mana::Blue), use_mana(6, Mana::Blue)],
                ));
            }
            session.pair();
            let view = session.view(caster);
            assert!(view.stack.is_empty());
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|card| card.card == "Dark Ritual" && card.zone == Graveyard)
            );
            assert_eq!(
                view.mana[caster.index()],
                [0, 0, if countered { 0 } else { 3 }, 0, 0, 0]
            );
            if !countered {
                session.act(Action::CastCreature {
                    spell: Id(3),
                    payment: [0, 0, 1, 0, 0, 0],
                });
                assert_eq!(
                    session.view(caster).mana[caster.index()],
                    [0, 0, 2, 0, 0, 0]
                );
                session.pair();
                session.pair();
                assert_eq!(session.view(caster).mana[caster.index()], [0; 6]);
            }
            session.replay_to("DARK_RITUAL_EVIDENCE_DIR");
        }
    }
}

#[test]
fn generalist_uses_dark_ritual_for_a_payable_follow_up_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        for follow_up in [false, true] {
            let mut objects = vec![
                object("Dark Ritual", caster, Hand),
                object("Swamp", caster, Battlefield),
            ];
            if follow_up {
                objects.push(object("Barrowgoyf", caster, Hand));
            }
            let mut session = Fixture::new(
                &defs,
                &format!("dark-ritual-{caster:?}-generalist-{follow_up}"),
                caster,
                [20; 2],
                objects,
            );
            if follow_up {
                session.bot(&staged(
                    Action::CastSpell {
                        spell: Id(1),
                        payment: [0, 0, 1, 0, 0, 0],
                    },
                    vec![use_mana(2, Mana::Black)],
                ));
                session.pair();
                session.bot(&Action::CastCreature {
                    spell: Id(3),
                    payment: [0, 0, 3, 0, 0, 0],
                });
                session.pair();
                let view = session.view(caster);
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|card| card.card == "Barrowgoyf" && card.zone == Battlefield)
                );
                assert_eq!(view.mana[caster.index()], [0; 6]);
            } else {
                session.bot(&Action::Pass);
                assert!(
                    session
                        .view(caster)
                        .state
                        .own_hand
                        .iter()
                        .any(|card| card.card == "Dark Ritual")
                );
            }
            session.replay_to("DARK_RITUAL_EVIDENCE_DIR");
        }
    }
}
