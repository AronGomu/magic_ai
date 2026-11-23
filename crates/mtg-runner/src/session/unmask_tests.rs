//! Unmask uses the ordinary sorcery, pitch, and reveal/discard actions.
use super::*;

#[test]
fn unmask_pays_by_pitch_or_mana_and_can_discard_a_creature() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for use_pitch in [false, true] {
            let mut session = Fixture::new(
                &defs,
                &format!("unmask-{caster:?}-pitch-{use_pitch}"),
                caster,
                [20; 2],
                vec![
                    object("Unmask", caster, Hand),
                    object("Dark Ritual", caster, Hand),
                    object("Ponder", caster, Hand),
                    object("Orcish Bowmasters", opponent, Hand),
                    object("Island", opponent, Hand),
                    object("Swamp", caster, Battlefield),
                    object("Island", caster, Battlefield),
                    object("Island", caster, Battlefield),
                    object("Island", caster, Battlefield),
                ],
            );
            assert_eq!(
                session.query_cast(caster, Id(1)).alternative,
                Some(AlternativePrompt::ExileCard {
                    life: 0,
                    candidates: vec![Id(2)]
                }),
            );
            let pitch = |card| Action::CastAlternative {
                spell: Id(1),
                target: Target::Player(opponent),
                alternative: AlternativePayment::ExileCard { card: Id(card) },
            };
            session.reject(caster, session.0.revision, pitch(1));
            session.reject(caster, session.0.revision, pitch(3));
            if use_pitch {
                session.act(pitch(2));
            } else {
                session.act(staged(
                    cast(1, Target::Player(opponent), [0, 3, 1, 0, 0, 0]),
                    vec![
                        use_mana(6, Mana::Black),
                        use_mana(7, Mana::Blue),
                        use_mana(8, Mana::Blue),
                        use_mana(9, Mana::Blue),
                    ],
                ));
            }
            assert!(session.view(caster).revealed_hand.is_empty());
            session.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::RevealHandDiscardNonland {
                actor,
                player,
                candidates,
                exclude_creatures: false,
                ..
            })) = session.0.observe(caster).unwrap().prompt
            else {
                panic!("expected Unmask's nonland discard");
            };
            assert_eq!((actor, player), (caster, opponent));
            assert_eq!(candidates, [Id(4)]);
            assert_eq!(
                session.view(caster).revealed_hand,
                session.view(opponent).revealed_hand
            );
            assert_eq!(session.view(caster).revealed_hand.len(), 2);
            let discard = |card| Action::Resolve {
                choice: ResolutionChoice::Discard { card },
            };
            session.reject(caster, session.0.revision, discard(Some(Id(5))));
            session.reject(opponent, session.0.revision, discard(Some(Id(4))));
            session.act(discard(Some(Id(4))));
            let view = session.view(caster);
            assert_eq!(view.state.life, [20; 2]);
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|card| { card.card == "Orcish Bowmasters" && card.zone == Graveyard })
            );
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .any(|card| { card.card == "Dark Ritual" && card.zone == Exile }),
                use_pitch
            );
            session.replay_to("UNMASK_EVIDENCE_DIR");
        }
    }
}

#[test]
fn generalist_pitches_for_unmask_and_targets_the_opponents_hand() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut session = Fixture::new(
            &defs,
            &format!("unmask-{caster:?}-generalist"),
            caster,
            [20; 2],
            vec![
                object("Unmask", caster, Hand),
                object("Dark Ritual", caster, Hand),
                object("Orcish Bowmasters", opponent, Hand),
                object("Island", opponent, Hand),
            ],
        );
        session.bot(&Action::CastAlternative {
            spell: Id(1),
            target: Target::Player(opponent),
            alternative: AlternativePayment::ExileCard { card: Id(2) },
        });
        session.pair();
        session.bot(&Action::Resolve {
            choice: ResolutionChoice::Discard { card: Some(Id(3)) },
        });
        assert_eq!(session.view(caster).state.life, [20; 2]);
        session.replay_to("UNMASK_EVIDENCE_DIR");
    }
}
