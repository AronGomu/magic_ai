//! Check X, both affected zones, and the trigger's last known source counters.
use super::*;
use mtg_core::CounterKind;

const SPHERE: &str = "Sphere of Annihilation";

fn advance_to_upkeep(game: &mut Fixture<'_>, actor: Player) {
    for _ in 0..80 {
        let chooser = game.game().decision_actor().unwrap();
        let turn = game.view(chooser).turn.unwrap();
        if turn.number == 3 && turn.step == Step::Upkeep {
            assert_eq!(turn.active, actor);
            return;
        }
        match game.0.observe(chooser).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => game.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                game.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected prompt before upkeep: {prompt:?}"),
        }
    }
    panic!("did not reach the Sphere controller's upkeep");
}

#[test]
fn sphere_uses_void_counters_for_a_single_exile_event_even_after_source_departs() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for remove in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("sphere-of-annihilation-{caster:?}-{remove}"),
                caster,
                [20; 2],
                vec![
                    object(SPHERE, caster, Hand),
                    object("Swamp", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Baleful Strix", caster, Battlefield),
                    object("Chandra, Chill of Compliance", opponent, Battlefield),
                    object("Hogaak, Arisen Necropolis", opponent, Battlefield),
                    object("Delver of Secrets", caster, Graveyard),
                    object("Dark Matter Manipulator", opponent, Graveyard),
                    object("Snapcaster Mage", opponent, Graveyard),
                    object("Ponder", caster, Graveyard),
                    object("Disenchant", opponent, Hand),
                    object("Plains", opponent, Battlefield),
                    object("Mountain", opponent, Battlefield),
                    object("Forest", opponent, Library),
                    object("Forest", caster, Library),
                ],
            );
            game.act(staged(
                Action::CastSpellWithX {
                    spell: Id(1),
                    x: 3,
                    payment: [0, 0, 1, 3, 0, 0],
                },
                vec![
                    use_mana(2, Mana::Black),
                    use_mana(3, Mana::Red),
                    use_mana(4, Mana::Red),
                    use_mana(5, Mana::Red),
                ],
            ));
            let stack_object = game.top(caster);
            assert_eq!(game.view(caster).mana_values[&stack_object], 4);
            game.pair();
            let view = game.view(caster);
            let permanent = view
                .state
                .public_objects
                .iter()
                .find(|object| object.card == SPHERE && object.zone == Battlefield)
                .unwrap();
            assert_eq!(permanent.counters[&CounterKind::Void], 3);
            let source = permanent.id;
            advance_to_upkeep(&mut game, caster);
            assert_eq!(game.view(caster).stack.len(), 1);
            if remove {
                game.pass();
                game.act(staged(
                    cast(13, Target::Object(source), [1, 0, 0, 1, 0, 0]),
                    vec![use_mana(14, Mana::White), use_mana(15, Mana::Red)],
                ));
                game.pair();
                assert!(!game.view(caster).characteristics.contains_key(&source));
            }
            game.pair();
            let view = game.view(caster);
            let in_zone = |name: &str, zone| {
                view.state
                    .public_objects
                    .iter()
                    .any(|object| object.card == name && object.zone == zone)
            };
            for card in [
                "Baleful Strix",
                "Chandra, Chill of Compliance",
                "Delver of Secrets",
                "Snapcaster Mage",
            ] {
                assert!(in_zone(card, Exile), "{card}");
            }
            assert!(in_zone(SPHERE, if remove { Graveyard } else { Exile }));
            assert!(in_zone("Hogaak, Arisen Necropolis", Battlefield));
            assert!(in_zone("Ponder", Graveyard));
            game.replay_to("SPHERE_EVIDENCE_DIR");
        }
    }
}
