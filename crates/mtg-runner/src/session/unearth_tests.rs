use super::*;

#[test]
fn unearth_reanimates_or_cycles_and_respects_cage_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (cycle, cage) in [(false, false), (false, true), (true, false)] {
            let mut objects = vec![
                object("Unearth", actor, Hand),
                object("Swamp", actor, Battlefield),
                object("Swamp", actor, Battlefield),
                object("Baleful Strix", actor, Graveyard),
                object("Hogaak, Arisen Necropolis", actor, Graveyard),
                object("Grizzly Bears", opponent, Graveyard),
                object("Island", actor, Library),
            ];
            if cage {
                objects.push(object("Grafdigger's Cage", opponent, Battlefield));
            }
            let mut game = Fixture::new(
                &defs,
                &format!("unearth-{actor:?}-cycle-{cycle}-cage-{cage}"),
                actor,
                [20; 2],
                objects,
            );
            if cycle {
                game.act(staged(
                    Action::ActivateChannel {
                        source: Id(1),
                        target: None,
                        payment: [0, 0, 2, 0, 0, 0],
                    },
                    vec![use_mana(2, Mana::Black), use_mana(3, Mana::Black)],
                ));
            } else {
                assert_eq!(
                    game.query_cast(actor, Id(1)).targets,
                    [Target::Object(Id(4))]
                );
                game.act(staged(
                    cast(1, Target::Object(Id(4)), [0, 0, 1, 0, 0, 0]),
                    vec![use_mana(2, Mana::Black)],
                ));
            }
            game.pair();
            if !cycle && !cage {
                assert!(game.view(actor).stack[0].kind.is_ability());
                game.pair();
            }
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, "Unearth", Graveyard), 1);
            assert_eq!(
                public(
                    &view,
                    "Baleful Strix",
                    if cycle || cage {
                        Graveyard
                    } else {
                        Battlefield
                    }
                ),
                1
            );
            assert_eq!(view.state.library_sizes[actor.index()], usize::from(cage));
            game.replay_to("UNEARTH_EVIDENCE_DIR");
        }
    }
}

#[test]
fn reanimate_uses_graveyard_mana_value_and_caster_control() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for cage in [false, true] {
            let mut objects = vec![
                object("Reanimate", actor, Hand),
                object("Swamp", actor, Battlefield),
                object("Baleful Strix", opponent, Graveyard),
                object("Island", actor, Library),
            ];
            if cage {
                objects.push(object("Grafdigger's Cage", opponent, Battlefield));
            }
            let mut game = Fixture::new(
                &defs,
                &format!("reanimate-{actor:?}-cage-{cage}"),
                actor,
                [20; 2],
                objects,
            );
            assert_eq!(
                game.query_cast(actor, Id(1)).targets,
                [Target::Object(Id(3))]
            );
            game.act(staged(
                cast(1, Target::Object(Id(3)), [0, 0, 1, 0, 0, 0]),
                vec![use_mana(2, Mana::Black)],
            ));
            game.pair();
            let view = game.view(actor);
            assert_eq!(view.state.life[actor.index()], 18);
            assert_eq!(view.state.life[opponent.index()], 20);
            let strix = view
                .state
                .public_objects
                .iter()
                .find(|entry| entry.card == "Baleful Strix")
                .unwrap();
            assert_eq!(strix.owner, opponent);
            if cage {
                assert_eq!(strix.zone, Graveyard);
                assert!(view.stack.is_empty());
            } else {
                assert_eq!(strix.zone, Battlefield);
                assert_eq!(strix.controller, actor);
                assert_ne!(strix.id, Id(3));
                assert_eq!(view.stack[0].controller, actor);
                game.pair();
            }
            assert_eq!(
                game.view(actor).state.library_sizes[actor.index()],
                usize::from(cage)
            );
            game.replay_to("REANIMATE_EVIDENCE_DIR");
        }
    }
}

#[test]
fn reanimate_does_not_charge_life_when_its_target_is_exiled_in_response() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("reanimate-crypt-response-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object("Reanimate", caster, Hand),
                object("Swamp", caster, Battlefield),
                object("Baleful Strix", opponent, Graveyard),
                object("Tormod's Crypt", opponent, Battlefield),
                object("Island", caster, Library),
            ],
        );
        game.act(staged(
            cast(1, Target::Object(Id(3)), [0, 0, 1, 0, 0, 0]),
            vec![use_mana(2, Mana::Black)],
        ));
        game.pass();
        game.act(Action::ActivateArtifact {
            source: Id(4),
            target: opponent,
        });
        game.pair();
        let view = game.view(caster);
        assert_eq!(view.stack.len(), 1);
        assert_eq!(public(&view, "Baleful Strix", Exile), 1);
        game.pair();
        let view = game.view(caster);
        assert!(view.stack.is_empty());
        assert_eq!(public(&view, "Reanimate", Graveyard), 1);
        assert_eq!(public(&view, "Baleful Strix", Exile), 1);
        assert_eq!(view.state.life, [20; 2]);
        assert_eq!(view.state.library_sizes[caster.index()], 1);
        game.replay_to("REANIMATE_EVIDENCE_DIR");
    }
}
