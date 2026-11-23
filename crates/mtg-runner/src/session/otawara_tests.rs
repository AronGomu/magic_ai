//! Channel's type filter includes eligible land creatures.
use super::*;

const OTAWARA: &str = "Otawara, Soaring City";

#[test]
fn otawara_channels_at_the_discounted_cost_and_returns_a_land_creature() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("otawara-channel-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(OTAWARA, actor, Hand),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object("Hogaak, Arisen Necropolis", actor, Battlefield),
                object("Karakas", actor, Battlefield),
                object("Dryad Arbor", opponent, Battlefield),
                object("Island", opponent, Battlefield),
                object("Mishra's Bauble", opponent, Battlefield),
                object("Dress Down", opponent, Hand),
                object("Chandra, Chill of Compliance", opponent, Battlefield),
                object("Blood Moon", opponent, Hand),
                object("Counterbalance", opponent, Battlefield),
            ],
        );

        let Prompt::ChannelActivation(prompt) = game
            .0
            .query_for_payment(
                game.0.revision,
                actor,
                Query::ChannelActivation(Id(1)),
                true,
            )
            .unwrap()
        else {
            panic!("expected a staged channel prompt");
        };
        assert_eq!(prompt.cost.generic, 2);
        assert_eq!(
            prompt.targets,
            Some([5, 7, 9, 11, 13].map(|id| Target::Object(Id(id))).to_vec())
        );
        let channel = |target| Action::ActivateChannel {
            source: Id(1),
            target: Some(Target::Object(Id(target))),
            payment: [0, 1, 0, 2, 0, 0],
        };
        let funding = || {
            vec![
                use_mana(2, Mana::Blue),
                use_mana(3, Mana::Red),
                use_mana(4, Mana::Red),
            ]
        };
        game.reject(actor, game.0.revision, staged(channel(8), funding()));
        game.act(staged(channel(7), funding()));
        let view = game.view(actor);
        assert!(view.stack[0].kind.is_ability());
        assert!(
            view.state
                .public_objects
                .iter()
                .any(|object| object.card == OTAWARA && object.zone == Graveyard)
        );
        game.pair();
        let own = game.view(opponent);
        assert!(
            own.state
                .own_hand
                .iter()
                .any(|card| card.card == "Dryad Arbor" && card.id != Id(7))
        );
        assert!(!game.view(actor).characteristics.contains_key(&Id(7)));
        game.replay_to("OTAWARA_EVIDENCE_DIR");
    }
}

#[test]
fn otawara_enters_untapped_and_produces_blue() {
    let defs = mtg_cards::turn_scenario_definitions();
    let actor = Player::One;
    let mut game = Fixture::new(
        &defs,
        "otawara-land-play",
        actor,
        [20; 2],
        vec![object(OTAWARA, actor, Hand)],
    );
    game.act(Action::PlayLand { land: Id(1) });
    let view = game.view(actor);
    let land = view
        .state
        .public_objects
        .iter()
        .find(|object| object.card == OTAWARA && object.zone == Battlefield)
        .unwrap();
    assert!(
        view.characteristics[&land.id]
            .supertypes
            .contains("Legendary")
    );
    assert!(!land.tapped);
    game.act(Action::TapLand {
        source: land.id,
        mana: Mana::Blue,
    });
    assert_eq!(game.view(actor).mana[actor.index()], [0, 1, 0, 0, 0, 0]);
    game.replay_to("OTAWARA_EVIDENCE_DIR");
}
