use super::*;

#[test]
fn selected_basics_keep_metadata_and_produce_printed_mana_under_blood_moon() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, snow, subtype, mana) in [
        ("Wastes", false, None, Mana::Colorless),
        ("Snow-Covered Wastes", true, None, Mana::Colorless),
        ("Snow-Covered Forest", true, Some("Forest"), Mana::Green),
        ("Snow-Covered Plains", true, Some("Plains"), Mana::White),
    ] {
        for actor in [Player::One, Player::Two] {
            let mut game = Fixture::new(
                &defs,
                &format!("{name}-{actor:?}").replace(' ', "-"),
                actor,
                [20; 2],
                vec![
                    object(name, actor, Hand),
                    object("Blood Moon", actor.opponent(), Battlefield),
                ],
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
            assert!(characteristics.supertypes.contains("Basic"));
            assert_eq!(characteristics.supertypes.contains("Snow"), snow);
            assert_eq!(
                characteristics.subtypes,
                subtype.map(String::from).into_iter().collect()
            );
            tap(&mut game, land.id.0, mana);
            game.replay_to("SELECTED_BASICS_EVIDENCE_DIR");
        }
    }
}
