use mtg_core::{
    ObjectId as Id, Player, Zone,
    game::{Action, Game, Mana, Setup, SetupObject, SpellKind},
};

const CITY: &str = "City of Traitors";

#[test]
fn city_taps_for_two_before_its_land_play_trigger_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let setup = Setup {
            active: actor,
            life: [20, 20],
            objects: [(CITY, Zone::Battlefield), ("Island", Zone::Hand)]
                .into_iter()
                .map(|(card, zone)| SetupObject {
                    card: card.into(),
                    owner: actor,
                    zone,
                })
                .collect(),
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        game.act(actor, &Action::PlayLand { land: Id(2) }).unwrap();
        let view = game.observe(actor);
        assert_eq!(view.stack.len(), 1);
        assert!(matches!(
            view.stack[0].kind,
            SpellKind::TriggeredAbility { source: Id(1), .. }
        ));
        game.act(
            actor,
            &Action::TapLand {
                source: Id(1),
                mana: Mana::Colorless,
            },
        )
        .unwrap();
        assert_eq!(game.observe(actor).mana[actor.index()][5], 2);
        game.act(actor, &Action::Pass).unwrap();
        game.act(actor.opponent(), &Action::Pass).unwrap();
        let view = game.observe(actor);
        assert!(view.stack.is_empty());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|o| o.card == CITY && o.zone == Zone::Graveyard && o.id != Id(1))
        );
        assert_eq!(view.mana[actor.index()][5], 2);
    }
}

#[test]
fn only_another_land_play_by_the_controller_triggers_city() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (played, with_city) in [(CITY, false), ("Island", true)] {
        let actor = Player::One;
        let mut objects = vec![SetupObject {
            card: played.into(),
            owner: actor,
            zone: Zone::Hand,
        }];
        if with_city {
            objects.push(SetupObject {
                card: CITY.into(),
                owner: actor.opponent(),
                zone: Zone::Battlefield,
            });
        }
        let mut game = Game::with_turns(
            &defs,
            &Setup {
                active: actor,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        game.act(actor, &Action::PlayLand { land: Id(1) }).unwrap();
        assert!(game.observe(actor).stack.is_empty());
    }
}

#[test]
fn putting_a_land_onto_the_battlefield_does_not_trigger_city() {
    let defs = mtg_cards::turn_scenario_definitions();
    let actor = Player::One;
    let setup = Setup {
        active: actor,
        life: [20, 20],
        objects: [
            (CITY, Zone::Battlefield),
            ("Flooded Strand", Zone::Battlefield),
            ("Island", Zone::Library),
        ]
        .into_iter()
        .map(|(card, zone)| SetupObject {
            card: card.into(),
            owner: actor,
            zone,
        })
        .collect(),
    };
    let mut game = Game::with_turns_and_random(&defs, &setup, &[0]).unwrap();
    game.act(actor, &Action::ActivateFetch { source: Id(2) })
        .unwrap();
    game.act(actor, &Action::Pass).unwrap();
    game.act(actor.opponent(), &Action::Pass).unwrap();
    game.act(
        actor,
        &Action::Resolve {
            choice: mtg_core::game::ResolutionChoice::SearchLand { card: Some(Id(3)) },
        },
    )
    .unwrap();
    let view = game.observe(actor);
    assert!(view.stack.is_empty());
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.id == Id(1) && o.zone == Zone::Battlefield)
    );
    assert!(
        view.state
            .public_objects
            .iter()
            .any(|o| o.card == "Island" && o.zone == Zone::Battlefield)
    );
}
