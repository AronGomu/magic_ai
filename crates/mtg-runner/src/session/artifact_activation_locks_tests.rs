use super::*;

#[test]
fn stony_silence_and_collector_ouphe_lock_artifact_land_mana_and_crypt() {
    let defs = mtg_cards::turn_scenario_definitions();
    for caster in [Player::One, Player::Two] {
        let opponent = caster.opponent();
        for lock in ["Stony Silence", "Collector Ouphe"] {
            let mut game = Fixture::new(
                &defs,
                &format!("{lock}-{caster:?}").replace(' ', "-"),
                caster,
                [20; 2],
                vec![
                    object(lock, opponent, Battlefield),
                    object("Vault of Whispers", caster, Battlefield),
                    object("Tormod's Crypt", caster, Battlefield),
                    object("Forest", caster, Battlefield),
                    object("Mountain", caster, Battlefield),
                    object("Nature's Claim", caster, Hand),
                    object(BOLT, caster, Hand),
                    object("Ponder", opponent, Graveyard),
                ],
            );
            let mana = Action::TapLand {
                source: Id(2),
                mana: Mana::Black,
            };
            let crypt = Action::ActivateArtifact {
                source: Id(3),
                target: opponent,
            };
            game.reject(caster, game.0.revision, mana.clone());
            game.reject(caster, game.0.revision, crypt.clone());
            let target = Target::Object(Id(1));
            let remove = if lock == "Stony Silence" {
                staged(
                    cast(6, target, [0, 0, 0, 0, 1, 0]),
                    vec![use_mana(4, Mana::Green)],
                )
            } else {
                staged(cast(7, target, RED), vec![use_mana(5, Mana::Red)])
            };
            game.act(remove);
            game.pair();
            assert_eq!(public(&game.view(caster), lock, Graveyard), 1);
            game.act(mana);
            game.act(crypt);
            game.pair();
            assert_eq!(public(&game.view(caster), "Ponder", Exile), 1);
            game.replay_to("ARTIFACT_ACTIVATION_LOCKS_EVIDENCE_DIR");
        }
    }
}
