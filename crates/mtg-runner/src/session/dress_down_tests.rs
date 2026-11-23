//! Flash, creature ability removal, and the first available end-step trigger.
use super::*;

fn advance_to(game: &mut Fixture<'_>, number: u32, step: Step) {
    for _ in 0..60 {
        let chooser = game.game().decision_actor().unwrap();
        let turn = game.view(chooser).turn.unwrap();
        if turn.number == number && turn.step == step {
            return;
        }
        match game.0.observe(chooser).unwrap().prompt.unwrap() {
            Prompt::Priority(_) => game.pass(),
            Prompt::Turn(TurnPrompt::Attackers(_)) => {
                game.act(Action::DeclareAttackers { attackers: vec![] });
            }
            prompt => panic!("unexpected prompt approaching end step: {prompt:?}"),
        }
    }
    panic!("did not reach {step:?} of turn {number}");
}

#[test]
fn dress_down_draws_suppresses_creatures_and_sacrifices_at_the_next_end_step() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for late in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("dress-down-{caster:?}-{late}"),
                opponent,
                [20; 2],
                vec![
                    object("Dress Down", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Ponder", caster, Library),
                    object("Forest", caster, Library),
                    object("Baleful Strix", opponent, Hand),
                    object("Island", opponent, Battlefield),
                    object("Swamp", opponent, Battlefield),
                    object("Forest", opponent, Library),
                    object("Dragon's Rage Channeler", opponent, Battlefield),
                ],
            );
            if late {
                advance_to(&mut game, 1, Step::End);
                assert!(game.view(opponent).stack.is_empty());
            }
            game.pass();
            game.act(staged(
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0, 1, 0, 1, 0, 0],
                },
                vec![use_mana(2, Mana::Blue), use_mana(3, Mana::Red)],
            ));
            game.pair();
            let view = game.view(caster);
            assert!(view.stack[0].kind.is_triggered_ability());
            assert!(view.characteristics[&Id(10)].abilities.is_empty());
            game.pair();
            let view = game.view(caster);
            assert!(
                view.state
                    .own_hand
                    .iter()
                    .any(|object| object.card == "Ponder")
            );

            if !late {
                game.act(staged(
                    Action::CastCreature {
                        spell: Id(6),
                        payment: [0, 1, 1, 0, 0, 0],
                    },
                    vec![use_mana(7, Mana::Blue), use_mana(8, Mana::Black)],
                ));
                game.pair();
                let view = game.view(opponent);
                assert!(view.stack.is_empty());
                assert!(view.state.own_hand.is_empty());
                let strix = view
                    .state
                    .public_objects
                    .iter()
                    .find(|object| object.card == "Baleful Strix" && object.zone == Battlefield)
                    .unwrap();
                assert!(view.characteristics[&strix.id].abilities.is_empty());
            }

            advance_to(&mut game, if late { 2 } else { 1 }, Step::End);
            let view = game.view(caster);
            assert_eq!(view.stack.len(), 1);
            assert!(view.stack[0].kind.is_triggered_ability());
            assert_eq!(view.stack[0].controller, caster);
            game.pair();
            let view = game.view(caster);
            assert!(
                view.state
                    .public_objects
                    .iter()
                    .any(|object| { object.card == "Dress Down" && object.zone == Graveyard })
            );
            assert!(view.characteristics[&Id(10)].abilities.contains("printed"));
            game.replay_to("DRESS_DOWN_EVIDENCE_DIR");
        }
    }
}
