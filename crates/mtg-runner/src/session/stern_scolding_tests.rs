//! Stern Scolding uses a creature spell's current power or toughness.
use super::*;

#[test]
fn stern_scolding_checks_either_stat_and_replays_both_seats() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, power, toughness) in [("power", 2, 4), ("toughness", 4, 2), ("neither", 3, 3)] {
        defs.insert(
            name.into(),
            Definition::Creature {
                cost: ManaCost::default(),
                stats: Stats::Fixed { power, toughness },
                additional_types: Default::default(),
                keywords: Default::default(),
                abilities: Default::default(),
            },
        );
    }
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for (name, legal) in [("power", true), ("toughness", true), ("neither", false)] {
            let mut session = Fixture::new(
                &defs,
                &format!("stern-scolding-{caster:?}-{name}"),
                opponent,
                [20; 2],
                vec![
                    object(name, opponent, Hand),
                    object("Stern Scolding", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Orcish Bowmasters", opponent, Battlefield),
                ],
            );
            session.act(Action::CastCreature {
                spell: Id(1),
                payment: [0; 6],
            });
            let target = session.top(caster);
            session.pass();
            let scold = |id| {
                staged(
                    cast(2, Target::Object(id), [0, 1, 0, 0, 0, 0]),
                    vec![use_mana(3, Mana::Blue)],
                )
            };
            let revision = session.0.revision;
            session.reject(caster, revision, scold(Id(4)));
            if legal {
                assert_eq!(
                    session.query_cast(caster, Id(2)).targets,
                    [Target::Object(target)]
                );
                if name == "toughness" {
                    session.bot(&scold(target));
                } else {
                    session.act(scold(target));
                }
                session.pair();
            } else {
                session.reject(caster, revision, scold(target));
                session.pass();
            }
            let view = session.view(caster);
            assert!(view.stack.is_empty());
            assert!(view.state.public_objects.iter().any(|card| {
                card.card == name && card.zone == if legal { Graveyard } else { Battlefield }
            }));
            session.replay_to("STERN_SCOLDING_EVIDENCE_DIR");
        }
    }
}

#[test]
fn stern_scolding_rechecks_a_creature_spell_after_graveyard_growth() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    let creature = "Graveyard stats fixture";
    defs.insert(
        creature.into(),
        Definition::Creature {
            cost: ManaCost::default(),
            stats: Stats::GraveyardCardTypes {
                power_offset: 0,
                toughness_offset: 0,
                controller_only: true,
            },
            additional_types: Default::default(),
            keywords: Default::default(),
            abilities: Default::default(),
        },
    );
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut session = Fixture::new(
            &defs,
            &format!("stern-scolding-{caster:?}-graveyard-growth"),
            opponent,
            [20; 2],
            vec![
                object(creature, opponent, Hand),
                object("Stern Scolding", caster, Hand),
                object("Island", caster, Battlefield),
                object("Mishra's Bauble", opponent, Battlefield),
                object("Island", opponent, Graveyard),
                object("Ponder", opponent, Graveyard),
            ],
        );
        session.act(Action::CastCreature {
            spell: Id(1),
            payment: [0; 6],
        });
        let target = session.top(caster);
        session.pass();
        assert_eq!(
            session.query_cast(caster, Id(2)).targets,
            [Target::Object(target)]
        );
        session.act(staged(
            cast(2, Target::Object(target), [0, 1, 0, 0, 0, 0]),
            vec![use_mana(3, Mana::Blue)],
        ));
        session.pass();
        session.act(Action::ActivateArtifact {
            source: Id(4),
            target: caster,
        });
        for _ in 0..3 {
            session.pair();
        }
        let view = session.view(caster);
        assert!(view.stack.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|card| card.card == creature && card.zone == Battlefield)
        );
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|card| card.card == "Stern Scolding" && card.zone == Graveyard)
        );
        session.replay_to("STERN_SCOLDING_EVIDENCE_DIR");
    }
}
