//! Printed Dismember through both player seats and shared Phyrexian funding.
use super::*;

#[test]
fn dismember_funds_each_phyrexian_split_and_expires_at_cleanup() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let other = actor.opponent();
        for life_symbols in 0_u16..=2 {
            let mut game = Fixture::new(
                &defs,
                &format!("dismember-{life_symbols}-{actor:?}"),
                actor,
                [20; 2],
                vec![
                    object("Dismember", actor, Hand),
                    object("Mountain", actor, Battlefield),
                    object("Swamp", actor, Battlefield),
                    object("Swamp", actor, Battlefield),
                    object("Hogaak, Arisen Necropolis", other, Battlefield),
                    object("Island", other, Battlefield),
                    object("Forest", other, Library),
                ],
            );
            let cast = |target| {
                let payment = [0, 0, 2 - life_symbols, 1, 0, 0];
                let target = Target::Object(target);
                if life_symbols == 0 {
                    Action::Cast {
                        spell: Id(1),
                        target,
                        payment,
                    }
                } else {
                    Action::CastPaid {
                        spell: Id(1),
                        target,
                        payment: CastPayment::Phyrexian {
                            payment,
                            life_symbols: [0, 0, life_symbols, 0, 0],
                        },
                    }
                }
            };
            let funding = || {
                let mut abilities = vec![use_mana(2, Mana::Red)];
                abilities
                    .extend((3..5 - u64::from(life_symbols)).map(|id| use_mana(id, Mana::Black)));
                abilities
            };
            game.reject(actor, game.0.revision, staged(cast(Id(6)), funding()));
            game.act(staged(cast(Id(5)), funding()));
            assert_eq!(
                game.view(actor).state.life[actor.index()],
                20 - 2 * i32::from(life_symbols)
            );
            game.pair();
            assert_eq!(game.view(actor).characteristics[&Id(5)].stats, Some((3, 3)));
            for _ in 0..40 {
                let chooser = game.game().decision_actor().unwrap();
                if game.view(chooser).turn.unwrap().number == 2 {
                    break;
                }
                match game.0.observe(chooser).unwrap().prompt.unwrap() {
                    Prompt::Priority(_) => game.pass(),
                    Prompt::Turn(TurnPrompt::Attackers(_)) => {
                        game.act(Action::DeclareAttackers { attackers: vec![] });
                    }
                    prompt => panic!("unexpected cleanup path prompt {prompt:?}"),
                }
            }
            let view = game.view(actor);
            assert_eq!(view.turn.unwrap().number, 2);
            assert_eq!(view.characteristics[&Id(5)].stats, Some((8, 8)));
            game.replay_to("DISMEMBER_EVIDENCE_DIR");
        }
    }
}
