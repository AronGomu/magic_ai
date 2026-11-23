use super::*;

#[test]
fn rip_apart_modes_enforce_distinct_target_domains_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for (mode, target, removed) in [
            (0, Id(4), "Grizzly Bears"),
            (1, Id(5), "Torpor Orb"),
            (1, Id(6), "Blood Moon"),
        ] {
            let mut game = Fixture::new(
                &defs,
                &format!("rip-apart-{actor:?}-{}", target.0),
                actor,
                [20; 2],
                vec![
                    object("Rip Apart", actor, Hand),
                    object("Plains", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Grizzly Bears", opponent, Battlefield),
                    object("Torpor Orb", opponent, Battlefield),
                    object("Blood Moon", opponent, Battlefield),
                ],
            );
            let announce = |mode, target| {
                staged(
                    Action::CastMode {
                        spell: Id(1),
                        mode,
                        target,
                        payment: [1, 0, 0, 1, 0, 0],
                    },
                    vec![use_mana(2, Mana::White), use_mana(3, Mana::Red)],
                )
            };
            game.reject(
                actor,
                game.0.revision,
                announce(1 - mode, Target::Object(target)),
            );
            game.reject(
                actor,
                game.0.revision,
                announce(mode, Target::Player(opponent)),
            );
            game.act(announce(mode, Target::Object(target)));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(public(&view, "Rip Apart", Graveyard), 1);
            assert_eq!(public(&view, removed, Graveyard), 1);
            for other in ["Grizzly Bears", "Torpor Orb", "Blood Moon"] {
                assert_eq!(
                    public(&view, other, Battlefield),
                    usize::from(other != removed)
                );
            }
            game.replay_to("RIP_APART_EVIDENCE_DIR");
        }
    }
}

#[test]
fn rip_apart_damage_removes_three_loyalty_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let mut game = Fixture::new(
            &defs,
            &format!("rip-apart-planeswalker-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object("Rip Apart", actor, Hand),
                object("Plains", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Ashiok, Dream Render", actor.opponent(), Battlefield),
            ],
        );
        let walker = Id(4);
        let loyalty = |view: &View| {
            view.state
                .public_objects
                .iter()
                .find(|entry| entry.id == walker && entry.zone == Battlefield)
                .unwrap()
                .counters[&mtg_core::CounterKind::Loyalty]
        };
        assert_eq!(loyalty(&game.view(actor)), 5);
        game.act(staged(
            Action::CastMode {
                spell: Id(1),
                mode: 0,
                target: Target::Object(walker),
                payment: [1, 0, 0, 1, 0, 0],
            },
            vec![use_mana(2, Mana::White), use_mana(3, Mana::Red)],
        ));
        game.pair();
        let view = game.view(actor);
        assert!(view.stack.is_empty());
        assert_eq!(loyalty(&view), 2);
        assert_eq!(view.state.life, [20; 2]);
        game.replay_to("RIP_APART_EVIDENCE_DIR");
    }
}

#[test]
fn sear_deals_four_to_creatures_or_planeswalkers_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for target in [Id(4), Id(5)] {
            let mut game = Fixture::new(
                &defs,
                &format!("sear-{actor:?}-{}", target.0),
                opponent,
                [20; 2],
                vec![
                    object("Sear", actor, Hand),
                    object("Mountain", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Hooting Mandrills", opponent, Battlefield),
                    object("Ashiok, Dream Render", opponent, Battlefield),
                    object("Torpor Orb", opponent, Battlefield),
                ],
            );
            game.pass();
            assert_eq!(
                game.query_cast(actor, Id(1)).targets,
                [Id(4), Id(5)].map(Target::Object)
            );
            let announce = |target| {
                staged(
                    cast(1, target, [0, 0, 0, 2, 0, 0]),
                    vec![use_mana(2, Mana::Red), use_mana(3, Mana::Red)],
                )
            };
            game.reject(actor, game.0.revision, announce(Target::Player(opponent)));
            game.act(announce(Target::Object(target)));
            game.pair();
            let view = game.view(actor);
            assert!(view.stack.is_empty());
            assert_eq!(view.state.life, [20; 2]);
            assert_eq!(
                public(&view, "Hooting Mandrills", Graveyard),
                usize::from(target == Id(4))
            );
            let walker = view
                .state
                .public_objects
                .iter()
                .find(|entry| entry.id == Id(5))
                .unwrap();
            assert_eq!(
                walker.counters[&mtg_core::CounterKind::Loyalty],
                if target == Id(5) { 1 } else { 5 }
            );
            game.replay_to("SEAR_EVIDENCE_DIR");
        }
    }
}

#[test]
fn sudden_impact_counts_the_targets_hand_after_a_response() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("sudden-impact-{caster:?}"),
            caster,
            [20; 2],
            vec![
                object("Sudden Impact", caster, Hand),
                object("Mountain", caster, Battlefield),
                object("Mountain", caster, Battlefield),
                object("Mountain", caster, Battlefield),
                object("Mountain", caster, Battlefield),
                object(BOLT, opponent, Hand),
                object("Ponder", opponent, Hand),
                object("Mountain", opponent, Battlefield),
            ],
        );
        assert_eq!(
            game.query_cast(caster, Id(1)).targets,
            [Target::Player(Player::One), Target::Player(Player::Two)]
        );
        game.act(staged(
            cast(1, Target::Player(opponent), [0, 0, 0, 4, 0, 0]),
            (2..=5).map(|id| use_mana(id, Mana::Red)).collect(),
        ));
        game.pass();
        game.act(staged(
            cast(6, Target::Player(caster), RED),
            vec![use_mana(8, Mana::Red)],
        ));
        game.pair();
        game.pair();
        let view = game.view(caster);
        assert!(view.stack.is_empty());
        assert_eq!(view.state.life[caster.index()], 17);
        assert_eq!(view.state.life[opponent.index()], 19);
        game.replay_to("SUDDEN_IMPACT_EVIDENCE_DIR");
    }
}
