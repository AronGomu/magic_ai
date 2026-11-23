use super::*;

#[test]
fn cycling_lands_play_tapped_or_discard_to_draw_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, amount) in [
        ("Tranquil Thicket", 1),
        ("Sheltered Thicket", 2),
        ("Xander's Lounge", 3),
        ("Zagoth Triome", 3),
    ] {
        for actor in [Player::One, Player::Two] {
            for cycle in [false, true] {
                let mut game = Fixture::new(
                    &defs,
                    &format!("{name}-{actor:?}-{cycle}").replace(' ', "-"),
                    actor,
                    [20; 2],
                    vec![
                        object(name, actor, Hand),
                        object("Forest", actor, Battlefield),
                        object("Forest", actor, Battlefield),
                        object("Forest", actor, Battlefield),
                        object("Island", actor, Library),
                    ],
                );
                if cycle {
                    game.act(staged(
                        Action::ActivateChannel {
                            source: Id(1),
                            target: None,
                            payment: [0, 0, 0, 0, amount, 0],
                        },
                        (2..2 + u64::from(amount))
                            .map(|id| use_mana(id, Mana::Green))
                            .collect(),
                    ));
                    let view = game.view(actor);
                    assert_eq!(public(&view, name, Graveyard), 1);
                    assert!(view.stack[0].kind.is_ability());
                    assert_eq!(view.state.library_sizes[actor.index()], 1);
                    game.pair();
                    assert_eq!(game.view(actor).state.library_sizes[actor.index()], 0);
                } else {
                    game.act(Action::PlayLand { land: Id(1) });
                    let view = game.view(actor);
                    assert!(view.stack.is_empty());
                    assert!(view.state.public_objects.iter().any(|land| {
                        land.card == name && land.zone == Battlefield && land.tapped
                    }));
                    assert_eq!(view.state.library_sizes[actor.index()], 1);
                }
                game.replay_to("CYCLING_LANDS_EVIDENCE_DIR");
            }
        }
    }
}
