use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{Action, Game, Mana, ResolutionChoice, ResolutionPrompt, Setup, SetupObject, Target},
};

#[test]
fn price_of_freedom_searches_for_the_targets_controller_before_the_caster_draws() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for (target_card, search) in [("Mountain", true), ("Lotus Petal", false)] {
            let setup = Setup {
                active: caster,
                life: [20, 20],
                objects: [
                    ("Price of Freedom", caster, Zone::Hand),
                    ("Mountain", caster, Zone::Battlefield),
                    ("Island", caster, Zone::Battlefield),
                    (target_card, opponent, Zone::Battlefield),
                    ("Forest", opponent, Zone::Library),
                    ("Volcanic Island", opponent, Zone::Library),
                    ("Lightning Bolt", caster, Zone::Library),
                ]
                .into_iter()
                .map(|(card, owner, zone)| SetupObject {
                    card: card.into(),
                    owner,
                    zone,
                })
                .collect(),
            };
            let mut game = Game::with_turns_and_random(&defs, &setup, &[0]).unwrap();
            for (source, mana) in [(Id(2), Mana::Red), (Id(3), Mana::Blue)] {
                game.act(caster, &Action::TapLand { source, mana }).unwrap();
            }
            let cast = |target| Action::CastMode {
                spell: Id(1),
                mode: 0,
                target: Target::Object(target),
                payment: [0, 1, 0, 1, 0, 0],
            };
            let before = game.observe(caster);
            assert!(game.act(caster, &cast(Id(2))).is_err());
            assert_eq!(game.observe(caster), before);
            game.act(caster, &cast(Id(4))).unwrap();
            game.act(caster, &Action::Pass).unwrap();
            game.act(opponent, &Action::Pass).unwrap();

            let view = game.observe(caster);
            assert_eq!(view.state.hand_sizes[caster.index()], 0);
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == target_card && o.zone == Zone::Graveyard)
            );
            assert!(game.resolution_prompt(caster).is_err());
            assert!(matches!(
                game.resolution_prompt(opponent).unwrap(),
                Some(ResolutionPrompt::MaySearchLand { .. })
            ));
            game.act(
                opponent,
                &Action::Resolve {
                    choice: ResolutionChoice::MaySearchLand { search },
                },
            )
            .unwrap();

            if search {
                let Some(ResolutionPrompt::SearchLand { cards, .. }) =
                    game.resolution_prompt(opponent).unwrap()
                else {
                    panic!("the opponent should receive a private basic-land search");
                };
                assert_eq!(
                    cards.iter().map(|card| card.id).collect::<Vec<_>>(),
                    [Id(5)]
                );
                assert!(game.resolution_prompt(caster).is_err());
                game.act(
                    opponent,
                    &Action::Resolve {
                        choice: ResolutionChoice::SearchLand { card: Some(Id(5)) },
                    },
                )
                .unwrap();
            }
            let view = game.observe(caster);
            assert!(view.stack.is_empty());
            assert_eq!(view.state.hand_sizes[caster.index()], 1);
            assert_eq!(
                view.state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Forest" && o.zone == Zone::Battlefield && o.tapped),
                search
            );
        }
    }
}
