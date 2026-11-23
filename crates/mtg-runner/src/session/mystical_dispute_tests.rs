//! Target-dependent cast costs and the independent resolution payment.
use super::*;

#[test]
fn mystical_dispute_locks_the_selected_targets_cost_in_both_seats() {
    let defs = mtg_cards::turn_scenario_definitions();
    for payer in [Player::One, Player::Two] {
        let caster = payer.opponent();
        for blue in [false, true] {
            let mut game = Fixture::new(
                &defs,
                &format!("mystical-dispute-{payer:?}-{blue}"),
                payer,
                [20; 2],
                vec![
                    object("Mystical Dispute", caster, Hand),
                    object("Island", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object(if blue { "Ponder" } else { "Lightning Bolt" }, payer, Hand),
                    object(if blue { "Island" } else { "Mountain" }, payer, Battlefield),
                    object("Mountain", payer, Battlefield),
                    object("Mountain", payer, Battlefield),
                    object("Mountain", payer, Battlefield),
                ],
            );
            let original = if blue {
                Action::CastSpell {
                    spell: Id(5),
                    payment: [0, 1, 0, 0, 0, 0],
                }
            } else {
                cast(5, Target::Player(caster), [0, 0, 0, 1, 0, 0])
            };
            game.act(staged(
                original,
                vec![use_mana(6, if blue { Mana::Blue } else { Mana::Red })],
            ));
            let target = Target::Object(game.top(payer));
            game.pass();
            let expected_generic = if blue { 0 } else { 2 };
            let prompt = game.query_cast(caster, Id(1));
            assert_eq!(prompt.targets, [target]);
            assert_eq!(prompt.cost_for_target(target).generic, expected_generic);

            let announce = |generic| cast(1, target, [0, 1, 0, generic, 0, 0]);
            let blue_mana = vec![use_mana(2, Mana::Blue)];
            let full_mana = vec![
                use_mana(2, Mana::Blue),
                use_mana(3, Mana::Red),
                use_mana(4, Mana::Red),
            ];
            game.reject(
                caster,
                game.0.revision,
                staged(announce(2 - expected_generic), full_mana.clone()),
            );
            let funding = if blue { blue_mana } else { full_mana };
            let before = game.game().snapshot().clone();
            let preview = game
                .game()
                .mana_payment_prompt(caster, &announce(0), &funding)
                .unwrap();
            assert_eq!(preview.cost, *prompt.cost_for_target(target));
            assert_eq!(game.game().snapshot(), &before);
            game.act(staged(announce(expected_generic), funding));
            game.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::PayMana { actor, cost, .. })) =
                game.0.observe(payer).unwrap().prompt
            else {
                panic!("expected the original spell's controller to make the payment");
            };
            assert_eq!((actor, cost.generic), (payer, 3));
            let payment = Action::Resolve {
                choice: ResolutionChoice::PayMana {
                    payment: (!blue).then_some([0, 0, 0, 3, 0, 0]),
                },
            };
            if blue {
                game.act(payment);
                assert!(game.view(payer).stack.is_empty());
            } else {
                game.act(staged(
                    payment,
                    (7..=9).map(|id| use_mana(id, Mana::Red)).collect(),
                ));
                game.pair();
                assert_eq!(game.view(caster).state.life[caster.index()], 17);
            }
            game.replay_to("MYSTICAL_DISPUTE_EVIDENCE_DIR");
        }
    }
}
