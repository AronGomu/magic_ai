//! Actual Bolt/Heat definitions against authored external domain fixtures.
//! No original companion or whole-card qualification is claimed.
use mtg_core::{
    CounterKind, ObjectId,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
#[test]
fn bolt_and_heat_use_real_target_types_and_resolution_time_delirium() {
    for (spell, delirium, target, expected) in [
        ("Lightning Bolt", false, "walker", Some(4)),
        ("Lightning Bolt", false, "battle", Some(4)),
        ("Unholy Heat", false, "walker", Some(5)),
        ("Unholy Heat", true, "walker", Some(1)),
    ] {
        let mut defs = mtg_cards::turn_scenario_definitions();
        defs.insert(
            "walker".into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost::default(),
                loyalty: 7,
                static_abilities: Default::default(),
            },
        );
        defs.insert(
            "battle".into(),
            Definition::NonSiegeBattle {
                cost: ManaCost::default(),
                defense: 7,
            },
        );
        let mut objects: Vec<_> = [
            ("Mountain", A, Zone::Battlefield),
            (spell, A, Zone::Hand),
            (target, B, Zone::Battlefield),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect();
        if delirium {
            for card in ["Island", "Ponder", "Grizzly Bears", "Lightning Bolt"] {
                objects.push(SetupObject {
                    card: card.into(),
                    owner: A,
                    zone: Zone::Graveyard,
                });
            }
        }
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        g.act(
            A,
            &Action::TapLand {
                source: ObjectId(1),
                mana: Mana::Red,
            },
        )
        .unwrap();
        let prompt = g.cast_prompt(A, ObjectId(2)).unwrap();
        assert!(prompt.targets.contains(&Target::Object(ObjectId(3))));
        if spell == "Unholy Heat" {
            assert!(!prompt.targets.contains(&Target::Player(B)));
        }
        g.act(
            A,
            &Action::Cast {
                spell: ObjectId(2),
                target: Target::Object(ObjectId(3)),
                payment: [0, 0, 0, 1, 0, 0],
            },
        )
        .unwrap();
        for _ in 0..2 {
            g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
        }
        let kind = if target == "walker" {
            CounterKind::Loyalty
        } else {
            CounterKind::Defense
        };
        let v = g.observe(A);
        assert_eq!(
            v.state
                .public_objects
                .iter()
                .find(|o| o.id == ObjectId(3))
                .map(|o| o.counters[&kind]),
            expected
        );
        assert_eq!(v.state.public_objects, g.observe(B).state.public_objects);
    }
}
