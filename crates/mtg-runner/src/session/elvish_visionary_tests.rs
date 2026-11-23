use super::*;

#[test]
fn elvish_visionary_draws_on_entry_unless_torpor_orb_applies() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        for orb in [false, true] {
            let mut objects = vec![
                object("Elvish Visionary", actor, Hand),
                object("Forest", actor, Battlefield),
                object("Forest", actor, Battlefield),
                object("Island", actor, Library),
            ];
            if orb {
                objects.push(object("Torpor Orb", actor.opponent(), Battlefield));
            }
            let mut game = Fixture::new(
                &defs,
                &format!("elvish-visionary-{actor:?}-{orb}"),
                actor,
                [20; 2],
                objects,
            );
            game.act(staged(
                Action::CastCreature {
                    spell: Id(1),
                    payment: [0, 0, 0, 0, 2, 0],
                },
                vec![use_mana(2, Mana::Green), use_mana(3, Mana::Green)],
            ));
            game.pair();
            let view = game.view(actor);
            let elf = view
                .state
                .public_objects
                .iter()
                .find(|entry| entry.card == "Elvish Visionary" && entry.zone == Battlefield)
                .unwrap();
            assert_eq!(view.characteristics[&elf.id].stats, Some((1, 1)));
            assert_eq!(
                view.characteristics[&elf.id].subtypes,
                ["Elf".into(), "Shaman".into()].into()
            );
            assert_eq!(view.stack.len(), usize::from(!orb));
            if !orb {
                assert!(view.stack[0].kind.is_ability());
                game.pair();
            }
            assert_eq!(
                game.view(actor).state.library_sizes[actor.index()],
                usize::from(orb)
            );
            game.replay_to("ELVISH_VISIONARY_EVIDENCE_DIR");
        }
    }
}
