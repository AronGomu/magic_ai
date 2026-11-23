//! Spell Snare reads announced stack mana value, including X.
use super::*;

#[test]
fn spell_snare_checks_announced_x_and_replays_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for x in [1, 2, 3] {
            let mut session = Fixture::new(
                &defs,
                &format!("spell-snare-{caster:?}-x{x}"),
                opponent,
                [20; 2],
                vec![
                    object("Engineered Explosives", opponent, Hand),
                    object("Spell Snare", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Forest", opponent, Battlefield),
                    object("Forest", opponent, Battlefield),
                    object("Forest", opponent, Battlefield),
                ],
            );
            session.act(staged(
                Action::CastSpellWithX {
                    spell: Id(1),
                    x,
                    payment: [0, 0, 0, 0, x, 0],
                },
                (0..x)
                    .map(|index| use_mana(4 + u64::from(index), Mana::Green))
                    .collect(),
            ));
            let target = session.top(caster);
            assert_eq!(session.view(caster).mana_values[&target], u32::from(x));
            session.pass();
            let answer = staged(
                cast(2, Target::Object(target), [0, 1, 0, 0, 0, 0]),
                vec![use_mana(3, Mana::Blue)],
            );
            if x == 2 {
                assert_eq!(
                    session.query_cast(caster, Id(2)).targets,
                    [Target::Object(target)]
                );
                session.bot(&answer);
                session.pair();
            } else {
                session.reject(caster, session.0.revision, answer);
                session.bot(&Action::Pass);
            }
            let view = session.view(caster);
            assert!(view.stack.is_empty());
            assert!(view.state.public_objects.iter().any(|card| {
                card.card == "Engineered Explosives"
                    && card.zone == if x == 2 { Graveyard } else { Battlefield }
            }));
            session.replay_to("SPELL_SNARE_EVIDENCE_DIR");
        }
    }
}

#[test]
fn minor_misstep_checks_announced_x_and_replays_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for x in [0, 1, 2] {
            let mut session = Fixture::new(
                &defs,
                &format!("minor-misstep-{caster:?}-x{x}"),
                opponent,
                [20; 2],
                vec![
                    object("Engineered Explosives", opponent, Hand),
                    object("Minor Misstep", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Forest", opponent, Battlefield),
                    object("Forest", opponent, Battlefield),
                    object("Forest", opponent, Battlefield),
                ],
            );
            let announce = Action::CastSpellWithX {
                spell: Id(1),
                x,
                payment: [0, 0, 0, 0, x, 0],
            };
            session.act(if x == 0 {
                announce
            } else {
                staged(
                    announce,
                    (0..x)
                        .map(|index| use_mana(4 + u64::from(index), Mana::Green))
                        .collect(),
                )
            });
            let target = session.top(caster);
            assert_eq!(session.view(caster).mana_values[&target], u32::from(x));
            session.pass();
            let answer = staged(
                cast(2, Target::Object(target), [0, 1, 0, 0, 0, 0]),
                vec![use_mana(3, Mana::Blue)],
            );
            if x <= 1 {
                assert_eq!(
                    session.query_cast(caster, Id(2)).targets,
                    [Target::Object(target)]
                );
                session.bot(&answer);
                session.pair();
            } else {
                session.reject(caster, session.0.revision, answer);
                session.bot(&Action::Pass);
            }
            let view = session.view(caster);
            assert!(view.stack.is_empty());
            assert!(view.state.public_objects.iter().any(|card| {
                card.card == "Engineered Explosives"
                    && card.zone == if x <= 1 { Graveyard } else { Battlefield }
            }));
            session.replay_to("MINOR_MISSTEP_EVIDENCE_DIR");
        }
    }
}
