//! Exercise ownership, current types, and zone identity through ordinary Session play.
use super::*;

const RECALL: &str = "Hurkyl's Recall";
const CONTROL: &str = "Instant Control Fixture";

#[test]
fn recall_returns_artifacts_by_owner_even_under_different_control() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    defs.insert(
        CONTROL.into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::GainControlOfPermanent {
                types: [CardType::Artifact].into(),
                untap: false,
            },
        },
    );
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        let mut game = Fixture::new(
            &defs,
            &format!("hurkyls-recall-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object(RECALL, actor, Hand),
                object("Island", actor, Battlefield),
                object("Mountain", actor, Battlefield),
                object(CONTROL, actor, Hand),
                object("Baleful Strix", opponent, Battlefield),
                object("Mishra's Bauble", opponent, Battlefield),
                object("Torpor Orb", actor, Battlefield),
                object("Island", opponent, Battlefield),
                object("Tormod's Crypt", opponent, Graveyard),
            ],
        );

        let prompt = game.query_cast(actor, Id(1));
        assert_eq!(
            prompt.targets,
            [Target::Player(Player::One), Target::Player(Player::Two)]
        );
        let payment = [0, 1, 0, 1, 0, 0];
        let funding = || vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Red)];
        game.reject(
            actor,
            game.0.revision,
            staged(cast(1, Target::Object(Id(5)), payment), funding()),
        );
        game.act(staged(
            cast(1, Target::Player(opponent), payment),
            funding(),
        ));
        game.act(cast(4, Target::Object(Id(5)), [0; 6]));
        game.pair();
        assert_eq!(game.view(actor).characteristics[&Id(5)].controller, actor);
        game.pair();

        let owner_view = game.view(opponent);
        for (name, old_id) in [("Baleful Strix", Id(5)), ("Mishra's Bauble", Id(6))] {
            let card = owner_view
                .state
                .own_hand
                .iter()
                .find(|card| card.card == name)
                .unwrap();
            assert_ne!(card.id, old_id);
            assert!(!owner_view.characteristics.contains_key(&old_id));
        }
        for id in [Id(7), Id(8)] {
            assert!(owner_view.characteristics.contains_key(&id));
        }
        assert!(owner_view.state.public_objects.iter().any(|card| {
            card.card == "Tormod's Crypt" && card.owner == opponent && card.zone == Graveyard
        }));
        game.replay_to("HURKYLS_RECALL_EVIDENCE_DIR");
    }
}
