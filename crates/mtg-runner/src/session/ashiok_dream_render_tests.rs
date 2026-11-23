//! Printed Ashiok through ordinary cast, loyalty and search decisions.
use super::*;
use mtg_core::CounterKind;

const ASHIOK: &str = "Ashiok, Dream Render";

#[test]
fn ashiok_pays_hybrid_and_mills_before_exiling_only_the_opponents_graveyard() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for target in [caster, opponent] {
            let mut session = Fixture::new(
                &defs,
                &format!("ashiok-{caster:?}-mill-{target:?}"),
                caster,
                [20; 2],
                vec![
                    object(ASHIOK, caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Swamp", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Ponder", caster, Graveyard),
                    object("Brainstorm", opponent, Graveyard),
                    object("Forest", target, Library),
                    object("Wasteland", target, Library),
                ],
            );
            session.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 1, 1, 1, 0, 0],
                },
                vec![
                    use_mana(2, Mana::Blue),
                    use_mana(3, Mana::Black),
                    use_mana(4, Mana::Red),
                ],
            ));
            session.pair();
            let walker = session
                .view(caster)
                .state
                .public_objects
                .into_iter()
                .find(|card| card.card == ASHIOK && card.zone == Battlefield)
                .unwrap();
            assert_eq!(walker.counters.get(&CounterKind::Loyalty), Some(&5));
            let loyalty = Action::ActivateLoyalty {
                source: walker.id,
                ability: 0,
                target: Some(Target::Player(target)),
            };
            if target == opponent {
                session.bot(&loyalty);
            } else {
                session.act(loyalty.clone());
            }
            session.pair();
            session.reject(caster, session.0.revision, loyalty);
            let view = session.view(caster);
            assert!(view.stack.is_empty());
            assert_eq!(view.state.library_sizes[target.index()], 0);
            for (name, zone) in [
                ("Ponder", Graveyard),
                ("Brainstorm", Exile),
                ("Forest", if target == caster { Graveyard } else { Exile }),
                (
                    "Wasteland",
                    if target == caster { Graveyard } else { Exile },
                ),
            ] {
                assert!(
                    view.state
                        .public_objects
                        .iter()
                        .any(|card| card.card == name && card.zone == zone)
                );
            }
            let walker = view
                .state
                .public_objects
                .iter()
                .find(|card| card.id == walker.id)
                .unwrap();
            assert_eq!(walker.counters.get(&CounterKind::Loyalty), Some(&4));
            session.replay_to("ASHIOK_EVIDENCE_DIR");
        }
    }
}

#[test]
fn ashiok_blocks_opposing_fetch_but_allows_a_search_caused_by_its_controller() {
    let defs = mtg_cards::turn_scenario_definitions();
    for controller in [Player::One, Player::Two] {
        let opponent = controller.opponent();
        let mut fetch = Fixture::new(
            &defs,
            &format!("ashiok-{controller:?}-fetch"),
            opponent,
            [20; 2],
            vec![
                object(ASHIOK, controller, Battlefield),
                object("Flooded Strand", opponent, Battlefield),
                object("Island", opponent, Library),
            ],
        );
        fetch.act(Action::ActivateFetch { source: Id(2) });
        fetch.pair();
        let view = fetch.view(opponent);
        assert!(view.stack.is_empty());
        assert_eq!(view.state.life[opponent.index()], 19);
        assert_eq!(view.state.library_sizes[opponent.index()], 1);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|card| card.card == "Flooded Strand" && card.zone == Graveyard)
        );
        fetch.replay_to("ASHIOK_EVIDENCE_DIR");

        let mut channel = Fixture::new(
            &defs,
            &format!("ashiok-{controller:?}-boseiju"),
            controller,
            [20; 2],
            vec![
                object(ASHIOK, controller, Battlefield),
                object("Boseiju, Who Endures", controller, Hand),
                object("Forest", controller, Battlefield),
                object("Forest", controller, Battlefield),
                object("Volcanic Island", opponent, Battlefield),
                object("Island", opponent, Library),
            ],
        );
        channel.act(staged(
            Action::ActivateChannel {
                source: Id(2),
                target: Some(Target::Object(Id(5))),
                payment: [0, 0, 0, 0, 2, 0],
            },
            vec![use_mana(3, Mana::Green), use_mana(4, Mana::Green)],
        ));
        channel.pair();
        assert!(matches!(channel.0.observe(opponent).unwrap().prompt,
            Some(Prompt::Resolution(ResolutionPrompt::MaySearchLand { actor })) if actor == opponent));
        channel.act(Action::Resolve {
            choice: ResolutionChoice::MaySearchLand { search: true },
        });
        channel.act(Action::Resolve {
            choice: ResolutionChoice::SearchLand { card: Some(Id(6)) },
        });
        let view = channel.view(opponent);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|card| card.card == "Island"
                    && card.owner == opponent
                    && card.zone == Battlefield)
        );
        channel.replay_to("ASHIOK_EVIDENCE_DIR");
    }
}

#[test]
fn generalist_funds_ashiok_with_three_untapped_lands() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let mut objects = vec![
            object(ASHIOK, caster, Hand),
            object("Swamp", caster, Battlefield),
            object("Underground Sea", caster, Battlefield),
            object("Island", caster, Battlefield),
        ];
        for owner in [caster, caster.opponent()] {
            objects.extend((0..56).map(|_| object("Island", owner, Library)));
        }
        let mut session = Fixture::new(
            &defs,
            &format!("ashiok-{caster:?}-generalist-funding"),
            caster,
            [20; 2],
            objects,
        );
        session.0.controls[caster.index()] = Control::Bot;
        session.0.advance().unwrap();
        let view = session.view(caster);
        assert_eq!(
            view.stack.len(),
            1,
            "expected an Ashiok cast for {caster:?}"
        );
        assert_eq!(view.stack[0].controller, caster);
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|card| card.card == ASHIOK && card.zone == Stack)
        );
    }
}
