//! Cabal Ritual reads the current controller's graveyard at resolution.
use super::*;

#[test]
fn cabal_ritual_rechecks_threshold_on_resolution_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for (label, count, response, amount) in [
            ("six", 6, None, 3),
            ("seven", 7, None, 5),
            ("bauble", 6, Some(Id(4)), 5),
            ("crypt", 7, Some(Id(5)), 3),
        ] {
            let mut objects = vec![
                object("Cabal Ritual", caster, Hand),
                object("Swamp", caster, Battlefield),
                object("Island", caster, Battlefield),
                object("Mishra's Bauble", caster, Battlefield),
                object("Tormod's Crypt", opponent, Battlefield),
            ];
            objects.extend((0..count).map(|_| object("Island", caster, Graveyard)));
            objects.extend((0..7).map(|_| object("Forest", opponent, Graveyard)));
            let mut session = Fixture::new(
                &defs,
                &format!("cabal-ritual-{caster:?}-{label}"),
                caster,
                [20; 2],
                objects,
            );
            session.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 1, 1, 0, 0, 0],
                },
                vec![use_mana(2, Mana::Black), use_mana(3, Mana::Blue)],
            ));
            assert_eq!(session.view(caster).mana[caster.index()], [0; 6]);
            if let Some(source) = response {
                if source == Id(5) {
                    session.pass();
                }
                let target = if source == Id(4) { opponent } else { caster };
                session.act(Action::ActivateArtifact { source, target });
                session.pair();
            }
            session.pair();
            for actor in [caster, opponent] {
                let view = session.view(actor);
                assert!(view.stack.is_empty());
                assert_eq!(view.mana[caster.index()], [0, 0, amount, 0, 0, 0]);
                assert_eq!(view.mana[opponent.index()], [0; 6]);
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|card| { card.card == "Cabal Ritual" && card.zone == Graveyard })
                );
            }
            session.replay_to("CABAL_RITUAL_EVIDENCE_DIR");
        }
    }
}

#[test]
fn generalist_uses_cabal_ritual_for_a_payable_threshold_follow_up() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let creature = "Five-mana creature fixture";
    defs.insert(
        creature.into(),
        Definition::Creature {
            cost: ManaCost {
                generic: 4,
                required: [0, 0, 1, 0, 0, 0],
                ..Default::default()
            },
            stats: Stats::Fixed {
                power: 4,
                toughness: 4,
            },
            additional_types: Default::default(),
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    for caster in [Player::One, Player::Two] {
        for count in [6, 7] {
            let mut objects = vec![
                object("Cabal Ritual", caster, Hand),
                object("Swamp", caster, Battlefield),
                object("Island", caster, Battlefield),
                object(creature, caster, Hand),
            ];
            objects.extend((0..count).map(|_| object("Island", caster, Graveyard)));
            let mut session = Fixture::new(
                &defs,
                &format!("cabal-ritual-{caster:?}-generalist-{count}"),
                caster,
                [20; 2],
                objects,
            );
            if count == 7 {
                session.bot(&staged(
                    Action::CastSpell {
                        spell: Id(1),
                        payment: [0, 1, 1, 0, 0, 0],
                    },
                    vec![use_mana(2, Mana::Black), use_mana(3, Mana::Blue)],
                ));
                session.pair();
                session.bot(&Action::CastCreature {
                    spell: Id(4),
                    payment: [0, 0, 5, 0, 0, 0],
                });
                session.pair();
                let view = session.view(caster);
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|card| card.card == creature && card.zone == Battlefield)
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
                        .any(|card| card.card == "Cabal Ritual")
                );
            }
            session.replay_to("CABAL_RITUAL_EVIDENCE_DIR");
        }
    }
}
