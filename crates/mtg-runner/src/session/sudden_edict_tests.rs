//! Split second and the targeted player's sacrifice through ordinary Session decisions.
use super::*;

#[test]
fn sudden_edict_blocks_spells_and_nonmana_abilities_until_it_resolves() {
    let defs = mtg_cards::turn_scenario_definitions();
    for actor in [Player::One, Player::Two] {
        let opponent = actor.opponent();
        for target in [actor, opponent] {
            let mut game = Fixture::new(
                &defs,
                &format!("sudden-edict-{actor:?}-{target:?}"),
                actor,
                [20; 2],
                vec![
                    object("Sudden Edict", actor, Hand),
                    object("Swamp", actor, Battlefield),
                    object("Mountain", actor, Battlefield),
                    object("Lightning Bolt", opponent, Hand),
                    object("Mountain", opponent, Battlefield),
                    object("Mishra's Bauble", opponent, Battlefield),
                    object("Fish Token", target, Battlefield),
                    object("Delver of Secrets", target, Battlefield),
                    object("Dragon's Rage Channeler", actor, Battlefield),
                    object("Forest", actor, Library),
                ],
            );

            game.act(staged(
                cast(1, Target::Player(target), [0, 0, 1, 1, 0, 0]),
                vec![use_mana(2, Mana::Black), use_mana(3, Mana::Red)],
            ));
            let stack = game.view(actor).stack;
            assert_eq!(stack.len(), 2);
            assert!(stack[1].kind.is_triggered_ability());
            game.pass();
            let Some(Prompt::Priority(prompt)) = game.0.observe(opponent).unwrap().prompt else {
                panic!("expected priority with Sudden Edict on the stack");
            };
            assert!(prompt.spells.is_empty() && prompt.artifact_ability_sources.is_empty());
            assert!(
                game.0
                    .query_for_payment(game.0.revision, opponent, Query::TargetedCast(Id(4)), true)
                    .is_err()
            );
            game.act(Action::TapForMana { source: Id(5) });
            let bolt = cast(4, Target::Player(actor), [0, 0, 0, 1, 0, 0]);
            let bauble = Action::ActivateArtifact {
                source: Id(6),
                target: actor,
            };
            game.reject(opponent, game.0.revision, bolt.clone());
            game.reject(opponent, game.0.revision, bauble);
            game.pair();
            game.act(Action::Resolve {
                choice: ResolutionChoice::Surveil {
                    graveyard: vec![],
                    top: vec![Id(10)],
                },
            });
            assert_eq!(game.view(actor).stack.len(), 1);
            game.pair();
            let Some(Prompt::Resolution(ResolutionPrompt::SacrificePermanent {
                actor: chooser,
                ..
            })) = game.0.observe(target).unwrap().prompt
            else {
                panic!("expected the targeted player's sacrifice decision");
            };
            assert_eq!(chooser, target);
            let sacrifice = |id| Action::Resolve {
                choice: ResolutionChoice::SacrificePermanent { permanent: Id(id) },
            };
            game.reject(target, game.0.revision, sacrifice(6));
            game.act(sacrifice(7));
            let view = game.view(target);
            assert!(!view.characteristics.contains_key(&Id(7)));
            assert!(view.characteristics.contains_key(&Id(8)));
            game.pass();
            game.act(bolt);
            game.pair();
            assert_eq!(game.view(actor).state.life[actor.index()], 17);
            game.replay_to("SUDDEN_EDICT_EVIDENCE_DIR");
        }
    }
}
