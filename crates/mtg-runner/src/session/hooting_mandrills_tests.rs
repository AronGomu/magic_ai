use super::*;

#[test]
fn hooting_mandrills_pays_generic_cost_with_delve_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let mut objects = vec![
            object("Hooting Mandrills", actor, Hand),
            object("Forest", actor, Battlefield),
        ];
        objects.extend((0..5).map(|_| object("Ponder", actor, Graveyard)));
        objects.push(object("Ponder", actor.opponent(), Graveyard));
        let mut game = Fixture::new(
            &defs,
            &format!("hooting-mandrills-{actor:?}"),
            actor,
            [20; 2],
            objects,
        );
        let announce = |exile| {
            staged(
                Action::CastCreatureWithDelve {
                    spell: Id(1),
                    exile,
                    payment: [0, 0, 0, 0, 1, 0],
                },
                vec![use_mana(2, Mana::Green)],
            )
        };
        game.reject(actor, game.0.revision, announce((4..=8).map(Id).collect()));
        game.act(announce((3..=7).map(Id).collect()));
        assert_eq!(public(&game.view(actor), "Ponder", Exile), 5);
        game.pair();
        let view = game.view(actor);
        let mandrills = view
            .state
            .public_objects
            .iter()
            .find(|entry| entry.card == "Hooting Mandrills" && entry.zone == Battlefield)
            .unwrap();
        let characteristics = &view.characteristics[&mandrills.id];
        assert_eq!(characteristics.stats, Some((4, 4)));
        assert!(characteristics.subtypes.contains("Ape"));
        assert!(characteristics.abilities.contains("Trample"));
        assert_eq!(view.mana_values[&mandrills.id], 6);
        game.replay_to("HOOTING_MANDRILLS_EVIDENCE_DIR");
    }
}
