use super::*;

#[test]
fn land_untap_locks_distinguish_islands_from_nonbasics_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        for (lock, blocked) in [
            ("Choke", [true, true, false]),
            ("Back to Basics", [false, true, true]),
        ] {
            let mut game = Fixture::new(
                &defs,
                &format!("{lock}-{actor:?}").replace(' ', "-"),
                actor,
                [20; 2],
                vec![
                    object(lock, actor.opponent(), Battlefield),
                    object("Island", actor, Battlefield),
                    object("Tropical Island", actor, Battlefield),
                    object("Vault of Whispers", actor, Battlefield),
                    object("Forest", actor, Library),
                    object("Forest", actor.opponent(), Library),
                ],
            );
            for (id, color) in [(2, Mana::Blue), (3, Mana::Blue), (4, Mana::Black)] {
                tap(&mut game, id, color);
            }
            for _ in 0..64 {
                if game.view(actor).turn.unwrap().number == 3 {
                    break;
                }
                let chooser = game.game().decision_actor().unwrap();
                match game.0.observe(chooser).unwrap().prompt.unwrap() {
                    Prompt::Priority(_) => game.pass(),
                    Prompt::Turn(TurnPrompt::Attackers(_)) => {
                        game.act(Action::DeclareAttackers { attackers: vec![] })
                    }
                    prompt => panic!("unexpected prompt: {prompt:?}"),
                }
            }
            let view = game.view(actor);
            assert_eq!(view.turn.unwrap().number, 3);
            for (id, tapped) in (2..=4).zip(blocked) {
                let land = view
                    .state
                    .public_objects
                    .iter()
                    .find(|entry| entry.id == Id(id))
                    .unwrap();
                assert_eq!(land.tapped, tapped, "{lock}: {}", land.card);
            }
            game.replay_to("LAND_UNTAP_LOCKS_EVIDENCE_DIR");
        }
    }
}

#[test]
fn monoliths_skip_untap_and_can_fund_their_own_untap_ability() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        for (name, cost) in [("Basalt Monolith", 3), ("Grim Monolith", 4)] {
            let mut objects = vec![object(name, actor, Battlefield)];
            objects.extend((0..4).map(|_| object("Wastes", actor, Battlefield)));
            objects.extend([
                object("Forest", actor, Library),
                object("Forest", actor.opponent(), Library),
            ]);
            let mut game = Fixture::new(
                &defs,
                &format!("{name}-{actor:?}").replace(' ', "-"),
                actor,
                [20; 2],
                objects,
            );
            let source = Id(1);
            tap(&mut game, source.0, Mana::Colorless);
            for _ in 0..64 {
                if game.view(actor).turn.unwrap().number == 3 {
                    break;
                }
                let chooser = game.game().decision_actor().unwrap();
                match game.0.observe(chooser).unwrap().prompt.unwrap() {
                    Prompt::Priority(_) => game.pass(),
                    Prompt::Turn(TurnPrompt::Attackers(_)) => {
                        game.act(Action::DeclareAttackers { attackers: vec![] })
                    }
                    prompt => panic!("unexpected prompt: {prompt:?}"),
                }
            }
            assert_eq!(game.view(actor).turn.unwrap().number, 3);
            let tapped = |game: &Fixture<'_>| {
                game.view(actor)
                    .state
                    .public_objects
                    .iter()
                    .find(|o| o.id == source)
                    .unwrap()
                    .tapped
            };
            assert!(tapped(&game));
            let untap = Action::ActivateTapAbility {
                source,
                payment: [0, 0, 0, 0, 0, cost],
            };
            game.act(staged(
                untap.clone(),
                (2..2 + u64::from(cost))
                    .map(|id| use_mana(id, Mana::Colorless))
                    .collect(),
            ));
            assert!(tapped(&game));
            game.pair();
            assert!(!tapped(&game));

            if cost == 3 {
                game.act(staged(untap, vec![use_mana(1, Mana::Colorless)]));
                assert!(tapped(&game));
                game.pair();
                assert!(!tapped(&game));
            }
            game.replay_to("MONOLITH_EVIDENCE_DIR");
        }
    }
}
