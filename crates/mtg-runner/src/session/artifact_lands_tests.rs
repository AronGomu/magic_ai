use super::*;

#[test]
fn printed_artifact_lands_play_and_make_mana_under_blood_moon_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, mana) in [
        ("Vault of Whispers", Mana::Black),
        ("Seat of the Synod", Mana::Blue),
        ("Great Furnace", Mana::Red),
    ] {
        for actor in [Player::One, Player::Two] {
            for moon in [false, true] {
                let mut objects = vec![object(name, actor, Hand)];
                if moon {
                    objects.push(object("Blood Moon", actor.opponent(), Battlefield));
                }
                let mut game = Fixture::new(
                    &defs,
                    &format!("{name}-{actor:?}-moon-{moon}").replace(' ', "-"),
                    actor,
                    [20; 2],
                    objects,
                );
                game.act(Action::PlayLand { land: Id(1) });
                let view = game.view(actor);
                let land = view
                    .state
                    .public_objects
                    .iter()
                    .find(|entry| entry.card == name)
                    .unwrap();
                assert_eq!(land.zone, Battlefield);
                assert!(!land.tapped);
                let characteristics = &view.characteristics[&land.id];
                assert_eq!(
                    characteristics.types,
                    [CardType::Artifact, CardType::Land].into()
                );
                assert!(!characteristics.supertypes.contains("Basic"));
                assert_eq!(characteristics.subtypes.contains("Mountain"), moon);
                assert_eq!(view.mana_values[&land.id], 0);
                tap(&mut game, land.id.0, if moon { Mana::Red } else { mana });
                game.replay_to("ARTIFACT_LANDS_EVIDENCE_DIR");
            }
        }
    }
}

#[test]
fn mox_opal_requires_three_artifacts_its_controller_controls() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let mut game = Fixture::new(
            &defs,
            &format!("mox-opal-{actor:?}"),
            actor,
            [20; 2],
            vec![
                object("Mox Opal", actor, Battlefield),
                object("Torpor Orb", actor, Battlefield),
                object("Mishra's Bauble", actor.opponent(), Battlefield),
                object("Vault of Whispers", actor, Hand),
            ],
        );
        let tap = Action::TapLand {
            source: Id(1),
            mana: Mana::Blue,
        };
        assert!(game.game().mana_prompt(actor, Id(1)).is_err());
        game.reject(actor, game.0.revision, tap.clone());
        game.act(Action::PlayLand { land: Id(4) });
        let prompt = game.game().mana_prompt(actor, Id(1)).unwrap();
        assert_eq!(prompt.amount, 1);
        assert_eq!(
            prompt.choices,
            [Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green]
        );
        game.act(tap);
        game.replay_to("MOX_OPAL_EVIDENCE_DIR");
    }
}
